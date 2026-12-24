// The trash of Linux, as the freedesktop.org specification says it ( Trash specification 1.0 ), so that the file managers of the
// desktop show what the page deleted and put it back:
//   - the home trash is `$XDG_DATA_HOME/Trash` ( by default `~/.local/share/Trash` ) with `files/` and `info/`; it takes what is on
//     the disk it is on;
//   - what is on another disk goes to the trash of that disk, in its top folder: `$topdir/.Trash/$uid` when `$topdir/.Trash` is
//     there and is safe ( a folder, not a link, with the sticky bit ), else `$topdir/.Trash-$uid`. Nothing is copied from one disk to
//     another: a file is only moved by `rename`, so that a trash of the same disk is the only way;
//   - for each file there is `info/<name>.trashinfo` with the original path ( percent-encoded; relative to the top folder in a trash
//     of a disk ) and the date, and the file itself is `files/<name>`.
// When no such trash is possible - the disk is read only, the top folder is not ours - the answer is an error and nothing is deleted.

use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use super::trash_names::{numbered, short_name};

/// Bytes of a name in the trash before the number: with `.trashinfo` and a number it must stay under the 255 of a file name.
const NAME_MAX: usize = 200;

/// Move the file or folder `path` ( not what a link points to: the link itself ) to the trash of the user.
pub fn trash(path: &Path) -> io::Result<()> {
    let home = dirs::data_local_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no home folder of the user"))?;
    // SAFETY: getuid has no arguments and cannot fail
    let uid = unsafe { libc::getuid() };
    trash_with(path, &home.join("Trash"), uid, &now())
}

/// `trash` with the home trash, the user and the date given.
pub fn trash_with(path: &Path, home_trash: &Path, uid: u32, date: &str) -> io::Result<()> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "the path of what goes to the trash is not a clean absolute path"));
    }
    let name = path.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the root has no trash"))?;
    let meta = fs::symlink_metadata(path)?;
    let dev = meta.dev();
    let parent = path.parent().unwrap_or(Path::new("/"));
    if fs::symlink_metadata(parent)?.dev() != dev {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "a mount point cannot go to the trash"));
    }
    let (trash, base) = if dev_of_trash(home_trash) == Some(dev) {
        (home_trash.to_path_buf(), None)
    } else {
        let top = top_folder(path, |p| fs::symlink_metadata(p).ok().map(|m| m.dev()));
        (disk_trash(&top, uid)?, Some(top))
    };
    if path.starts_with(&trash) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "that is the trash itself"));
    }
    let (files, info) = (trash.join("files"), trash.join("info"));
    for dir in [&files, &info] {
        fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    let shown = match &base {
        Some(top) => path.strip_prefix(top).unwrap_or(path),
        None => path,
    };
    let text = info_text(shown.as_os_str(), date);
    let name = short_name(&name.to_string_lossy(), NAME_MAX);
    for n in 1..=10_000u32 {
        let candidate = numbered(&name, n);
        let target = files.join(&candidate);
        if fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        // the file of information is made first and by `create_new`: whoever else is trashing the same name takes the next one
        let file = info.join(format!("{candidate}.trashinfo"));
        let mut f = match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&file) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let moved = f.write_all(text.as_bytes()).and_then(|_| f.flush()).and_then(|_| fs::rename(path, &target));
        if let Err(e) = moved {
            let _ = fs::remove_file(&file);
            return Err(e);
        }
        return Ok(());
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "no free name in the trash"))
}

/// The disk the trash is on: the disk of the folder, or when it is not made yet, of the nearest folder above that it will be made in.
fn dev_of_trash(trash: &Path) -> Option<u64> {
    trash.ancestors().find_map(|p| fs::metadata(p).ok().map(|m| m.dev()))
}

/// The top folder of the disk `path` is on: the highest folder above it that is of the same disk ( `dev` tells the disk of a path ).
pub fn top_folder(path: &Path, dev: impl Fn(&Path) -> Option<u64>) -> PathBuf {
    let Some(mine) = dev(path) else { return PathBuf::from("/") };
    let mut top = path.parent().unwrap_or(Path::new("/"));
    while let Some(up) = top.parent() {
        if dev(up) != Some(mine) {
            break;
        }
        top = up;
    }
    top.to_path_buf()
}

