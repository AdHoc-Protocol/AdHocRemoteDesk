// The catcher on Windows: a small window, topmost and never active, in a corner of a display, that takes what is dragged onto it - files
// of Explorer, of any program that drags files - as the files the machine serves: the page asks for them as it asks for the files its
// user copied on the machine ( `clipboard::files_changed` ). Nothing goes on the clipboard of Windows.
//
// One thread owns the window, as `privacy.rs` has it; it is the thread of an STA ( OleInitialize ) - `RegisterDragDrop` wants one - and
// its message loop is what the drag of another program talks to. The window is seen by the capture ( no WDA_EXCLUDEFROMCAPTURE ): the
// viewer must see where to drop. It is raised once a second - over the privacy window too, and over the windows that came to the top
// since - and goes by itself after `LIFE`.
//
// UIPI: a program may drag only onto a window of its own level of integrity or lower. An Explorer window run as administrator cannot
// drag onto this window when the host is not run as administrator ( Windows shows the "no" sign ) - nothing is done about it here; the
// worker of the service is run as the system, and the Explorer of the user is not as high: the same.
// Virtual files ( CFSTR_FILEDESCRIPTOR / CFSTR_FILECONTENTS: attachments of mail, a zip opened in Explorer ) are not taken: not done.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{mpsc, Mutex};

use windows::core::{implement, w, Ref, Result as WinResult};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINTL, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreatePen, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect, GetMonitorInfoW, GetStockObject,
    InvalidateRect, RoundRect, SelectObject, SetBkMode, SetTextColor, SetWindowRgn, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_QUALITY, DT_CENTER,
    DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_SEMIBOLD, HGDIOBJ, MONITORINFO, NULL_BRUSH, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, OleInitialize, OleUninitialize, RegisterDragDrop, ReleaseStgMedium, RevokeDragDrop, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY,
    DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetTimer, SetWindowPos, ShowWindow, HWND_TOPMOST, IDC_ARROW, MSG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_SHOWNOACTIVATE, WM_APP, WM_CLOSE, WM_DESTROY,
    WM_ERASEBKGND, WM_MOUSEACTIVATE, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use super::video::Display;

/// The size of the window in logical pixels ( 96 dpi ), and how far it is from the edges of the display.
pub const WIDTH: i32 = 220;
pub const HEIGHT: i32 = 120;
pub const MARGIN: i32 = 24;
/// It goes by itself after this long without a new `show`.
const LIFE: u32 = 5 * 60 * 1000;
/// How often it is put over the windows that came to the top.
const RAISE: u32 = 1000;
const TIMER_LIFE: usize = 1;
const TIMER_RAISE: usize = 2;
/// The window is asked to take the place in `SPOT`.
const WM_PLACE: u32 = WM_APP + 1;
/// Files dropped at once, at most.
const MOST: u32 = 10_000;

/// Where the window is, in pixels of the virtual screen, and the dpi of its display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x:      i32,
    pub y:      i32,
    pub width:  i32,
    pub height: i32,
    pub dpi:    u32,
}

/// `px` logical pixels at `dpi` ( 96 is 100% ), rounded.
pub fn scaled(px: i32, dpi: u32) -> i32 { ((px as i64 * dpi.max(96) as i64 + 48) / 96) as i32 }

/// The window in the bottom right corner of the rectangle `x`, `y`, `width` × `height` ( the work area of a display, in pixels ),
/// `MARGIN` from its edges; a rectangle too small for it holds it as large as it is, at its top left.
pub fn spot(x: i32, y: i32, width: u32, height: u32, dpi: u32) -> Spot {
    let (w, h) = (scaled(WIDTH, dpi).min(width as i32), scaled(HEIGHT, dpi).min(height as i32));
    let margin = scaled(MARGIN, dpi);
    Spot { x: x + (width as i32 - w - margin).max(0), y: y + (height as i32 - h - margin).max(0), width: w, height: h, dpi }
}

/// The two lines of the window: while nothing is over it, and while files are.
pub fn label(over: bool) -> (&'static str, &'static str) {
    if over {
        ("Release to drop", "they go to the viewer")
    } else {
        ("Drop files here", "AdHoc RemoteDesk")
    }
}

