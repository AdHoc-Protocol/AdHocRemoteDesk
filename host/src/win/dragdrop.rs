// The real drop on Windows: files that came from a page are dropped, as if the user dragged them there, on a program of the machine
// that takes files by OLE drag and drop ( a mail, a messenger, an editor ). A small window of ours, nearly clear, over all the others,
// is the source: the mouse is pressed on it by `SendInput`, its `WM_LBUTTONDOWN` runs `DoDragDrop` with an `IDataObject` of
// `CF_HDROP`, the mouse goes to the point in steps, waits for the target to light up, and lets go. The modal loop of OLE follows the real
// state of the button, so what the target sees is a drag like the user's own. All inside 4 seconds; the button is always let go and
// the window is always destroyed.
//
// Only the files of the viewer that controls the machine, and files are allowed: the caller checks. The staged copies are removed
// 10 minutes after a drop that worked - only the ones given here, only inside their staging folder; after a drop that did not, they stay.

use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{implement, w, BOOL, HRESULT};
use windows::Win32::Foundation::{
    DATA_S_SAMEFORMATETC, GlobalFree, DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, DV_E_DVASPECT, DV_E_FORMATETC, DV_E_TYMED, E_NOTIMPL, HWND, LPARAM,
    LRESULT, OLE_E_ADVISENOTSUPPORTED, POINT, S_OK, WPARAM,
};
use windows::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH, HBRUSH};
use windows::Win32::System::Com::{
    IDataObject, IDataObject_Impl, IEnumFORMATETC, IEnumSTATDATA, DATADIR_GET, DVASPECT_CONTENT, FORMATETC, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{
    DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, OleUninitialize, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
    MOUSEINPUT, MOUSE_EVENT_FLAGS,
};
use windows::Win32::UI::Shell::SHCreateStdEnumFmtEtc;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics, PostMessageW, PostQuitMessage, RegisterClassW,
    SetCursorPos, SetLayeredWindowAttributes, SetWindowDisplayAffinity, SetWindowPos, ShowWindow, TranslateMessage, WindowFromPoint, HWND_TOPMOST, LWA_ALPHA,
    MA_NOACTIVATE, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SW_SHOWNOACTIVATE, WDA_EXCLUDEFROMCAPTURE, WM_CLOSE, WM_DESTROY, WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::gen::__::FractionalCoordinate;

/// More files than this in one drop are not dropped: they stay where they were staged.
const MAX_FILES: usize = 64;
/// The whole drop, from the window to the button let go.
const LIMIT: Duration = Duration::from_secs(4);
/// The steps of the mouse from the source to the target, and the time between them.
const STEPS: usize = 8;
const STEP_TIME: Duration = Duration::from_millis(15);
/// The target lights up while the mouse waits on it.
const SETTLE: Duration = Duration::from_millis(120);
/// The staged copies of a drop that worked go this long after it.
const KEEP: Duration = Duration::from_secs(600);
/// The size of the window the drag starts from.
const SOURCE: i32 = 24;

/// One drop at a time: the mouse is one.
static BUSY: AtomicBool = AtomicBool::new(false);

/// Frees `BUSY` when it is dropped: a drop that panics does not close the mouse to the next one for good.
struct Busy;

impl Drop for Busy {
    fn drop(&mut self) { BUSY.store(false, Ordering::Release); }
}

/// How a drop ended.
#[derive(Debug, PartialEq)]
enum Outcome {
    /// The target took the files, with this effect.
    Dropped(u32),
    /// The target took nothing.
    Refused,
    /// The drop did not happen ( or did not end in time ): why.
    Failed(String),
}

/// The staged `paths`, all inside the folder `staging`, are dropped for real on the program under the point `at` of the screen; `label`
/// names it in the log. At once: the drop runs on a thread of its own, and tells the log how it went. Nothing is removed unless the drop
/// worked - then the copies go after 10 minutes.
pub fn drop_files(who: crate::filelog::Who, at: FractionalCoordinate, label: String, staging: PathBuf, paths: Vec<PathBuf>) {
    use crate::console::Tone;
    use crate::filelog::{event, Act};
    if paths.is_empty() {
        return;
    }
    let files = count_files(&paths, MAX_FILES + 1);
    if files > MAX_FILES {
        return event(&who, Act::Refused, "🖱", Tone::Warn, format!("dropped files: too many for {label}: more than {MAX_FILES}; they are in {}", staging.display()));
    }
    let Some(target) = super::input::pixel(at) else {
        return event(&who, Act::Refused, "🖱", Tone::Warn, format!("dropped files: no such screen for the drop on {label}: the files are in {}", staging.display()));
    };
    if BUSY.swap(true, Ordering::AcqRel) {
        return event(&who, Act::Refused, "🖱", Tone::Warn, format!("dropped files: a drop is on its way already: the files for {label} are in {}", staging.display()));
    }
    // the thread takes the hold of `BUSY` with it; where there is no thread, the closure is dropped and the hold goes with it
    let busy = Busy;
    let _ = std::thread::Builder::new().name("drag and drop".into()).spawn(move || {
        let outcome = {
            let _busy = busy;
            perform(target, &paths)
        };
        match outcome {
            Outcome::Dropped(effect) => {
                event(&who, Act::Other, "🖱", Tone::Good, format!("dropped {} file(s) on {label} ( effect {effect} ): done", paths.len()));
                clean_later(staging, paths);
            }
            Outcome::Refused => event(&who, Act::Refused, "🖱", Tone::Warn, format!("dropped files: {label} took no drop: the files are in {}", staging.display())),
            Outcome::Failed(why) => event(&who, Act::Refused, "🖱", Tone::Warn, format!("dropped files: the drop on {label} failed ( {why} ): the files are in {}", staging.display())),
        }
    });
}

/// The files among `paths` and inside the folders there, no more than `limit` counted.
fn count_files(paths: &[PathBuf], limit: usize) -> usize {
    let mut count = 0;
    let mut todo: Vec<PathBuf> = paths.to_vec();
    while let Some(path) = todo.pop() {
        if count >= limit {
            break;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                todo.extend(entries.filter_map(|e| e.ok()).map(|e| e.path()));
            }
        } else {
            count += 1;
        }
    }
    count
}

