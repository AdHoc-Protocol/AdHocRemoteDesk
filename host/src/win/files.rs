// The files on Windows: the Downloads folder of the user, the dialog to pick a file.

use std::path::PathBuf;

use windows::core::w;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{FileOpenDialog, FOLDERID_Downloads, IFileOpenDialog, SHGetKnownFolderPath, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, KNOWN_FOLDER_FLAG, SIGDN_FILESYSPATH};

/// The Downloads folder of the user. The worker of the service runs as the system: the folder of the user at the console, else - nobody
/// logged in - one of the program in ProgramData.
pub fn downloads() -> std::io::Result<PathBuf> {
    let user = if crate::session::autostart() { console_user() } else { None };
    if crate::session::autostart() && user.is_none() {
        let data = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        let folder = data.join("AdHoc RemoteDesk").join("received");
        std::fs::create_dir_all(&folder)?;
        return Ok(folder);
    }
    unsafe {
        let got = SHGetKnownFolderPath(&FOLDERID_Downloads, KNOWN_FOLDER_FLAG(0), user);
        if let Some(token) = user {
            let _ = windows::Win32::Foundation::CloseHandle(token);
        }
        let path = got.map_err(|e| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF))?;
        let folder = PathBuf::from(path.to_string().unwrap_or_default());
        CoTaskMemFree(Some(path.0 as _));
        Ok(folder)
    }
}

/// The token of the user logged in at the console: the system may ask for it. None - nobody is logged in.
fn console_user() -> Option<windows::Win32::Foundation::HANDLE> {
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