/// The dpi of the display, as its monitor has it ( the process is aware of each monitor ); 96 when Windows does not say.
pub fn dpi_of(display: &Display) -> u32 {
    let (mut x, mut y) = (0u32, 0u32);
    // SAFETY: the handle of a monitor of the desktop; the numbers live through the call.
    match unsafe { GetDpiForMonitor(display.monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } {
        Ok(()) if x > 0 => x,
        _ => 96,
    }
}

/// The work area of the display ( without the taskbar ), else the whole display: its place and size in pixels.
fn area_of(display: &Display) -> (i32, i32, u32, u32) {
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: the handle of a monitor of the desktop; `info` lives through the call.
    if unsafe { GetMonitorInfoW(display.monitor, &mut info) }.as_bool() {
        let r = info.rcWork;
        if r.right > r.left && r.bottom > r.top {
            return (r.left, r.top, (r.right - r.left) as u32, (r.bottom - r.top) as u32);
        }
    }
    (display.x, display.y, display.width, display.height)
}

/// The window now: 0 - none. Its thread sets it, and `hide` clears it.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// Where the window goes, and what it does with a drop.
static SPOT: Mutex<Option<Spot>> = Mutex::new(None);
static ON_DROP: Mutex<Option<fn(Vec<PathBuf>)>> = Mutex::new(None);
/// `show` and `hide`, one at a time.
static LOCK: Mutex<()> = Mutex::new(());
/// A drag with files is over the window.
static OVER: AtomicBool = AtomicBool::new(false);
/// What is dragged now has files, and the source lets them be copied.
static ACCEPTS: AtomicBool = AtomicBool::new(false);
static DPI: AtomicU32 = AtomicU32::new(96);

/// The catcher is up.
pub fn shown() -> bool { WINDOW.load(Ordering::Acquire) != 0 }

/// Puts the catcher in the corner of `display`, or moves it there; the files dropped on it go to `on_drop`. false - no window.
pub fn show(display: &Display, on_drop: fn(Vec<PathBuf>)) -> bool {
    let (x, y, width, height) = area_of(display);
    show_at(spot(x, y, width, height, dpi_of(display)), on_drop)
}

fn show_at(at: Spot, on_drop: fn(Vec<PathBuf>)) -> bool {
    let _one = super::locked(&LOCK);
    *super::locked(&SPOT) = Some(at);
    *super::locked(&ON_DROP) = Some(on_drop);
    let window = WINDOW.load(Ordering::Acquire);
    // SAFETY: a message to a window of this process; its thread moves it.
    if window != 0 && unsafe { PostMessageW(Some(HWND(window as _)), WM_PLACE, WPARAM(0), LPARAM(0)) }.is_ok() {
        return true;
    }
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new().name("catcher".into()).spawn(move || run(tx)).is_ok() && rx.recv().unwrap_or(false)
}

/// The catcher goes.
pub fn hide() {
    let _one = super::locked(&LOCK);
    let window = WINDOW.swap(0, Ordering::AcqRel);
    if window != 0 {
        // SAFETY: a message to a window of this process; its thread closes it.
        unsafe { let _ = PostMessageW(Some(HWND(window as _)), WM_CLOSE, WPARAM(0), LPARAM(0)); }
    }
}

fn run(ready: mpsc::Sender<bool>) {
    // SAFETY: calls of the system on this thread; the window and its target are made and freed here only.
    unsafe {
        // the worker of the service: the desktop that takes the input now
        super::desktop::follow();
        if OleInitialize(None).is_err() {
            let _ = ready.send(false);
            return;
        }
        match make() {
            Some(window) => {
                WINDOW.store(window.0 as isize, Ordering::Release);
                let _ = ready.send(true);
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            None => {
                let _ = ready.send(false);
            }
        }
        OleUninitialize();
    }
}

/// The window, shown, registered as a target of drops.
unsafe fn make() -> Option<HWND> {
    let instance = GetModuleHandleW(None).ok()?;
    let class = WNDCLASSW {
        lpfnWndProc: Some(window_proc),
        lpszClassName: w!("RemoteDeskCatcher"),
        hInstance: instance.into(),
        hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
        ..Default::default()
    };
    RegisterClassW(&class); // 0 when it is registered: by the catcher before
    let at = (*super::locked(&SPOT))?;
    let window = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        w!("RemoteDeskCatcher"),
        w!("AdHoc RemoteDesk: drop files here"),
        WS_POPUP,
        at.x,
        at.y,
        at.width,
        at.height,
        None,
        None,
        Some(class.hInstance),
        None,
    )
    .ok()?;
    round(window, at);
    let target: IDropTarget = Target.into();
    if RegisterDragDrop(window, &target).is_err() {
        let _ = DestroyWindow(window);
        return None;
    }
    SetTimer(Some(window), TIMER_LIFE, LIFE, None);
    SetTimer(Some(window), TIMER_RAISE, RAISE, None);
    let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    raise(window);
    Some(window)
}

/// Rounded corners: the region of the window.
unsafe fn round(window: HWND, at: Spot) {
    DPI.store(at.dpi, Ordering::Release);
    let r = scaled(16, at.dpi);
    let region = CreateRoundRectRgn(0, 0, at.width + 1, at.height + 1, r, r);
    // the window owns the region now; one it did not take is ours to free
    if SetWindowRgn(window, Some(region), true) == 0 {
        let _ = DeleteObject(HGDIOBJ(region.0));
    }
}

/// Over the windows that are topmost too: the privacy window of the machine, the taskbar.
unsafe fn raise(window: HWND) {
    let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
}

fn set_over(over: bool) {
    if OVER.swap(over, Ordering::AcqRel) != over {
        let window = WINDOW.load(Ordering::Acquire);
        if window != 0 {
            // SAFETY: a window of this process.
            unsafe { let _ = InvalidateRect(Some(HWND(window as _)), None, false); }
        }
    }
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            paint(window);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        // a click on it takes nothing from the program the user works in
        WM_MOUSEACTIVATE => LRESULT(3), // MA_NOACTIVATE
        WM_PLACE => {
            let at = *super::locked(&SPOT);
            if let Some(at) = at {
                let _ = SetWindowPos(window, Some(HWND_TOPMOST), at.x, at.y, at.width, at.height, SWP_NOACTIVATE);
                round(window, at);
                SetTimer(Some(window), TIMER_LIFE, LIFE, None); // its time begins anew
                let _ = InvalidateRect(Some(window), None, false);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            match wparam.0 {
                TIMER_LIFE => {
                    crate::filelog::note("🪣", crate::console::Tone::Quiet, "", format!("the catcher goes: nobody used it for {} minutes", LIFE / 60_000));
                    let _ = DestroyWindow(window);
                }
                TIMER_RAISE => raise(window),
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(window);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = RevokeDragDrop(window);
            let _ = KillTimer(Some(window), TIMER_LIFE);
            let _ = KillTimer(Some(window), TIMER_RAISE);
            let _ = WINDOW.compare_exchange(window.0 as isize, 0, Ordering::AcqRel, Ordering::Acquire);
            OVER.store(false, Ordering::Release);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

/// Plain GDI: the colour of the window, a rounded border, the two lines.
unsafe fn paint(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = BeginPaint(window, &mut paint);
    let mut rect = RECT::default();
    let _ = GetClientRect(window, &mut rect);
    let dpi = DPI.load(Ordering::Acquire);
    let over = OVER.load(Ordering::Acquire);
    let (back, line) = if over { (rgb(37, 99, 235), rgb(191, 219, 254)) } else { (rgb(30, 41, 59), rgb(96, 165, 250)) };
    let brush = CreateSolidBrush(back);
    FillRect(dc, &rect, brush);
    let _ = DeleteObject(HGDIOBJ(brush.0));
    // the border, its corners the ones of the region
    let pen = CreatePen(PS_SOLID, scaled(2, dpi), line);
    let old_pen = SelectObject(dc, HGDIOBJ(pen.0));
    let old_brush = SelectObject(dc, GetStockObject(NULL_BRUSH));
    let r = scaled(16, dpi);
    let _ = RoundRect(dc, 1, 1, rect.right - 1, rect.bottom - 1, r, r);
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    let _ = DeleteObject(HGDIOBJ(pen.0));

    SetBkMode(dc, TRANSPARENT);
    let (title, note) = label(over);
    let height = rect.bottom - rect.top;
    let write = |text: &str, size: i32, weight: i32, color: COLORREF, from: i32, to: i32| {
        let font = CreateFontW(
            -scaled(size, dpi),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            DEFAULT_QUALITY,
            FF_DONTCARE.0 as u32,
            w!("Segoe UI"),
        );
        let old = SelectObject(dc, HGDIOBJ(font.0));
        SetTextColor(dc, color);
        let mut at = RECT { left: rect.left, top: height * from / 100, right: rect.right, bottom: height * to / 100 };
        let mut units: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(dc, &mut units, &mut at, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(dc, old);
        let _ = DeleteObject(HGDIOBJ(font.0));
    };
    write(title, 20, FW_SEMIBOLD.0 as i32, rgb(255, 255, 255), 22, 62);
    write(note, 12, 400, line, 60, 82);
    let _ = EndPaint(window, &paint);
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF { COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16) }

// ── the drops ──

fn hdrop_format() -> FORMATETC {
    FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0 as u32, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}

/// The source holds files as paths: CF_HDROP.
fn offers_files(data: &IDataObject) -> bool {
    let format = hdrop_format();
    // SAFETY: the format lives through the call.
    unsafe { data.QueryGetData(&format) }.is_ok()
}

/// The paths in the CF_HDROP of `data` that are there: the files and folders of the disk.
fn paths_of(data: &IDataObject) -> Vec<PathBuf> {
    let format = hdrop_format();
    let mut paths = Vec::new();
    // SAFETY: the medium is the source's, read and released here; the buffers are as long as said.
    unsafe {
        let Ok(mut medium) = data.GetData(&format) else { return paths };
        if medium.tymed == TYMED_HGLOBAL.0 as u32 {
            let drop = HDROP(medium.u.hGlobal.0);
            let count = DragQueryFileW(drop, u32::MAX, None).min(MOST);
            for i in 0..count {
                let n = DragQueryFileW(drop, i, None) as usize;
                if n == 0 {
                    continue;
                }
                let mut name = vec![0u16; n + 1];
                let got = DragQueryFileW(drop, i, Some(&mut name)) as usize;
                let path = PathBuf::from(String::from_utf16_lossy(&name[..got.min(n)]));
                // only what is on a disk, named in full: a virtual item has no path to serve
                if path.is_absolute() && std::fs::symlink_metadata(&path).is_ok() {
                    paths.push(path);
                }
            }
        }
        ReleaseStgMedium(&mut medium);
    }
    paths
}

/// The target of the window: copy, and only copy - the source keeps its files.
#[implement(IDropTarget)]
struct Target;

impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> WinResult<()> {
        let offered = data.ok().is_ok_and(offers_files);
        // SAFETY: `effect` is the source's pointer, set for the call.
        let copies = offered && unsafe { *effect }.0 & DROPEFFECT_COPY.0 != 0;
        ACCEPTS.store(copies, Ordering::Release);
        set_over(copies);
        unsafe { *effect = if copies { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> WinResult<()> {
        // SAFETY: as in `DragEnter`.
        unsafe { *effect = if ACCEPTS.load(Ordering::Acquire) && (*effect).0 & DROPEFFECT_COPY.0 != 0 { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        Ok(())
    }

    fn DragLeave(&self) -> WinResult<()> {
        ACCEPTS.store(false, Ordering::Release);
        set_over(false);
        Ok(())
    }

    fn Drop(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> WinResult<()> {
        ACCEPTS.store(false, Ordering::Release);
        set_over(false);
        let paths = data.ok().map(paths_of).unwrap_or_default();
        let given = if paths.is_empty() { None } else { *super::locked(&ON_DROP) };
        // SAFETY: as in `DragEnter`.
        unsafe { *effect = if given.is_some() { DROPEFFECT_COPY } else { DROPEFFECT_NONE } };
        match given {
            Some(on_drop) => on_drop(paths),
            None => crate::filelog::note("🪣", crate::console::Tone::Warn, "", "something was dropped on the catcher, and no file of a disk was in it".into()),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corner: bottom right, 24 px from the edges at 100%, more at a higher dpi; a second display is placed in its own coordinates.
    #[test]
    fn the_corner_of_a_display() {
        let s = spot(0, 0, 1920, 1080, 96);
        assert_eq!(s, Spot { x: 1920 - 220 - 24, y: 1080 - 120 - 24, width: 220, height: 120, dpi: 96 });
        // 150%: 330 × 180, 36 px from the edges
        let s = spot(0, 0, 3840, 2160, 144);
        assert_eq!((s.x, s.y, s.width, s.height), (3840 - 330 - 36, 2160 - 180 - 36, 330, 180));
        // a display to the right of the first, and one above it ( negative coordinates )
        assert_eq!(spot(1920, 0, 1280, 1024, 96).x, 1920 + 1280 - 244);
        let up = spot(-300, -1080, 1920, 1080, 96);
        assert_eq!((up.x, up.y), (-300 + 1920 - 244, -1080 + 1080 - 144));
        // the work area, without a taskbar of 48 px at the bottom
        assert_eq!(spot(0, 0, 1920, 1080 - 48, 96).y, 1080 - 48 - 120 - 24);
        // a display too small for it: the window shrinks to it, at its corner
        let tiny = spot(10, 20, 100, 80, 96);
        assert_eq!((tiny.x, tiny.y, tiny.width, tiny.height), (10, 20, 100, 80));
    }

    #[test]
    fn the_scale_of_dpi() {
        assert_eq!(scaled(220, 96), 220);
        assert_eq!(scaled(220, 120), 275);
        assert_eq!(scaled(24, 144), 36);
        assert_eq!(scaled(24, 0), 24); // no dpi told: 100%
        assert_eq!(scaled(1, 144), 2);
    }

    #[test]
    fn the_words_of_the_window() {
        assert_eq!(label(false).0, "Drop files here");
        assert_ne!(label(true).0, label(false).0);
        assert!(label(true).0.len() < 24 && label(false).1.len() < 24); // each line fits 220 px at 20 px of height
    }
}

/// A drag with the real mouse - `#[ignore]`: it moves the mouse of the user for about a second. A window of its own is the source: it
/// holds an `IDataObject` of two files, and `DoDragDrop` runs from its `WM_LBUTTONDOWN`; the mouse is moved onto it, pressed, moved over
/// the catcher beside it, released - with `SendInput`. The press and the release are sent only when the point under the mouse is a
/// window of this test; else the drag is cancelled first. Run: `cargo test --lib real_drag -- --ignored --nocapture`.
#[cfg(test)]
mod real_drag {
    use super::*;
    use std::mem::ManuallyDrop;
    use std::sync::atomic::AtomicU32;
    use std::time::Duration;
    use windows::core::{BOOL, HRESULT};
    use windows::Win32::Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, DV_E_FORMATETC, E_NOTIMPL, OLE_E_ADVISENOTSUPPORTED, POINT, S_OK};
    use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, GetSysColorBrush};
    use windows::Win32::System::Com::{IAdviseSink, IDataObject_Impl, IEnumFORMATETC, IEnumSTATDATA, DATADIR_GET, STGMEDIUM, STGMEDIUM_0};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, DROPEFFECT_MOVE,
    };
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
        MOUSEINPUT, MOUSE_EVENT_FLAGS,
    };
    use windows::Win32::UI::Shell::SHCreateStdEnumFmtEtc;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetSystemMetrics, IsWindow, PostThreadMessageW, SetCursorPos, WindowFromPoint, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WM_LBUTTONDOWN, WM_QUIT,
    };

    /// What the source says: the drag began, the injector asks to cancel it, `DoDragDrop` returned.
    static STARTED: AtomicBool = AtomicBool::new(false);
    static ABORT: AtomicBool = AtomicBool::new(false);
    static FINISHED: AtomicBool = AtomicBool::new(false);
    static RESULT: AtomicU32 = AtomicU32::new(u32::MAX);
    static EFFECT: AtomicU32 = AtomicU32::new(u32::MAX);
    static FILES: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    static GOT: Mutex<Vec<Vec<PathBuf>>> = Mutex::new(Vec::new());

    fn got(paths: Vec<PathBuf>) { GOT.lock().unwrap().push(paths); }

    /// The source of the drag: CF_HDROP and nothing else.
    #[implement(IDataObject)]
    struct Files;

    impl IDataObject_Impl for Files_Impl {
        fn GetData(&self, format: *const FORMATETC) -> WinResult<STGMEDIUM> {
            // SAFETY: the format is the caller's, valid for the call; the memory is ours, filled before it is given away.
            unsafe {
                let wanted = &*format;
                if wanted.cfFormat != CF_HDROP.0 || wanted.tymed & TYMED_HGLOBAL.0 as u32 == 0 {
                    return Err(DV_E_FORMATETC.into());
                }
                let bytes = FILES.lock().unwrap();
                let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
                let at = GlobalLock(memory) as *mut u8;
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len());
                let _ = GlobalUnlock(memory);
                Ok(STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: memory }, pUnkForRelease: ManuallyDrop::new(None) })
            }
        }
        fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> WinResult<()> { Err(E_NOTIMPL.into()) }
        fn QueryGetData(&self, format: *const FORMATETC) -> HRESULT {
            // SAFETY: the format is the caller's, valid for the call.
            if unsafe { (*format).cfFormat } == CF_HDROP.0 { S_OK } else { DV_E_FORMATETC }
        }
        fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, _: *mut FORMATETC) -> HRESULT { E_NOTIMPL }
        fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> WinResult<()> { Err(E_NOTIMPL.into()) }
        fn EnumFormatEtc(&self, direction: u32) -> WinResult<IEnumFORMATETC> {
            if direction == DATADIR_GET.0 as u32 {
                // SAFETY: the format lives through the call.
                unsafe { SHCreateStdEnumFmtEtc(&[hdrop_format()]) }
            } else {
                Err(E_NOTIMPL.into())
            }
        }
        fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Ref<IAdviseSink>) -> WinResult<u32> { Err(OLE_E_ADVISENOTSUPPORTED.into()) }
        fn DUnadvise(&self, _: u32) -> WinResult<()> { Err(OLE_E_ADVISENOTSUPPORTED.into()) }
        fn EnumDAdvise(&self) -> WinResult<IEnumSTATDATA> { Err(OLE_E_ADVISENOTSUPPORTED.into()) }
    }

    #[implement(IDropSource)]
    struct Source;

    impl IDropSource_Impl for Source_Impl {
        fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
            STARTED.store(true, Ordering::Release);
            if escape.as_bool() || ABORT.load(Ordering::Acquire) {
                DRAGDROP_S_CANCEL
            } else if keys.0 & 1 == 0 {
                DRAGDROP_S_DROP // the left button is up
            } else {
                S_OK
            }
        }
        fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT { DRAGDROP_S_USEDEFAULTCURSORS }
    }

    unsafe extern "system" fn source_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match message {
            WM_LBUTTONDOWN => {
                let data: IDataObject = Files.into();
                let source: IDropSource = Source.into();
                let mut effect = DROPEFFECT_NONE;
                let result = DoDragDrop(&data, &source, DROPEFFECT(DROPEFFECT_COPY.0 | DROPEFFECT_MOVE.0), &mut effect);
                RESULT.store(result.0 as u32, Ordering::Release);
                EFFECT.store(effect.0, Ordering::Release);
                FINISHED.store(true, Ordering::Release);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let mut rect = RECT::default();
                let _ = GetClientRect(window, &mut rect);
                FillRect(dc, &rect, GetSysColorBrush(COLOR_WINDOW));
                let mut text: Vec<u16> = "test source".encode_utf16().collect();
                DrawTextW(dc, &mut text, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                let _ = EndPaint(window, &paint);
                LRESULT(0)
            }
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }

    fn mouse(flags: MOUSE_EVENT_FLAGS, x: i32, y: i32) {
        // SAFETY: the system's own call; the input lives through it.
        unsafe {
            let (vx, vy) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
            let (vw, vh) = (GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1) as i64, GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1) as i64);
            // the pixel at the middle of its cell of the 65536 of the virtual screen
            let dx = ((x - vx) as i64 * 65536 + 32768) / vw;
            let dy = ((y - vy) as i64 * 65536 + 32768) / vh;
            let input = INPUT {
                r#type:    INPUT_MOUSE,
                Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: dx as i32, dy: dy as i32, mouseData: 0, dwFlags: flags | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK, time: 0, dwExtraInfo: 0 } },
            };
            SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
        }
    }

    fn pause(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }

    /// The window under the mouse is `window`.
    fn mouse_is_over(window: isize) -> bool {
        // SAFETY: the system's own calls.
        unsafe {
            let mut at = POINT::default();
            GetCursorPos(&mut at).is_ok() && WindowFromPoint(at).0 as isize == window
        }
    }

    /// The mouse goes where the windows are: onto the source, down, over the catcher, up. Cancelled at the first thing that is not so.
    fn inject(source: isize, from: (i32, i32), catcher: isize, to: (i32, i32), main_thread: u32) {
        let finish = |pressed: bool, at: (i32, i32)| {
            if pressed {
                ABORT.store(true, Ordering::Release);
                mouse(MOUSEEVENTF_MOVE, at.0 + 1, at.1); // wakes the loop of the drag: it asks the source, and the source cancels
                pause(100);
                mouse(MOUSEEVENTF_LEFTUP, at.0 + 1, at.1);
                pause(200);
            }
            // SAFETY: a message to the thread of the test.
            unsafe { let _ = PostThreadMessageW(main_thread, WM_QUIT, WPARAM(0), LPARAM(0)); }
        };
        mouse(MOUSEEVENTF_MOVE, from.0, from.1);
        pause(200);
        if !mouse_is_over(source) {
            return finish(false, from);
        }
        mouse(MOUSEEVENTF_LEFTDOWN, from.0, from.1);
        pause(200);
        if !STARTED.load(Ordering::Acquire) {
            // no drag began: the button goes up over the window of the test
            mouse(MOUSEEVENTF_LEFTUP, from.0, from.1);
            pause(100);
            return finish(false, from);
        }
        let steps = 14;
        for i in 1..=steps {
            mouse(MOUSEEVENTF_MOVE, from.0 + (to.0 - from.0) * i / steps, from.1 + (to.1 - from.1) * i / steps);
            pause(30);
        }
        pause(250);
        if !mouse_is_over(catcher) || !OVER.load(Ordering::Acquire) {
            return finish(true, to);
        }
        mouse(MOUSEEVENTF_LEFTUP, to.0, to.1);
        for _ in 0..40 {
            if FINISHED.load(Ordering::Acquire) {
                break;
            }
            pause(50);
        }
        pause(100);
        finish(false, to);
    }

    #[test]
    #[ignore = "moves the mouse of the user: a drag from a window of its own onto the catcher"]
    fn a_real_drag_of_two_files_onto_the_catcher() {
        use std::os::windows::ffi::OsStrExt;
        super::super::capture::dpi_aware();
        let dir = super::super::TestDir::new("catcher");
        let files: Vec<PathBuf> = ["drop-a.txt", "drop-b.txt"].iter().map(|n| dir.join(n)).collect();
        for f in &files {
            std::fs::write(f, f.display().to_string()).unwrap();
        }
        // CF_HDROP: a DROPFILES, the wide names, a 0 after each, one more at the end
        let mut bytes: Vec<u8> = Vec::new();
        for v in [20u32, 0, 0, 0, 1] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        for f in &files {
            for u in f.as_os_str().encode_wide().chain([0]) {
                bytes.extend_from_slice(&u.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&[0, 0]);
        *FILES.lock().unwrap() = bytes;

        // SAFETY: calls of the system on this thread, which owns the window of the source and runs its loop.
        unsafe {
            OleInitialize(None).unwrap();
            let displays = super::super::video::displays();
            let display = displays.iter().find(|d| d.primary).or(displays.first()).expect("a display");
            assert!(show(display, got), "the catcher is not there");
            let at = super::super::locked(&SPOT).unwrap();
            let window = WINDOW.load(Ordering::Acquire);
            assert_ne!(window, 0);
            // a second `show` moves the same window
            assert!(show(display, got));
            assert_eq!(WINDOW.load(Ordering::Acquire), window, "one catcher at a time");

            let instance = GetModuleHandleW(None).unwrap();
            let class = WNDCLASSW { lpfnWndProc: Some(source_proc), lpszClassName: w!("RemoteDeskCatcherTestSource"), hInstance: instance.into(), ..Default::default() };
            RegisterClassW(&class);
            // beside the catcher, a few pixels from it: the way of the mouse between them is short
            let (w, gap) = (scaled(120, at.dpi), scaled(6, at.dpi));
            let source = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("RemoteDeskCatcherTestSource"),
                w!("test source"),
                WS_POPUP,
                at.x - w - gap,
                at.y,
                w,
                at.height,
                None,
                None,
                Some(class.hInstance),
                None,
            )
            .unwrap();
            let _ = ShowWindow(source, SW_SHOWNOACTIVATE);
            raise(source);
            pause(300);

            let mut was = POINT::default();
            let _ = GetCursorPos(&mut was);
            let from = (at.x - gap - w / 2, at.y + at.height / 2);
            let to = (at.x + at.width / 2, at.y + at.height / 2);
            let main_thread = GetCurrentThreadId();
            let (s, c) = (source.0 as isize, window);
            let injector = std::thread::spawn(move || inject(s, from, c, to, main_thread));
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                DispatchMessageW(&msg);
            }
            injector.join().unwrap();
            let _ = SetCursorPos(was.x, was.y);
            let _ = DestroyWindow(source);

            let result = RESULT.load(Ordering::Acquire);
            let effect = EFFECT.load(Ordering::Acquire);
            let dropped = GOT.lock().unwrap().clone();
            println!("DoDragDrop: {result:#x}, effect {effect}, catcher got {dropped:?}");
            assert!(STARTED.load(Ordering::Acquire), "the drag did not begin");
            assert!(FINISHED.load(Ordering::Acquire), "DoDragDrop did not return");
            assert_eq!(result, DRAGDROP_S_DROP.0 as u32, "no drop");
            assert_eq!(effect, DROPEFFECT_COPY.0, "not a copy");
            assert_eq!(dropped, vec![files.clone()], "the paths offered are not the ones dragged");

            hide();
            assert!(!shown());
            pause(300);
            assert!(!IsWindow(Some(HWND(window as _))).as_bool(), "the window is still there after hide");
            OleUninitialize();
        }
    }
}