/// The staged copies of a drop that worked are removed after `KEEP`: only what was given, only inside `staging`.
fn clean_later(staging: PathBuf, paths: Vec<PathBuf>) {
    let _ = std::thread::Builder::new().name("drop cleanup".into()).spawn(move || {
        std::thread::sleep(KEEP);
        clean(&staging, &paths);
    });
}

fn clean(staging: &Path, paths: &[PathBuf]) {
    // a folder with no parent is a root of a disk: never the staging area
    if staging.parent().is_none() || staging.components().count() < 3 {
        return;
    }
    for path in paths {
        if path == staging || !path.starts_with(staging) || path.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
            continue;
        }
        let Ok(meta) = std::fs::symlink_metadata(path) else { continue };
        let _ = if meta.is_dir() && !meta.file_type().is_symlink() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
    }
    let _ = std::fs::remove_dir(staging); // only if it is empty now
}

// ── the drop itself ──

/// What the window of the source and the thread that drives the mouse share.
#[derive(Default)]
struct Shared {
    /// `DoDragDrop` was called.
    started: AtomicBool,
    /// It returned.
    done:    AtomicBool,
    effect:  AtomicU32,
}

/// What the source window needs when the button goes down on it.
struct Job {
    data:     IDataObject,
    source:   IDropSource,
    shared:   Arc<Shared>,
}

thread_local! {
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
}

