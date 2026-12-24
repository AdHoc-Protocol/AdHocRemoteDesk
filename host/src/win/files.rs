// The files on Windows: the Downloads and Desktop folders of the user, the dialog to pick a file, work done as the user of the console.

use std::path::PathBuf;

use windows::core::w;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{FileOpenDialog, FOLDERID_Desktop, FOLDERID_Downloads, IFileOpenDialog, SHGetKnownFolderPath, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, KNOWN_FOLDER_FLAG, SIGDN_FILESYSPATH};

/// The Downloads folder of the user. The worker of the service runs as the system: the folder of the user at the console, else - nobody
/// logged in - one of the program in ProgramData.
pub fn downloads() -> std::io::Result<PathBuf> {
    let user = if crate::session::autostart() { console_user() } else { None };
    if crate::session::autostart() && user.is_none() {
        let data = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        let folder = data.join("AdHoc RemoteDesk").join("received");
        std::fs::create_dir_all(&folder)?;
        let _ = super::service::protect_folder(&data.join("AdHoc RemoteDesk")); // the users read what came, and add nothing to it
        return Ok(folder);
    }
    unsafe {
        let got = SHGetKnownFolderPath(&FOLDERID_Downloads, KNOWN_FOLDER_FLAG(0), user);
        if let Some(token) = user {
            let _ = windows::Win32::Foundation::CloseHandle(token);
        }
        let path = got.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))?;
        let folder = path.to_string();
        CoTaskMemFree(Some(path.0 as _));
        // a folder whose name is no text is no folder to write to: not the current directory
        folder.map(PathBuf::from).map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "the Downloads folder has a name that is no text"))
    }
}

/// Work can be done as the user of the console: the program of a user is that user; the worker of the service needs one logged in.
pub fn user_present() -> bool {
    if !crate::session::autostart() {
        return true;
    }
    console_user().map(|token| unsafe { let _ = windows::Win32::Foundation::CloseHandle(token); }).is_some()
}

/// The token of the user logged in at the console: the system may ask for it. None - nobody is logged in.
pub(super) fn console_user() -> Option<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::System::RemoteDesktop::{WTSGetActiveConsoleSessionId, WTSQueryUserToken};
    let mut token = windows::Win32::Foundation::HANDLE::default();
    // SAFETY: a call of the system; the token is closed by the caller.
    unsafe { WTSQueryUserToken(WTSGetActiveConsoleSessionId(), &mut token) }.ok().map(|_| token)
}

/// The dialog of Windows on the screen of the machine: the file its user picked, none when cancelled.
pub fn pick() -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = dialog.SetTitle(w!("AdHoc RemoteDesk: the file to send to the viewer"));
        if let Ok(options) = dialog.GetOptions() {
            let _ = dialog.SetOptions(options | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        }
        dialog.Show(None).ok()?; // cancelled
        let item = dialog.GetResult().ok()?;
        let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = PathBuf::from(name.to_string().ok()?);
        CoTaskMemFree(Some(name.0 as _));
        Some(path)
    }
}

/// The Desktop folder of the user at the console - of the user that runs the program, else, for the worker of the service, run by the
/// system, of the one logged in at the console. None - nobody is, or the folder cannot be read.
pub fn desktop() -> Option<PathBuf> { known(&FOLDERID_Desktop) }

/// A known folder of the user at the console ( Documents, Pictures… ): of the user that runs the program, else, for the worker of the
/// service, of the one logged in at the console. None - nobody is, or the folder cannot be read.
pub fn known(id: &windows::core::GUID) -> Option<PathBuf> {
    let user = if crate::session::autostart() { Some(console_user()?) } else { None };
    // SAFETY: calls of the system; the token is closed here, the string it gave is freed once.
    unsafe {
        let got = SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), user);
        if let Some(token) = user {
            let _ = windows::Win32::Foundation::CloseHandle(token);
        }
        let path = got.ok()?;
        let folder = path.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(path.0 as _));
        folder
    }
}

thread_local! {
    /// How many `Impersonation`s of this thread live: only the first impersonates, only the last one dropped reverts.
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// This thread acts as the user of the console until it is dropped: what the system lets only the user is not done by the service.
/// Always reverted - when it is dropped, and so on a panic. One inside another changes nothing: the outer one is still the user
/// when the inner one ends.
pub struct Impersonation {
    /// Counted in `DEPTH`.
    counted: bool,
    /// This one began the impersonation, and ends it.
    outer:   bool,
}

impl Impersonation {
    /// The worker of the service runs as the system: the thread takes the token of the user at the console. A program run by a
    /// user is that user already: nothing changes. Err - the service has no user to act as.
    pub fn begin() -> std::io::Result<Self> {
        use windows::Win32::Security::ImpersonateLoggedOnUser;
        if !crate::session::autostart() {
            return Ok(Impersonation { counted: false, outer: false });
        }
        let depth = DEPTH.with(|d| d.get());
        if depth > 0 {
            DEPTH.with(|d| d.set(depth + 1));
            return Ok(Impersonation { counted: true, outer: false });
        }
        let token = console_user().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::PermissionDenied, "nobody is logged in to write as"))?;
        // SAFETY: a call of the system with a live token, closed after it: the thread keeps its own copy.
        let result = unsafe { ImpersonateLoggedOnUser(token) };
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(token);
        }
        result.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))?;
        DEPTH.with(|d| d.set(1));
        Ok(Impersonation { counted: true, outer: true })
    }
}

impl Drop for Impersonation {
    fn drop(&mut self) {
        if self.counted {
            DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        }
        if self.outer {
            // SAFETY: a call of the system; it only ends what `begin` began on this thread.
            let _ = unsafe { windows::Win32::Security::RevertToSelf() };
        }
    }
}

/// `f` as the user of the console: a folder or a file made in it is made with the rights of that user - where the user cannot write,
/// the service does not. The program of a user does it as it is.
pub fn as_user<T>(f: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> {
    let _as = Impersonation::begin()?;
    f()
}
