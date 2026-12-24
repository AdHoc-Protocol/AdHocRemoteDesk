// The desktop that takes the input now: the user's, or Winlogon's - the login screen, the prompt of UAC, Ctrl+Alt+Del. The worker of the
// service runs as the system, and may go there: the thread that captures, and the one that injects, follow the input to whichever
// desktop has it. A program run by a user cannot open Winlogon's desktop: for it nothing changes.

use std::cell::Cell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{GENERIC_ALL, HANDLE};
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, GetThreadDesktop, GetUserObjectInformationW, OpenInputDesktop, SetThreadDesktop, DESKTOP_ACCESS_FLAGS, DESKTOP_CONTROL_FLAGS,
    HDESK, UOI_NAME,
};
use windows::Win32::System::Threading::GetCurrentThreadId;

thread_local! {
    /// The desktop this thread was moved to, opened here: closed when it moves again.
    static OURS: Cell<isize> = const { Cell::new(0) };
    /// When this thread looked last.
    static LOOKED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// The name of a desktop.
fn name(desktop: HDESK) -> Option<String> {
    let mut buffer = [0u16; 64];
    let mut needed = 0u32;
    // SAFETY: the buffer is as long as said; the handle is a live desktop.
    unsafe {
        GetUserObjectInformationW(HANDLE(desktop.0), UOI_NAME, Some(buffer.as_mut_ptr().cast()), (buffer.len() * 2) as u32, Some(&mut needed)).ok()?;
    }
    let n = buffer.iter().position(|&u| u == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..n]))
}

/// This thread goes to the desktop that takes the input, if it is another: before a capture is made, and before input is injected.
/// Only the worker of the service: the program of a user stays where it is.
pub fn follow() {
    if !crate::session::autostart() {
        return;
    }
    // SAFETY: calls of the system on this thread; a desktop opened here is closed here, once.
    unsafe {
        let Ok(input) = OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_ACCESS_FLAGS(GENERIC_ALL.0)) else { return };
        let current = GetThreadDesktop(GetCurrentThreadId()).ok();
        if current.is_some_and(|c| name(c) == name(input)) {
            let _ = CloseDesktop(input);
            return;
        }
        if SetThreadDesktop(input).is_err() {
            let _ = CloseDesktop(input); // the thread has a window or a hook: it stays
            return;
        }
        let before = OURS.with(|o| o.replace(input.0 as isize));
        if before != 0 {
            let _ = CloseDesktop(HDESK(before as _));
        }
    }
}

/// `follow`, at most four times a second: the input of the viewer comes many times a second.
pub fn follow_now_and_then() {
    if !crate::session::autostart() {
        return;
    }
    let now = Instant::now();
    let due = LOOKED.with(|l| l.get().is_none_or(|t| now.duration_since(t) >= Duration::from_millis(250)));
    if due {
        LOOKED.with(|l| l.set(Some(now)));
        follow();
    }
}