/// Drags `paths` to the pixel `target` of the virtual screen, by the real mouse.
fn perform(target: (i32, i32), paths: &[PathBuf]) -> Outcome {
    let bounds = virtual_screen();
    let before = cursor();
    let from = source_point(before.unwrap_or(target), target, bounds);
    let shared = Arc::new(Shared::default());
    let deadline = Instant::now() + LIMIT;
    let hdrop = dropfiles(paths, target);
    let (ready_tx, ready_rx) = mpsc::channel::<Result<isize, String>>();
    let (end_tx, end_rx) = mpsc::channel::<()>();
    {
        let shared = shared.clone();
        let spawned = std::thread::Builder::new().name("drag source".into()).spawn(move || source_thread(from, hdrop, shared, deadline, ready_tx, end_tx));
        if let Err(e) = spawned {
            return Outcome::Failed(format!("no thread: {e}"));
        }
    }
    let window = match ready_rx.recv_timeout(Duration::from_secs(2)) {
        Ok(Ok(window)) => HWND(window as _),
        Ok(Err(why)) => return Outcome::Failed(why),
        Err(_) => return Outcome::Failed("the source window did not come".into()),
    };
    super::desktop::follow();

    let mut down = false;
    let driven = drive(window, from, target, bounds, &shared, deadline, &mut down);
    // always: the button is let go, the window goes, the pointer comes back
    if down {
        mouse(None, MOUSEEVENTF_LEFTUP);
    }
    let finished = !down || !shared.started.load(Ordering::Acquire) || wait_for(&shared.done, Duration::from_millis(500).max(deadline.saturating_duration_since(Instant::now())));
    if !finished {
        // the target holds the drop ( a dialog of its own ): the window is left to close when it returns
        unsafe { let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        return Outcome::Failed("the target did not answer in time".into());
    }
    if let (Some(before), Some(now)) = (before, cursor()) {
        // nobody moved it since: the pointer goes back where the user had it
        if (now.0 - target.0).abs() <= 3 && (now.1 - target.1).abs() <= 3 {
            unsafe { let _ = SetCursorPos(before.0, before.1); }
        }
    }
    unsafe { let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)); }
    let _ = end_rx.recv_timeout(Duration::from_secs(1));
    match driven {
        Err(why) => Outcome::Failed(why),
        Ok(()) if shared.effect.load(Ordering::Acquire) != DROPEFFECT_NONE.0 => Outcome::Dropped(shared.effect.load(Ordering::Acquire)),
        Ok(()) => Outcome::Refused,
    }
}

/// The mouse: to the source, down, in steps to the target, a pause there. The caller lets go.
fn drive(window: HWND, from: (i32, i32), target: (i32, i32), bounds: (i32, i32, i32, i32), shared: &Shared, deadline: Instant, down: &mut bool) -> Result<(), String> {
    mouse(Some((from, bounds)), MOUSEEVENTF_MOVE);
    std::thread::sleep(Duration::from_millis(40));
    // never press the button on something else than the window of ours
    let under = unsafe { WindowFromPoint(POINT { x: from.0, y: from.1 }) };
    if under != window {
        return Err("the source window is covered".into());
    }
    mouse(None, MOUSEEVENTF_LEFTDOWN);
    *down = true;
    if !wait_for(&shared.started, Duration::from_millis(1000)) {
        return Err("the window did not start the drag".into());
    }
    std::thread::sleep(Duration::from_millis(30));
    for p in steps(from, target, STEPS) {
        if Instant::now() >= deadline {
            return Err("too slow".into());
        }
        mouse(Some((p, bounds)), MOUSEEVENTF_MOVE);
        std::thread::sleep(STEP_TIME);
    }
    std::thread::sleep(SETTLE);
    Ok(())
}

fn wait_for(flag: &AtomicBool, time: Duration) -> bool {
    let end = Instant::now() + time;
    while !flag.load(Ordering::Acquire) {
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

fn cursor() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}

/// The virtual screen: left, top, width, height.
fn virtual_screen() -> (i32, i32, i32, i32) {
    unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(2),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(2),
        )
    }
}

/// A mouse input: to a pixel of the virtual screen ( `Some` ), or where the pointer is.
fn mouse(to: Option<((i32, i32), (i32, i32, i32, i32))>, flags: MOUSE_EVENT_FLAGS) {
    let (dx, dy, flags) = match to {
        Some(((x, y), (vx, vy, vw, vh))) => {
            let nx = ((x - vx) as i64 * 65535 + (vw as i64 - 1) / 2) / (vw as i64 - 1).max(1);
            let ny = ((y - vy) as i64 * 65535 + (vh as i64 - 1) / 2) / (vh as i64 - 1).max(1);
            (nx as i32, ny as i32, flags | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK)
        }
        None => (0, 0, flags),
    };
    let input = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } } };
    unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
}

