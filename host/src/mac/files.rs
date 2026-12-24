// The files on macOS: the Downloads folder of the user, the dialog to pick a file - on the main thread, as AppKit wants.

use std::path::PathBuf;

/// The Downloads folder of the user.
pub fn downloads() -> std::io::Result<PathBuf> {
    dirs::download_dir().or_else(|| dirs::home_dir().map(|h| h.join("Downloads"))).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no Downloads folder"))
}

/// The dialog of macOS on the screen of the machine: the file its user picked, none when cancelled.
pub fn pick() -> Option<PathBuf> { super::on_main(|| rfd::FileDialog::new().set_title("AdHoc RemoteDesk: the file to send to the viewer").pick_file()).flatten() }

/// Work can be done as the user: a program of a user is that user.
pub fn user_present() -> bool { true }

/// `f` as the user of the machine: the program is that user.
pub fn as_user<T>(f: impl FnOnce() -> std::io::Result<T>) -> std::io::Result<T> { f() }