/// The two looks of the window, drawn by Windows into pictures: `look-idle.png` and `look-over.png` in a folder of the test, removed
/// with it - to look at them, stop the test at its end under a debugger. No mouse.
#[cfg(test)]
mod look {
    use super::*;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::core::BOOL;
    use windows::Win32::Graphics::Gdi::HDC;

    // user32, with the flag PW_RENDERFULLCONTENT: no feature of the crate to turn on for a test
    #[link(name = "user32")]
    extern "system" {
        fn PrintWindow(window: HWND, dc: HDC, flags: u32) -> BOOL;
    }

    fn shot(window: HWND, at: Spot, folder: &std::path::Path, name: &str) {
        // SAFETY: the system's own calls; the bitmap is freed here.
        unsafe {
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: at.width,
                    biHeight: -at.height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
            let old = SelectObject(dc, HGDIOBJ(bitmap.0));
            assert!(PrintWindow(window, dc, 2).as_bool()); // PW_RENDERFULLCONTENT
            let bgra = std::slice::from_raw_parts(bits as *const u8, (at.width * at.height * 4) as usize);
            let rgba: Vec<u8> = bgra.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
            let file = std::fs::File::create(folder.join(format!("{name}.png"))).unwrap();
            let mut encoder = png::Encoder::new(file, at.width as u32, at.height as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header().unwrap().write_image_data(&rgba).unwrap();
            SelectObject(dc, old);
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            let _ = DeleteDC(dc);
            ReleaseDC(None, screen);
        }
    }

    #[test]
    #[ignore = "shows the window for a moment"]
    fn the_look_of_the_window() {
        super::super::capture::dpi_aware();
        let displays = super::super::video::displays();
        let display = displays.iter().find(|d| d.primary).or(displays.first()).unwrap();
        fn none(_: Vec<PathBuf>) {}
        assert!(show(display, none));
        let at = super::super::locked(&SPOT).unwrap();
        let window = HWND(WINDOW.load(Ordering::Acquire) as _);
        let folder = super::super::TestDir::new("catcher-look");
        println!("{at:?} on {}x{} at {},{}", display.width, display.height, display.x, display.y);
        std::thread::sleep(std::time::Duration::from_millis(300));
        shot(window, at, &folder, "look-idle");
        OVER.store(true, Ordering::Release);
        // SAFETY: a window of this process.
        unsafe { let _ = InvalidateRect(Some(window), None, false); }
        std::thread::sleep(std::time::Duration::from_millis(300));
        shot(window, at, &folder, "look-over");
        OVER.store(false, Ordering::Release);
        hide();
        for name in ["look-idle.png", "look-over.png"] {
            assert!(std::fs::metadata(folder.join(name)).is_ok_and(|m| m.len() > 100), "{name}");
        }
    }
}