/// Where the drag starts: the pointer where it is, clamped into the screen; if it is next to the target - too near for a drag - a
/// point 80 pixels to the side of the target.
fn source_point(cursor: (i32, i32), target: (i32, i32), bounds: (i32, i32, i32, i32)) -> (i32, i32) {
    let (vx, vy, vw, vh) = bounds;
    let clamp = |(x, y): (i32, i32)| (x.clamp(vx + SOURCE, vx + vw - SOURCE), y.clamp(vy + SOURCE, vy + vh - SOURCE));
    let (dx, dy) = (cursor.0 - target.0, cursor.1 - target.1);
    if dx * dx + dy * dy >= 48 * 48 {
        return clamp(cursor);
    }
    let side = if target.0 - 80 >= vx + SOURCE { -80 } else { 80 };
    clamp((target.0 + side, target.1))
}

/// `n` points from `from` to `to`, the last one `to`.
fn steps(from: (i32, i32), to: (i32, i32), n: usize) -> Vec<(i32, i32)> {
    (1..=n).map(|i| (from.0 + (to.0 - from.0) * i as i32 / n as i32, from.1 + (to.1 - from.1) * i as i32 / n as i32)).collect()
}

// ── the window of the source ──

/// The thread of the window: it is the STA of OLE, and runs the messages until the window is closed.
fn source_thread(at: (i32, i32), hdrop: Vec<u8>, shared: Arc<Shared>, deadline: Instant, ready: mpsc::Sender<Result<isize, String>>, end: mpsc::Sender<()>) {
    super::desktop::follow();
    // SAFETY: calls of the system on this thread; the window and the objects are made and freed here only.
    unsafe {
        if let Err(e) = OleInitialize(None) {
            let _ = ready.send(Err(format!("no OLE: {e}")));
            return;
        }
        match make_window(at, hdrop, shared, deadline) {
            Err(why) => {
                let _ = ready.send(Err(why));
            }
            Ok(window) => {
                // nobody waits for it any more ( the drop gave up ): the window goes, it must not stay over the desktop
                if ready.send(Ok(window.0 as isize)).is_err() {
                    let _ = DestroyWindow(window);
                }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
        JOB.with(|j| j.borrow_mut().take());
        OleUninitialize();
    }
    let _ = end.send(());
}

unsafe fn make_window(at: (i32, i32), hdrop: Vec<u8>, shared: Arc<Shared>, deadline: Instant) -> Result<HWND, String> {
    static CLASS: OnceLock<()> = OnceLock::new();
    CLASS.get_or_init(|| {
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: w!("RemoteDeskDragSource"),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        };
        RegisterClassW(&class);
    });
    let window = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        w!("RemoteDeskDragSource"),
        w!(""),
        WS_POPUP,
        at.0 - SOURCE / 2,
        at.1 - SOURCE / 2,
        SOURCE,
        SOURCE,
        None,
        None,
        None,
        None,
    )
    .map_err(|e| format!("no source window: {e}"))?;
    // nearly clear, but a window the mouse hits: a layered window is hit by its alpha, not by its pixels
    let _ = SetLayeredWindowAttributes(window, windows::Win32::Foundation::COLORREF(0), 6, LWA_ALPHA);
    let _ = SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE); // the viewer does not see it
    let data: IDataObject = Files { hdrop, effect: preferred_effect_format(), }.into();
    let source: IDropSource = Source { deadline }.into();
    JOB.with(|j| *j.borrow_mut() = Some(Job { data, source, shared }));
    let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    Ok(window)
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONDOWN => {
            // the job is taken out first: the modal loop of OLE dispatches messages, this window's too
            if let Some(job) = JOB.with(|j| j.borrow_mut().take()) {
                job.shared.started.store(true, Ordering::Release);
                let mut effect = DROPEFFECT_NONE;
                let result = DoDragDrop(&job.data, &job.source, DROPEFFECT_COPY, &mut effect);
                job.shared.effect.store(if result == DRAGDROP_S_DROP { effect.0 } else { DROPEFFECT_NONE.0 }, Ordering::Release);
                job.shared.done.store(true, Ordering::Release);
            }
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

// ── the drop source ──

#[implement(IDropSource)]
struct Source {
    deadline: Instant,
}

impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        if escape.as_bool() || Instant::now() >= self.deadline {
            DRAGDROP_S_CANCEL
        } else if keys.0 & MK_LBUTTON.0 == 0 {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _effect: DROPEFFECT) -> HRESULT { DRAGDROP_S_USEDEFAULTCURSORS }
}

// ── the data: the files, and that they are copied ──

/// The id of the format "Preferred DropEffect".
fn preferred_effect_format() -> u16 { unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) as u16 } }