/// The trash of the disk with the top folder `top`: made if it is not there; one that is not ours or is a link is refused.
fn disk_trash(top: &Path, uid: u32) -> io::Result<PathBuf> {
    let shared = top.join(".Trash");
    let usable = fs::symlink_metadata(&shared).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink() && m.permissions().mode() & 0o1000 != 0);
    let dir = if usable { shared.join(uid.to_string()) } else { top.join(format!(".Trash-{uid}")) };
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let meta = fs::symlink_metadata(&dir)?;
    if !meta.is_dir() || meta.file_type().is_symlink() || meta.uid() != uid {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, format!("{} is not a folder of this user", dir.display())));
    }
    Ok(dir)
}

/// The text of a `.trashinfo`: the path as the specification has it ( bytes of the path, percent-encoded but for the unreserved
/// characters and `/` ) and the date `YYYY-MM-DDThh:mm:ss` of the local clock.
pub fn info_text(path: &OsStr, date: &str) -> String {
    format!("[Trash Info]\nPath={}\nDeletionDate={}\n", encode(path.as_bytes()), date)
}

/// Percent-encoding of the bytes of a path: letters, digits, `-` `_` `.` `~` and `/` stay, every other byte is `%XX`. A new line in a
/// name cannot break the file of information that way.
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The date as the file of information has it.
pub fn date_text(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
}

