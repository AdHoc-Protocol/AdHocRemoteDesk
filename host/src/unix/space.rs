// What the roots of the file panel ( browse.rs of Linux, macOS, Android ) share: the free and the total room of a folder, asked in a
// thread of its own - a network disk that does not answer would hold the whole list - and the path as the wire has it.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

/// What a folder said when asked for its room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Space {
    /// It is not there, not a folder, or the system refused it.
    Gone,
    /// It did not answer in time: a network disk that sleeps. It may be there.
    Slow,
    /// Bytes free for this user, bytes in all; `fs` is the name of the file system where the system tells it ( macOS ), else empty.
    Known { free: u64, total: u64, fs: String },
}

/// The room of every folder of `paths`, in the same order: all are asked at once, and what has not answered after `wait` is `Slow`.
pub fn spaces(paths: &[PathBuf], wait: Duration) -> Vec<Space> {
    let (sender, answers) = channel();
    let mut out = vec![Space::Slow; paths.len()];
    let mut asked = 0;
    for (i, path) in paths.iter().enumerate() {
        let sender = sender.clone();
        let path = path.clone();
        // a thread that never returns is left behind: it waits in the system for the disk
        if std::thread::Builder::new().name("space".into()).spawn(move || { let _ = sender.send((i, ask(&path))); }).is_ok() {
            asked += 1;
        }
    }
    drop(sender);
    let end = Instant::now() + wait;
    for _ in 0..asked {
        match answers.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok((i, space)) => out[i] = space,
            Err(_) => break,
        }
    }
    out
}

fn ask(path: &Path) -> Space {
    use std::os::unix::ffi::OsStrExt;
    if !std::fs::metadata(path).is_ok_and(|m| m.is_dir()) {
        return Space::Gone;
    }
    let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return Space::Gone };
    // SAFETY: `c` is a C string; the structure is filled by the call and read after it said it did
    unsafe {
        let mut s: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c.as_ptr(), &mut s) != 0 {
            return Space::Gone;
        }
        let unit = if s.f_frsize > 0 { s.f_frsize as u64 } else { s.f_bsize as u64 };
        Space::Known { free: (s.f_bavail as u64).saturating_mul(unit), total: (s.f_blocks as u64).saturating_mul(unit), fs: fs_name(&c) }
    }
}

/// The name of the file system of the folder: macOS says it by `statfs`.
#[cfg(target_os = "macos")]
fn fs_name(c: &std::ffi::CStr) -> String {
    // SAFETY: as above
    unsafe {
        let mut s: libc::statfs = std::mem::zeroed();
        if libc::statfs(c.as_ptr(), &mut s) != 0 {
            return String::new();
        }
        std::ffi::CStr::from_ptr(s.f_fstypename.as_ptr()).to_string_lossy().into_owned()
    }
}

#[cfg(not(target_os = "macos"))]
fn fs_name(_: &std::ffi::CStr) -> String { String::new() }