#[implement(IDataObject)]
struct Files {
    /// The `DROPFILES` and the paths.
    hdrop:  Vec<u8>,
    /// The id of "Preferred DropEffect".
    effect: u16,
}

impl Files_Impl {
    /// The bytes of a format, or why there are none.
    fn bytes(&self, f: &FORMATETC) -> Result<Vec<u8>, HRESULT> {
        if f.dwAspect != DVASPECT_CONTENT.0 as u32 {
            return Err(DV_E_DVASPECT);
        }
        if f.cfFormat == CF_HDROP.0 {
            if f.tymed & TYMED_HGLOBAL.0 as u32 == 0 {
                return Err(DV_E_TYMED);
            }
            Ok(self.hdrop.clone())
        } else if f.cfFormat == self.effect {
            if f.tymed & TYMED_HGLOBAL.0 as u32 == 0 {
                return Err(DV_E_TYMED);
            }
            Ok(DROPEFFECT_COPY.0.to_le_bytes().to_vec())
        } else {
            Err(DV_E_FORMATETC)
        }
    }
}

fn format(id: u16) -> FORMATETC {
    FORMATETC { cfFormat: id, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0 as u32, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 }
}

impl IDataObject_Impl for Files_Impl {
    fn GetData(&self, format: *const FORMATETC) -> windows::core::Result<STGMEDIUM> {
        let bytes = self.bytes(unsafe { &*format }).map_err(windows::core::Error::from)?;
        unsafe {
            let global = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
            let at = GlobalLock(global);
            if at.is_null() {
                let _ = GlobalFree(Some(global));
                return Err(windows::core::Error::from(E_NOTIMPL));
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), at.cast::<u8>(), bytes.len());
            let _ = GlobalUnlock(global);
            Ok(STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: global }, pUnkForRelease: ManuallyDrop::new(None) })
        }
    }

    fn GetDataHere(&self, _format: *const FORMATETC, _medium: *mut STGMEDIUM) -> windows::core::Result<()> { Err(E_NOTIMPL.into()) }

    fn QueryGetData(&self, format: *const FORMATETC) -> HRESULT {
        match self.bytes(unsafe { &*format }) {
            Ok(_) => S_OK,
            Err(e) => e,
        }
    }

    fn GetCanonicalFormatEtc(&self, _format: *const FORMATETC, out: *mut FORMATETC) -> HRESULT {
        unsafe { (*out).ptd = std::ptr::null_mut() };
        DATA_S_SAMEFORMATETC
    }

    fn SetData(&self, _format: *const FORMATETC, _medium: *const STGMEDIUM, _release: BOOL) -> windows::core::Result<()> { Err(E_NOTIMPL.into()) }

    fn EnumFormatEtc(&self, direction: u32) -> windows::core::Result<IEnumFORMATETC> {
        if direction != DATADIR_GET.0 as u32 {
            return Err(E_NOTIMPL.into());
        }
        unsafe { SHCreateStdEnumFmtEtc(&[format(CF_HDROP.0), format(self.effect)]) }
    }

    fn DAdvise(&self, _format: *const FORMATETC, _flags: u32, _sink: windows::core::Ref<windows::Win32::System::Com::IAdviseSink>) -> windows::core::Result<u32> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }

    fn DUnadvise(&self, _connection: u32) -> windows::core::Result<()> { Err(OLE_E_ADVISENOTSUPPORTED.into()) }

    fn EnumDAdvise(&self) -> windows::core::Result<IEnumSTATDATA> { Err(OLE_E_ADVISENOTSUPPORTED.into()) }
}