/// Now, by the local clock.
fn now() -> String {
    // SAFETY: `time` takes a null pointer; `localtime_r` fills the structure that is ours
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return date_text(1970, 1, 1, 0, 0, 0);
        }
        date_text(tm.tm_year + 1900, (tm.tm_mon + 1) as u32, tm.tm_mday as u32, tm.tm_hour as u32, tm.tm_min as u32, tm.tm_sec as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A folder of its own in the temporary folder, made empty, and removed at the end.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Scratch {
            let p = std::env::temp_dir().join(format!("rd-trash-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Scratch(p)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn uid() -> u32 { unsafe { libc::getuid() } }

    #[test]
    fn the_path_is_encoded() {
        assert_eq!(encode(b"/home/ann/a b.txt"), "/home/ann/a%20b.txt");
        assert_eq!(encode("/home/ann/Отчёт #1 100%.txt".as_bytes()), "/home/ann/%D0%9E%D1%82%D1%87%D1%91%D1%82%20%231%20100%25.txt");
        // a new line, an escape, a byte that is no text: nothing of them stays as it is
        assert_eq!(encode(b"/x/a\nb\x1b[0m\xff"), "/x/a%0Ab%1B%5B0m%FF");
        assert_eq!(encode(b"A-z_0.9~/"), "A-z_0.9~/");
    }

    #[test]
    fn the_file_of_information() {
        let d = date_text(2026, 12, 4, 9, 5, 7);
        assert_eq!(d, "2026-12-04T09:05:07");
        assert_eq!(info_text(OsStr::new("/home/ann/a b"), &d), "[Trash Info]\nPath=/home/ann/a%20b\nDeletionDate=2026-12-04T09:05:07\n");
        // a hostile name makes no second line
        let t = info_text(OsStr::from_bytes(b"/x/a\nDeletionDate=1999-01-01T00:00:00"), &d);
        assert_eq!(t.lines().count(), 3);
        assert!(t.lines().nth(1).unwrap().starts_with("Path=/x/a%0ADeletionDate%3D1999"));
    }

    #[test]
    fn the_top_folder_of_a_disk() {
        // / is disk 1, /mnt/usb is disk 2 ( the mount point itself is of disk 2 ), /home is disk 1
        let dev = |p: &Path| -> Option<u64> {
            if p.starts_with("/mnt/usb") { Some(2) } else if p.starts_with("/mnt") || p == Path::new("/") || p.starts_with("/home") { Some(1) } else { None }
        };
        assert_eq!(top_folder(Path::new("/mnt/usb/a/b/c.txt"), dev), PathBuf::from("/mnt/usb"));
        assert_eq!(top_folder(Path::new("/mnt/usb/c.txt"), dev), PathBuf::from("/mnt/usb"));
        assert_eq!(top_folder(Path::new("/home/ann/c.txt"), dev), PathBuf::from("/"));
        assert_eq!(top_folder(Path::new("/c.txt"), dev), PathBuf::from("/"));
        // nothing known: the root
        assert_eq!(top_folder(Path::new("/zz/c.txt"), dev), PathBuf::from("/"));
    }

    #[test]
    fn a_file_goes_to_the_home_trash() {
        let s = Scratch::new("home");
        let trash = s.0.join("share/Trash");
        let f = s.0.join("docs/Отчёт #1.txt");
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, b"hello").unwrap();
        trash_with(&f, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        assert!(!f.exists());
        assert_eq!(fs::read(trash.join("files/Отчёт #1.txt")).unwrap(), b"hello");
        let info = fs::read_to_string(trash.join("info/Отчёт #1.txt.trashinfo")).unwrap();
        let want = format!("[Trash Info]\nPath={}\nDeletionDate=2026-01-02T03:04:05\n", encode(f.as_os_str().as_bytes()));
        assert_eq!(info, want);
        assert_eq!(fs::metadata(trash.join("files")).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(fs::metadata(trash.join("info")).unwrap().permissions().mode() & 0o777, 0o700);
    }

    #[test]
    fn names_that_are_taken_get_a_number() {
        let s = Scratch::new("names");
        let trash = s.0.join("Trash");
        for round in 1..=3 {
            let f = s.0.join("a.txt");
            fs::write(&f, format!("v{round}")).unwrap();
            trash_with(&f, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        }
        assert_eq!(fs::read(trash.join("files/a.txt")).unwrap(), b"v1");
        assert_eq!(fs::read(trash.join("files/a 2.txt")).unwrap(), b"v2");
        assert_eq!(fs::read(trash.join("files/a 3.txt")).unwrap(), b"v3");
        for n in ["a.txt", "a 2.txt", "a 3.txt"] {
            assert!(trash.join(format!("info/{n}.trashinfo")).is_file(), "{n}");
        }
        // a file in files/ with no information is not overwritten either
        fs::write(trash.join("files/b.txt"), b"old").unwrap();
        let f = s.0.join("b.txt");
        fs::write(&f, b"new").unwrap();
        trash_with(&f, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        assert_eq!(fs::read(trash.join("files/b.txt")).unwrap(), b"old");
        assert_eq!(fs::read(trash.join("files/b 2.txt")).unwrap(), b"new");
    }

    #[test]
    fn a_folder_and_a_link() {
        let s = Scratch::new("kinds");
        let trash = s.0.join("Trash");
        let outside = s.0.join("keep.txt");
        fs::write(&outside, b"keep").unwrap();
        let dir = s.0.join("d");
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub/x"), b"x").unwrap();
        let link = s.0.join("l");
        symlink(&outside, &link).unwrap();
        trash_with(&dir, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        trash_with(&link, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        assert_eq!(fs::read(trash.join("files/d/sub/x")).unwrap(), b"x");
        // the link went, what it pointed at stays
        assert!(fs::symlink_metadata(trash.join("files/l")).unwrap().file_type().is_symlink());
        assert!(!link.exists() && fs::symlink_metadata(&link).is_err());
        assert_eq!(fs::read(&outside).unwrap(), b"keep");
    }

    #[test]
    fn what_is_refused() {
        let s = Scratch::new("refused");
        let trash = s.0.join("Trash");
        let f = s.0.join("a.txt");
        fs::write(&f, b"a").unwrap();
        assert!(trash_with(Path::new("a.txt"), &trash, uid(), "d").is_err(), "relative");
        assert!(trash_with(&s.0.join("x/../a.txt"), &trash, uid(), "d").is_err(), "with ..");
        assert!(trash_with(Path::new("/"), &trash, uid(), "d").is_err(), "root");
        assert!(trash_with(&s.0.join("nothing"), &trash, uid(), "d").is_err(), "not there");
        assert!(f.exists());
        // the trash cannot go into itself
        trash_with(&f, &trash, uid(), "d").unwrap();
        assert!(trash_with(&trash.join("files"), &trash, uid(), "d").is_err(), "the trash itself");
        assert!(trash_with(&trash.join("files/a.txt"), &trash, uid(), "d").is_err(), "inside the trash");
        assert!(trash.join("files/a.txt").exists());
    }

    #[test]
    fn a_very_long_name_fits_with_its_information() {
        let s = Scratch::new("long");
        let trash = s.0.join("Trash");
        let name = format!("{}.txt", "n".repeat(250));
        let f = s.0.join(&name);
        fs::write(&f, b"x").unwrap();
        trash_with(&f, &trash, uid(), "2026-01-02T03:04:05").unwrap();
        let kept: Vec<_> = fs::read_dir(trash.join("files")).unwrap().flatten().collect();
        assert_eq!(kept.len(), 1);
        let kept = kept[0].file_name().to_string_lossy().into_owned();
        assert!(kept.ends_with(".txt") && kept.len() <= NAME_MAX);
        assert!(trash.join(format!("info/{kept}.trashinfo")).is_file());
        // the information has the whole original path
        let info = fs::read_to_string(trash.join(format!("info/{kept}.trashinfo"))).unwrap();
        assert!(info.contains(&name));
    }

    /// A disk other than the one of the home trash: the file goes to `.Trash-$uid` in the top folder of its own disk, with a path
    /// relative to it. Run only where a second disk is at hand ( /dev/shm is of memory on Linux ).
    #[test]
    fn a_file_of_another_disk_goes_to_the_trash_of_that_disk() {
        let shm = Path::new("/dev/shm");
        let s = Scratch::new("other");
        let (a, b) = (fs::metadata(&s.0).map(|m| m.dev()), fs::metadata(shm).map(|m| m.dev()));
        if a.is_err() || b.is_err() || a.unwrap() == b.unwrap() {
            eprintln!("no second disk here: test skipped");
            return;
        }
        let top = shm.join(format!("rd-trash-top-{}", std::process::id()));
        // a folder of /dev/shm is of the same disk as /dev/shm: its top folder is /dev/shm itself
        fs::create_dir_all(top.join("sub")).unwrap();
        let f = top.join("sub/ф 1.txt");
        fs::write(&f, b"on the other disk").unwrap();
        let home_trash = s.0.join("Trash");
        let r = trash_with(&f, &home_trash, uid(), "2026-01-02T03:04:05");
        let disk = shm.join(format!(".Trash-{}", uid()));
        let kept = fs::read(disk.join("files/ф 1.txt"));
        let info = fs::read_to_string(disk.join("info/ф 1.txt.trashinfo"));
        let _ = fs::remove_dir_all(&top);
        let _ = fs::remove_dir_all(&disk);
        r.unwrap();
        assert_eq!(kept.unwrap(), b"on the other disk");
        let rel = format!("{}/sub/%D1%84%201.txt", top.file_name().unwrap().to_string_lossy());
        assert_eq!(info.unwrap(), format!("[Trash Info]\nPath={rel}\nDeletionDate=2026-01-02T03:04:05\n"));
        assert!(!home_trash.join("files").exists(), "nothing went to the home trash");
    }

    /// The real thing, with the home folder and the clock of this user: run by hand ( `--ignored` ) with `HOME` set to a folder made for it.
    #[test]
    #[ignore]
    fn the_real_trash_of_this_user() {
        let home = dirs::home_dir().unwrap();
        let name = format!("rd-real-{}.txt", std::process::id());
        let f = home.join(&name);
        fs::write(&f, b"real").unwrap();
        trash(&f).unwrap();
        assert!(!f.exists());
        let t = dirs::data_local_dir().unwrap().join("Trash");
        assert_eq!(fs::read(t.join("files").join(&name)).unwrap(), b"real");
        let info = fs::read_to_string(t.join("info").join(format!("{name}.trashinfo"))).unwrap();
        eprintln!("INFO FILE:\n{info}");
        assert!(info.starts_with("[Trash Info]\nPath="));
        assert!(info.contains(&encode(f.as_os_str().as_bytes())));
        let date = info.lines().nth(2).unwrap().strip_prefix("DeletionDate=").unwrap();
        assert_eq!(date.len(), 19);
        assert_eq!(&date[10..11], "T");
    }
}
