// The roots of the file panel on macOS: the home folder of the user with its Desktop, Downloads and Documents, the startup volume
// `/`, and each volume of /Volumes ( sticks, discs, disks of the network ). The host is the user itself, as on Linux.
// macOS asks its user once, as the folder is first read, whether this program may read Desktop, Documents, Downloads and the
// removable and network volumes: the panel shows what the answer allows.

use std::path::{Path, PathBuf};
use std::time::Duration;

pub use crate::browse::{Root, RootKind};
use super::space::{self, Space};

/// The roots, as the wire has their paths.
pub fn roots() -> Vec<Root> {
    let places = dirs::home_dir().map(|h| places(&h)).unwrap_or_default();
    let (boot, volumes) = volumes(std::fs::read_dir("/Volumes").map(|d| d.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.path())).collect()).unwrap_or_default());
    let mut paths: Vec<PathBuf> = places.iter().map(|(_, p)| p.clone()).collect();
    paths.push(PathBuf::from("/"));
    paths.extend(volumes.iter().map(|(_, p)| p.clone()));
    let asked = space::spaces(&paths, Duration::from_millis(1500));
    let (for_places, rest) = asked.split_at(places.len());
    let mut out = Vec::new();
    for ((label, path), answer) in places.into_iter().zip(for_places) {
        if *answer != Space::Gone {
            if let Some(path) = space::wire(&path) {
                out.push(Root { path, label, kind: RootKind::Home, free: 0, total: 0 });
            }
        }
    }
    let (startup, for_volumes) = rest.split_first().expect("the room of /");
    let (free, total) = match startup {
        Space::Known { free, total, .. } => (*free, *total),
        _ => (0, 0),
    };
    out.push(Root { path: "/".into(), label: boot, kind: RootKind::Disk, free, total });
    for ((name, path), answer) in volumes.into_iter().zip(for_volumes) {
        let (kind, free, total) = match answer {
            Space::Gone => continue,
            Space::Slow => (RootKind::Network, 0, 0), // a volume that sleeps is mostly one of the network
            Space::Known { free, total, fs } => (space::volume_kind(fs), *free, *total),
        };
        if let Some(path) = space::wire(&path) {
            out.push(Root { path, label: name, kind, free, total });
        }
    }
    out
}

/// The home folder of the user and the three shortcuts of the Finder in it.
fn places(home: &Path) -> Vec<(String, PathBuf)> {
    let mut out = vec![("Home".to_string(), home.to_path_buf())];
    for name in ["Desktop", "Downloads", "Documents"] {
        out.push((name.to_string(), home.join(name)));
    }
    out
}

/// What /Volumes holds, from its entries ( name, path ): the name of the startup volume - the entry that is a link to `/`, the Finder's
/// "Macintosh HD" - and the other volumes. A link is left out; one that is not to `/` is a link made by hand.
fn volumes(entries: Vec<(String, PathBuf)>) -> (String, Vec<(String, PathBuf)>) {
    let mut boot = None;
    let mut out = Vec::new();
    for (name, path) in entries {
        let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
        if meta.file_type().is_symlink() {
            if boot.is_none() && std::fs::canonicalize(&path).is_ok_and(|p| p == Path::new("/")) {
                boot = Some(name);
            }
        } else if meta.is_dir() {
            out.push((name, path));
        }
    }
    out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    (boot.unwrap_or_else(|| "Macintosh HD".to_string()), out)
}

/// Move the file or folder `path` ( the link itself, not what it points to ) into `~/.Trash` of the user, as the Finder does: a free
/// name in it - `name`, `name 2.ext`, ... - and the file is only renamed there, so it must be on the same volume as `~/.Trash`. A file
/// on another volume is an error here ( the Finder uses `.Trashes` of that volume ): nothing is copied and nothing is deleted.
pub fn trash(path: &Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};
    if !path.is_absolute() || path.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) {
        return Err(Error::new(ErrorKind::InvalidInput, "the path of what goes to the trash is not a clean absolute path"));
    }
    let name = path.file_name().ok_or_else(|| Error::new(ErrorKind::InvalidInput, "the root has no trash"))?;
    let meta = std::fs::symlink_metadata(path)?;
    let bin = dirs::home_dir().ok_or_else(|| Error::new(ErrorKind::NotFound, "no home folder of the user"))?.join(".Trash");
    if path.starts_with(&bin) {
        return Err(Error::new(ErrorKind::InvalidInput, "that is the trash itself"));
    }
    if std::fs::symlink_metadata(&bin).is_err() {
        // as the Finder makes it: the user's alone; a trash made at the same moment by another is as good
        match std::fs::DirBuilder::new().mode(0o700).create(&bin) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e),
            _ => {}
        }
    }
    if std::fs::metadata(&bin)?.dev() != meta.dev() {
        return Err(Error::new(ErrorKind::Unsupported, "the file is on another volume than the trash of the user"));
    }
    let name = super::trash_names::short_name(&name.to_string_lossy(), 200);
    let c_from = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| Error::new(ErrorKind::InvalidInput, "a zero byte in the path"))?;
    for n in 1..=10_000u32 {
        let target = bin.join(super::trash_names::numbered(&name, n));
        if std::fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        let c_to = std::ffi::CString::new(target.as_os_str().as_bytes()).map_err(|_| Error::new(ErrorKind::InvalidInput, "a zero byte in the path"))?;
        // SAFETY: both are C strings that live through the call; RENAME_EXCL makes the system refuse a name that has come into being meanwhile
        let r = unsafe { libc::renamex_np(c_from.as_ptr(), c_to.as_ptr(), libc::RENAME_EXCL) };
        if r == 0 {
            return Ok(());
        }
        let e = Error::last_os_error();
        if e.kind() != ErrorKind::AlreadyExists {
            return Err(e);
        }
    }
    Err(Error::new(ErrorKind::AlreadyExists, "no free name in the trash"))
}