/// A `DROPFILES` of the paths: 20 bytes ( the offset of the names, the point of the drop, not in the non-client area, wide ), then
/// each path in UTF-16 with its end, and one more end after the last.
fn dropfiles(paths: &[PathBuf], at: (i32, i32)) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    let mut bytes = Vec::with_capacity(20 + paths.len() * 64);
    bytes.extend_from_slice(&20u32.to_le_bytes());
    bytes.extend_from_slice(&at.0.to_le_bytes());
    bytes.extend_from_slice(&at.1.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    for path in paths {
        for unit in path.as_os_str().encode_wide() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes.extend_from_slice(&[0, 0]);
    }
    bytes.extend_from_slice(&[0, 0]);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paths of a wide `DROPFILES`.
    fn parse(bytes: &[u8]) -> Vec<String> {
        let first = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
        assert_eq!(u32::from_le_bytes(bytes[16..20].try_into().unwrap()), 1, "wide");
        let units: Vec<u16> = bytes[first..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        units.split(|&u| u == 0).take_while(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
    }

    #[test]
    fn dropfiles_layout() {
        let bytes = dropfiles(&[PathBuf::from(r"C:\a b\c.txt"), PathBuf::from("D:\\Папка\\файл 日本語.txt")], (-5, 77));
        assert_eq!(&bytes[..4], &20u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &(-5i32).to_le_bytes());
        assert_eq!(&bytes[8..12], &77i32.to_le_bytes());
        assert_eq!(&bytes[12..16], &[0; 4]); // not in the non-client area
        assert_eq!(&bytes[16..20], &1u32.to_le_bytes()); // wide
        assert_eq!(&bytes[bytes.len() - 4..], &[0; 4]); // the end of the last, and of the list
        assert_eq!(parse(&bytes), [r"C:\a b\c.txt", "D:\\Папка\\файл 日本語.txt"]);
        // no paths: the list is the one end
        assert_eq!(dropfiles(&[], (0, 0)).len(), 22);
    }

    #[test]
    fn steps_end_at_the_target() {
        let s = steps((0, 100), (80, 20), 8);
        assert_eq!(s.len(), 8);
        assert_eq!(s[0], (10, 90));
        assert_eq!(*s.last().unwrap(), (80, 20));
        assert!(s.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1));
    }

    #[test]
    fn the_source_is_away_from_the_target() {
        let screen = (0, 0, 1920, 1080);
        assert_eq!(source_point((10, 10), (900, 500), screen), (24, 24)); // clamped into the screen
        assert_eq!(source_point((300, 400), (900, 500), screen), (300, 400)); // far: where it is
        assert_eq!(source_point((905, 505), (900, 500), screen), (820, 500)); // near: to the side
        assert_eq!(source_point((30, 30), (40, 30), screen), (120, 30)); // no room to the left: to the right
        assert_eq!(source_point((-1800, 50), (-1500, 300), (-1920, 0, 3840, 1080)), (-1800, 50)); // a display on the left
    }

    #[test]
    fn only_inside_the_staging_folder_is_removed() {
        let root = super::super::TestDir::new("dragdrop-clean");
        let staging = root.join("drop1");
        std::fs::create_dir_all(staging.join("folder")).unwrap();
        std::fs::write(staging.join("a.txt"), b"a").unwrap();
        std::fs::write(staging.join("folder").join("b.txt"), b"b").unwrap();
        std::fs::write(root.join("outside.txt"), b"o").unwrap();
        std::fs::write(staging.join("other.txt"), b"x").unwrap(); // not given
        clean(&staging, &[staging.join("a.txt"), staging.join("folder"), root.join("outside.txt"), staging.join("..").join("outside.txt")]);
        assert!(!staging.join("a.txt").exists() && !staging.join("folder").exists());
        assert!(root.join("outside.txt").exists(), "outside the staging folder");
        assert!(staging.join("other.txt").exists(), "not given, and the folder is not empty");
    }

    #[test]
    fn counting_files() {
        let root = super::super::TestDir::new("dragdrop-count");
        std::fs::create_dir_all(root.join("d").join("e")).unwrap();
        for f in ["x.txt", "d/y.txt", "d/e/z.txt"] {
            std::fs::write(root.join(f), b"1").unwrap();
        }
        assert_eq!(count_files(&[root.join("x.txt"), root.join("d")], 100), 3);
        assert_eq!(count_files(&[root.to_path_buf()], 2), 2);
    }

    // ── a drop on a window of ours, with the real mouse ──

    use std::sync::Mutex;
    use windows::Win32::Foundation::POINTL;
    use windows::Win32::System::Ole::ReleaseStgMedium;
    use windows::Win32::System::Ole::{IDropTarget, IDropTarget_Impl, RegisterDragDrop, RevokeDragDrop};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, IsWindow, PeekMessageW, PM_REMOVE, WS_VISIBLE};

    #[derive(Default)]
    struct Seen {
        entered: bool,
        paths:   Vec<String>,
        effect:  u32,
    }

    #[implement(IDropTarget)]
    struct Target(Arc<Mutex<Seen>>);

    impl IDropTarget_Impl for Target_Impl {
        fn DragEnter(&self, _data: windows::core::Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            self.0.lock().unwrap().entered = true;
            unsafe { *effect = DROPEFFECT_COPY };
            Ok(())
        }

        fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            unsafe { *effect = DROPEFFECT_COPY };
            Ok(())
        }

        fn DragLeave(&self) -> windows::core::Result<()> { Ok(()) }

        fn Drop(&self, data: windows::core::Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> windows::core::Result<()> {
            let data = data.ok()?;
            unsafe {
                let mut medium = data.GetData(&format(CF_HDROP.0))?;
                let global = medium.u.hGlobal;
                let at = GlobalLock(global).cast::<u8>();
                // the DROPFILES, then the names: the list ends at the empty name; the size is of the allocation
                let size = windows::Win32::System::Memory::GlobalSize(global);
                let bytes = std::slice::from_raw_parts(at, size).to_vec();
                let _ = GlobalUnlock(global);
                ReleaseStgMedium(&mut medium);
                let mut seen = self.0.lock().unwrap();
                seen.paths = parse(&bytes);
                seen.effect = (*effect).0;
                *effect = DROPEFFECT_COPY;
            }
            Ok(())
        }
    }

    /// Run with `REMOTEDESK_REAL_DROP_TEST=1`: it moves the real mouse for about a second, over a window of the test only.
    #[test]
    fn a_real_drop_on_a_window_of_ours() {
        if std::env::var_os("REMOTEDESK_REAL_DROP_TEST").is_none() {
            return eprintln!("skipped: set REMOTEDESK_REAL_DROP_TEST=1 ( it moves the real mouse )");
        }
        super::super::capture::dpi_aware();
        let staging = super::super::TestDir::new("dragdrop-real");
        let paths = [staging.join("one two.txt"), staging.join("файл 日本.txt")];
        for p in &paths {
            std::fs::write(p, b"data").unwrap();
        }

        let seen = Arc::new(Mutex::new(Seen::default()));
        let (ready_tx, ready_rx) = mpsc::channel::<(isize, (i32, i32))>();
        let stop = Arc::new(AtomicBool::new(false));
        let target_thread = {
            let (seen, stop) = (seen.clone(), stop.clone());
            std::thread::spawn(move || unsafe {
                OleInitialize(None).unwrap();
                let class = WNDCLASSW { lpfnWndProc: Some(test_proc), lpszClassName: w!("RemoteDeskDropTest"), ..Default::default() };
                RegisterClassW(&class);
                let (vx, vy, vw, vh) = virtual_screen();
                let _ = (vw, vh);
                let (x, y, wd, ht) = (vx + 300, vy + 300, 300, 200);
                let window = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("RemoteDeskDropTest"), w!("drop test"), WS_POPUP | WS_VISIBLE, x, y, wd, ht, None, None, None, None).unwrap();
                let target: IDropTarget = Target(seen).into();
                RegisterDragDrop(window, &target).unwrap();
                ready_tx.send((window.0 as isize, (x + wd / 2, y + ht / 2))).unwrap();
                let mut msg = MSG::default();
                while !stop.load(Ordering::Acquire) {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                let _ = RevokeDragDrop(window);
                let _ = DestroyWindow(window);
                assert!(!IsWindow(Some(window)).as_bool());
                OleUninitialize();
            })
        };
        let (_, centre) = ready_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        let before = cursor();
        let outcome = perform(centre, &paths);
        stop.store(true, Ordering::Release);
        target_thread.join().unwrap();
        let after = cursor();
        let seen = seen.lock().unwrap();
        eprintln!("outcome {outcome:?}, entered {}, paths {:?}, effect {}, cursor {before:?} -> {after:?}", seen.entered, seen.paths, seen.effect);
        assert_eq!(outcome, Outcome::Dropped(DROPEFFECT_COPY.0));
        assert_eq!(seen.paths, paths.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>());
        assert_eq!(seen.effect & DROPEFFECT_COPY.0, DROPEFFECT_COPY.0);
        assert!(unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x01) } as u16 & 0x8000 == 0, "the left button is up");
    }

    unsafe extern "system" fn test_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT { DefWindowProcW(window, message, wparam, lparam) }
}
