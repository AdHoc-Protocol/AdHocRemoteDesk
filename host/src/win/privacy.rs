// The privacy mode on Windows: a black window over all the displays, topmost, that the mouse goes through - and that the capture does
// not see ( WDA_EXCLUDEFROMCAPTURE, Windows 10 2004 and later ): the viewer sees the desktop under it. Hooks of the low level drop
// what the mouse and the keyboard of the machine do; the input of the viewer is injected, and goes on. A thread of its own owns the
// window and the hooks, as long as the mode is on.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::mpsc;

use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, DrawTextW, EndPaint, GetStockObject, SetBkMode, SetTextColor, BLACK_BRUSH, DT_CENTER, DT_SINGLELINE, DT_VCENTER, HBRUSH,
    PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW, GetSystemMetrics,
    PostMessageW, PostQuitMessage, RegisterClassW, SetLayeredWindowAttributes, SetWindowDisplayAffinity, SetWindowsHookExW, ShowWindow,
    UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLMHF_INJECTED, LWA_ALPHA, MSG, MSLLHOOKSTRUCT, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNOACTIVATE, WDA_EXCLUDEFROMCAPTURE, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_CLOSE, WM_DESTROY, WM_PAINT, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    WS_POPUP,
};

/// The black window while the mode is on.
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// The system has the mode: Windows 10 and later; one that cannot keep the window from the capture fails `on`.
pub fn supported() -> bool { true }

/// Covers the displays and stops the input of the machine: false - it could not.
pub fn on() -> bool {
    if WINDOW.load(Ordering::Acquire) != 0 {
        return true;
    }
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("privacy".into()).spawn(move || run(tx));
    spawned.is_ok() && rx.recv().unwrap_or(false)
}

/// Uncovers the displays, and the input of the machine works again.
pub fn off() {
    let window = WINDOW.swap(0, Ordering::AcqRel);
    if window != 0 {
        // SAFETY: a message to a window of this process; its thread closes it.
        unsafe { let _ = PostMessageW(Some(HWND(window as _)), WM_CLOSE, WPARAM(0), LPARAM(0)); }
    }
}

fn run(ready: mpsc::Sender<bool>) {
    // SAFETY: calls of the system on this thread; the window and the hooks are made and freed here only.
    unsafe {
        let instance = GetModuleHandleW(None).ok();
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: w!("RemoteDeskPrivacy"),
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            hInstance: instance.map(Into::into).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (width, height) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        let style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let Ok(window) = CreateWindowExW(style, w!("RemoteDeskPrivacy"), w!(""), WS_POPUP, x, y, width, height, None, None, class.hInstance.into(), None) else {
            let _ = ready.send(false);
            return;
        };
        // opaque, and the mouse goes through: a layered window with WS_EX_TRANSPARENT is not hit
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 255, LWA_ALPHA);
        // the capture does not see it: without that the viewer would see black too - no mode then
        if SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE).is_err() {
            let _ = DestroyWindow(window);
            let _ = ready.send(false);
            return;
        }
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), instance.map(Into::into), 0).ok();
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), instance.map(Into::into), 0).ok();
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        WINDOW.store(window.0 as isize, Ordering::Release);
        let _ = ready.send(true);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }
        for hook in [keyboard, mouse].into_iter().flatten() {
            let _ = UnhookWindowsHookEx(hook);
        }
    }
}

/// Keys of the keyboard of the machine are dropped; the injected ones - of the viewer - go on.
unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: for a code of 0 or more, lparam points to a KBDLLHOOKSTRUCT, as the system documents.
    if code >= 0 && (*(lparam.0 as *const KBDLLHOOKSTRUCT)).flags.0 & LLKHF_INJECTED.0 == 0 {
        return LRESULT(1);
    }
    CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam)
}

/// The mouse of the machine is dropped; the injected one goes on.
unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: for a code of 0 or more, lparam points to a MSLLHOOKSTRUCT.
    if code >= 0 && (*(lparam.0 as *const MSLLHOOKSTRUCT)).flags & LLMHF_INJECTED == 0 {
        return LRESULT(1);
    }
    CallNextHookEx(Some(HHOOK::default()), code, wparam, lparam)
}

unsafe extern "system" fn window_proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(window, &mut paint);
            let mut rect = RECT::default();
            let _ = GetClientRect(window, &mut rect);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x0080_8080));
            let mut text: Vec<u16> = "AdHoc RemoteDesk: someone works on this computer from afar".encode_utf16().collect();
            DrawTextW(dc, &mut text, &mut rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            let _ = EndPaint(window, &paint);
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(window);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}