/// The path as the wire has it: absolute, `/` between the parts, no `/` at the end but for the root itself, no empty part, no `.` or
/// `..`, at most 4096 characters and 64 parts. None - the path is none of those, or its name is not text.
pub fn wire(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    if !text.starts_with('/') || text.contains('\0') {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut parts = 0;
    for part in text.split('/').filter(|p| !p.is_empty()) {
        if part == "." || part == ".." {
            return None;
        }
        parts += 1;
        out.push('/');
        out.push_str(part);
    }
    if parts > 64 || out.chars().count() > 4096 {
        return None;
    }
    Some(if out.is_empty() { "/".into() } else { out })
}

/// The kind of a volume by the name of its file system, as macOS says it ( `statfs` ): the network, the optical disc, the file systems
/// of sticks and of disks from other systems; the rest - APFS, HFS+ - is a disk: macOS tells an external one from an internal only to
/// DiskArbitration, which the host does not use.
#[allow(dead_code)]
pub fn volume_kind(fs: &str) -> crate::browse::RootKind {
    use crate::browse::RootKind;
    match fs.to_ascii_lowercase().as_str() {
        "smbfs" | "nfs" | "afpfs" | "webdav" | "ftp" | "autofs" | "macfuse" | "osxfuse" | "fuse" => RootKind::Network,
        "cd9660" | "udf" | "cddafs" => RootKind::Optical,
        "msdos" | "exfat" | "ntfs" | "ufsd_ntfs" | "tuxera_ntfs" | "ext4" | "ext2" => RootKind::Removable,
        _ => RootKind::Disk,
    }
}

/// The folders a file `user-dirs.dirs` of XDG names: ( the key without `XDG_` and `_DIR`, its folder ). `$HOME` and `${HOME}` stand
/// for `home`; a line that is not `KEY="path"`, a path that is not absolute, and a folder that is `home` itself ( XDG's way to say
/// "none" ) are left out.
#[allow(dead_code)]
pub fn user_dirs(text: &str, home: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((key, value)) = line.split_once('=') else { continue };
        let Some(key) = key.trim().strip_prefix("XDG_").and_then(|k| k.strip_suffix("_DIR")) else { continue };
        let value = value.trim();
        let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\''))).unwrap_or(value);
        let Some(home_text) = home.to_str() else { continue };
        let path = if let Some(rest) = value.strip_prefix("${HOME}").or_else(|| value.strip_prefix("$HOME")) {
            if !rest.is_empty() && !rest.starts_with('/') {
                continue;
            }
            format!("{home_text}{rest}")
        } else {
            value.to_string()
        };
        let path = PathBuf::from(path.replace("\\\"", "\"").replace("\\\\", "\\"));
        if !path.is_absolute() || path.components().count() <= 1 || wire(&path) == wire(home) {
            continue;
        }
        out.push((key.to_string(), path));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wire_form() {
        assert_eq!(wire(Path::new("/")).as_deref(), Some("/"));
        assert_eq!(wire(Path::new("//")).as_deref(), Some("/"));
        assert_eq!(wire(Path::new("/home/x")).as_deref(), Some("/home/x"));
        assert_eq!(wire(Path::new("/home/x/")).as_deref(), Some("/home/x"));
        assert_eq!(wire(Path::new("/home//x")).as_deref(), Some("/home/x"));
        assert_eq!(wire(Path::new("/home/x y/ä")).as_deref(), Some("/home/x y/ä"));
        assert_eq!(wire(Path::new("/Volumes/USB")).as_deref(), Some("/Volumes/USB"));
        assert_eq!(wire(Path::new("home/x")), None);
        assert_eq!(wire(Path::new("")), None);
        assert_eq!(wire(Path::new("/home/../x")), None);
        assert_eq!(wire(Path::new("/home/./x")), None);
        let deep = format!("/{}", vec!["a"; 65].join("/"));
        assert_eq!(wire(Path::new(&deep)), None);
        let deep = format!("/{}", vec!["a"; 64].join("/"));
        assert!(wire(Path::new(&deep)).is_some());
        let long = format!("/{}", "a".repeat(4096));
        assert_eq!(wire(Path::new(&long)), None);
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            assert_eq!(wire(Path::new(std::ffi::OsStr::from_bytes(b"/home/\xff"))), None);
        }
    }

    #[test]
    fn the_user_dirs() {
        let text = "# This file is written by xdg-user-dirs-update\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_DOWNLOAD_DIR=\"${HOME}/Загрузки\"\n\
                    XDG_DOCUMENTS_DIR=\"/data/docs\"\nXDG_MUSIC_DIR=\"$HOME/\"\nXDG_PICTURES_DIR='$HOME/My Pictures'\nXDG_VIDEOS_DIR=\"$HOMEX/v\"\n\
                    XDG_TEMPLATES_DIR=\"relative\"\nnot a line\nXDG_PUBLICSHARE_DIR=\"$HOME\"\nXDG_X=\"/y\"\n";
        let got = user_dirs(text, Path::new("/home/ann"));
        let got: Vec<(&str, &str)> = got.iter().map(|(k, p)| (k.as_str(), p.to_str().unwrap())).collect();
        assert_eq!(got, vec![
            ("DESKTOP", "/home/ann/Desktop"),
            ("DOWNLOAD", "/home/ann/Загрузки"),
            ("DOCUMENTS", "/data/docs"),
            ("PICTURES", "/home/ann/My Pictures"),
        ]);
    }

    #[test]
    fn the_kind_of_a_volume() {
        use crate::browse::RootKind;
        assert_eq!(volume_kind("apfs"), RootKind::Disk);
        assert_eq!(volume_kind("hfs"), RootKind::Disk);
        assert_eq!(volume_kind("exfat"), RootKind::Removable);
        assert_eq!(volume_kind("MSDOS"), RootKind::Removable);
        assert_eq!(volume_kind("smbfs"), RootKind::Network);
        assert_eq!(volume_kind("cd9660"), RootKind::Optical);
        assert_eq!(volume_kind(""), RootKind::Disk);
    }

    #[test]
    fn the_room_of_a_folder() {
        let got = spaces(&[PathBuf::from("/"), PathBuf::from("/no/such/folder/at/all")], Duration::from_secs(5));
        match &got[0] {
            Space::Known { total, free, .. } => assert!(*total > 0 && free <= total),
            other => panic!("the root: {other:?}"),
        }
        assert_eq!(got[1], Space::Gone);
    }
}
