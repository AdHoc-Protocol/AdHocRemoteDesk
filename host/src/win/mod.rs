// The machine on Windows: the same functions as the other systems give, made of the APIs of Windows.

mod capture;
mod encode;
mod gdi;
mod gpu;
mod wgc;

pub mod browse;
pub mod catcher;
pub mod clip;
pub mod files;
pub mod input;
pub mod marks;
pub mod mode;
pub mod desktop;
pub mod droptarget;
pub mod dragdrop;
pub mod power;
pub mod privacy;
pub mod rights;
pub mod service;
pub mod sound;
pub mod video;

/// The guard of a mutex, also when a thread panicked holding it: the window procedures and the callbacks of the system cannot unwind,
/// and what these locks guard is a plain value, whole after any panic.
pub(crate) fn locked<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> { mutex.lock().unwrap_or_else(|e| e.into_inner()) }

/// A folder of a test of its own under the temporary directory - `ADHOC_TEST_DIR` when that is set - made empty, and removed again
/// when it is dropped, a failed test too.
#[cfg(test)]
pub(crate) struct TestDir(std::path::PathBuf);

#[cfg(test)]
impl TestDir {
    pub fn new(name: &str) -> Self {
        let base = std::env::var_os("ADHOC_TEST_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let dir = base.join(format!("adhoc-remotedesk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the folder of the test");
        TestDir(dir)
    }
}

#[cfg(test)]
impl std::ops::Deref for TestDir {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path { &self.0 }
}

#[cfg(test)]
impl Drop for TestDir {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// Before anything: a crash told, not a window closed in silence; the coordinates of the desktop in physical pixels - the capture
/// and the input agree on them.
pub fn init() {
    crate::lib::network::failure::catch_crashes();
    capture::dpi_aware();
    quick_edit_off();
}

/// Runs the host on this thread.
pub fn main(run: fn()) {
    run();
    quick_edit_back();
}

// ── the console: a click that selects text stops the program ──
//
// With QuickEdit on, a click or a selection in the console freezes every thread that writes to it - the host would stop answering until
// a key is pressed. It is off while the host runs ( the program does not read the mouse ), and back as it was when the host ends.

#[link(name = "kernel32")]
extern "system" {
    fn GetStdHandle(which: u32) -> isize;
    fn GetConsoleMode(handle: isize, mode: *mut u32) -> i32;
    fn SetConsoleMode(handle: isize, mode: u32) -> i32;
}

const STD_INPUT_HANDLE: u32 = -10i32 as u32;
const ENABLE_QUICK_EDIT_MODE: u32 = 0x40;
const ENABLE_EXTENDED_FLAGS: u32 = 0x80;

/// The mode of the console input before QuickEdit was turned off; None - it was not.
static CONSOLE_MODE: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(None);

/// `mode` without QuickEdit: the flag of it is only taken off when the extended flags are on.
const fn without_quick_edit(mode: u32) -> u32 { (mode | ENABLE_EXTENDED_FLAGS) & !ENABLE_QUICK_EDIT_MODE }

fn quick_edit_off() {
    // a console reads: a service, a redirected input - none
    let mut mode = 0u32;
    // SAFETY: the handle of the input is the system's, `mode` is ours
    let off = unsafe {
        let input = GetStdHandle(STD_INPUT_HANDLE);
        if input == 0 || input == -1 || GetConsoleMode(input, &mut mode) == 0 || mode & ENABLE_QUICK_EDIT_MODE == 0 {
            return;
        }
        SetConsoleMode(input, without_quick_edit(mode)) != 0
    };
    if off {
        *locked(&CONSOLE_MODE) = Some(mode);
        crate::console::at_exit(quick_edit_back);
    }
}

fn quick_edit_back() {
    let Some(mode) = locked(&CONSOLE_MODE).take() else { return };
    // SAFETY: as above
    unsafe {
        let input = GetStdHandle(STD_INPUT_HANDLE);
        if input != 0 && input != -1 {
            SetConsoleMode(input, mode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_of_the_console_loses_quick_edit_only() {
        assert_eq!(without_quick_edit(0x1F7), 0x1B7 | ENABLE_EXTENDED_FLAGS);
        assert_eq!(without_quick_edit(0x1F7) & ENABLE_QUICK_EDIT_MODE, 0);
        assert_eq!(without_quick_edit(0x7), 0x7 | ENABLE_EXTENDED_FLAGS);
        assert_eq!(STD_INPUT_HANDLE, 0xFFFF_FFF6);
    }
}
