// The files on Linux: the Downloads folder of the user ( XDG ), the dialog to pick a file - of the portal FileChooser.

use std::path::PathBuf;

/// The Downloads folder of the user.
pub fn downloads() -> std::io::Result<PathBuf> {
    let folder = dirs::download_dir().or_else(|| dirs::home_dir().map(|h| h.join("Downloads"))).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no Downloads folder"))?;
    // a new account has none until a program makes it
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// The dialog of the desktop on the screen of the machine: the file its user picked, none when cancelled.
pub fn pick() -> Option<PathBuf> { rfd::FileDialog::new().set_title("AdHoc RemoteDesk: the file to send to the viewer").pick_file() }

/// Work can be done as the user: a program of a user is that user.
pub fn user_present() -> bool { true }

/// `f` as the user of the machine: the program is that user.
pub fn as_user<T>(f: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> { f() }
