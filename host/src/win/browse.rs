// The roots of the file panel on Windows: the shortcuts of the user at the console - Desktop, Downloads, Documents, Pictures - and the
// disks of the machine with their labels and free room. All is asked as the user of the console: the worker of the service, run by the
// system, sees the disks and the known folders of that user, not its own.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::NO_ERROR;
use windows::Win32::NetworkManagement::WNet::WNetGetConnectionW;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
use windows::Win32::System::Diagnostics::Debug::{SetThreadErrorMode, SEM_FAILCRITICALERRORS};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures};

pub use crate::browse::{Root, RootKind};

/// How long the disks are waited for: a disk of the network that does not answer is listed without its label and room.
const WAIT: Duration = Duration::from_secs(3);

/// The letters ( bit 0 is A ) whose label and room are being asked of the system: a disk of the network that does not answer keeps its
/// thread for a long time, and the next listing does not start another for it.
static ASKING: AtomicU32 = AtomicU32::new(0);

/// The shortcuts, then the disks.
pub fn roots() -> Vec<Root> {
    let mut roots = shortcuts();
    roots.extend(drives());
    roots
}

/// `path` as the wire has it: `/` between the parts, a root with `/` at its end. None - a path the wire does not take ( a share by
/// its name, a part too long ).
pub fn wire(path: &Path) -> Option<String> {
    let mut text = path.to_str()?.strip_prefix(r"\\?\").unwrap_or(path.to_str()?).replace('\\', "/");
    if text.len() == 2 && text.ends_with(':') {
        text.push('/');
    }
    while text.len() > 3 && text.ends_with('/') {
        text.pop();
    }
    let wire = text;
    crate::browse::parse(&wire, crate::browse::Style::Windows).is_ok().then_some(wire)
}

/// Desktop, Downloads, Documents, Pictures of the user at the console that are there: the ones the system keeps elsewhere, on a share,
/// are left out.
fn shortcuts() -> Vec<Root> {
    let mut roots = Vec::new();
    for (id, label) in [(&FOLDERID_Desktop, "Desktop"), (&FOLDERID_Downloads, "Downloads"), (&FOLDERID_Documents, "Documents"), (&FOLDERID_Pictures, "Pictures")] {
        let Some(path) = super::files::known(id) else { continue };
        let Some(wire) = wire(&path) else { continue };
        if wire.chars().count() <= 255 {
            roots.push(Root { path: wire, label: label.to_string(), kind: RootKind::Home, free: 0, total: 0 });
        }
    }
    roots
}

/// The disks: a fixed one, a removable one, a drive of the network, an optical one. The label and the room of each are asked on a
/// thread of its own - one that waits for a network does not hold the rest.
fn drives() -> Vec<Root> {
    // SAFETY: a call of the system with no arguments.
    let mask = unsafe { GetLogicalDrives() };
    let (tx, rx) = mpsc::channel();
    let mut roots: Vec<Root> = Vec::new();
    for i in 0..26u8 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i) as char;
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
        // SAFETY: `root` ends with the zero.
        let kind = match unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) } {
            2 => RootKind::Removable,
            3 | 6 => RootKind::Disk, // fixed, or a RAM disk
            4 => RootKind::Network,
            5 => RootKind::Optical,
            _ => continue, // no root there, or unknown
        };
        roots.push(Root { path: format!("{letter}:/"), label: String::new(), kind, free: 0, total: 0 });
        if ASKING.fetch_or(1 << i, Ordering::AcqRel) & (1 << i) != 0 {
            continue; // still asked since a listing before: listed without its label and room
        }
        let tx = tx.clone();
        let spawned = std::thread::Builder::new().name("disk info".into()).spawn(move || {
            let answer = info(letter, kind);
            ASKING.fetch_and(!(1 << i), Ordering::AcqRel);
            let _ = tx.send((letter, answer));
        });
        if spawned.is_err() {
            ASKING.fetch_and(!(1 << i), Ordering::AcqRel);
            tsay!("📂", Bad, BrowseNoThreadLabel, letter);
        }
    }
    drop(tx);
    let until = Instant::now() + WAIT;
    while let Ok((letter, (label, free, total))) = rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
        if let Some(root) = roots.iter_mut().find(|r| r.path.starts_with(letter)) {
            (root.label, root.free, root.total) = (label, free, total);
        }
    }
    roots
}

/// The label of the disk `letter`, the room free to the user, the room in all - as the user of the console; zeros and no label where the
/// disk does not tell ( no disk in the drive, a network that does not answer ). A drive of the network with no label of its own is
/// labelled with the share it is.
fn info(letter: char, kind: RootKind) -> (String, u64, u64) {
    let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
    let asked = crate::os::files::as_user(|| {
        // SAFETY: calls of the system on buffers that stay while they run; `root` ends with the zero. The error mode of this thread
        // only: an empty drive answers at once, no box of the system asks the user of the console to put a disk in.
        unsafe {
            let _ = SetThreadErrorMode(SEM_FAILCRITICALERRORS, None);
            let mut name = [0u16; 261];
            let labelled = GetVolumeInformationW(PCWSTR(root.as_ptr()), Some(&mut name), None, None, None, None).is_ok();
            let mut label = if labelled { String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(name.len())]) } else { String::new() };
            let (mut free, mut total) = (0u64, 0u64);
            if GetDiskFreeSpaceExW(PCWSTR(root.as_ptr()), Some(&mut free), Some(&mut total), None).is_err() {
                (free, total) = (0, 0);
            }
            if kind == RootKind::Network && label.is_empty() {
                let local: Vec<u16> = format!("{letter}:").encode_utf16().chain([0]).collect();
                let mut share = [0u16; 512];
                let mut len = share.len() as u32;
                if WNetGetConnectionW(PCWSTR(local.as_ptr()), Some(PWSTR(share.as_mut_ptr())), &mut len) == NO_ERROR {
                    label = String::from_utf16_lossy(&share[..share.iter().position(|c| *c == 0).unwrap_or(share.len())]);
                }
            }
            Ok((label, free, total))
        }
    });
    asked.unwrap_or_default()
}

// ── the trash, and a move that writes over nothing ──

use std::io::{Error, ErrorKind};

use windows::Win32::Storage::FileSystem::{GetVolumeNameForVolumeMountPointW, MoveFileExW, MOVE_FILE_FLAGS};
use windows::Win32::System::Registry::{RegCloseKey, RegOpenCurrentUser, RegOpenKeyExW, RegQueryValueExW, HKEY, KEY_READ};
use windows::Win32::UI::Shell::{FOLDERID_Profile, SHFileOperationW, FOF_ALLOWUNDO, FOF_NO_UI, FO_DELETE, SHFILEOPSTRUCTW};

/// The folder of the user at the console - `C:/Users/anna` - as the wire has it.
pub fn profile() -> Option<String> { wire(&super::files::known(&FOLDERID_Profile)?) }

/// `path` with `\\?\` before it: the system takes a path past 260 characters so. A path that has it, or none of a disk, is as it is.
fn verbatim(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let text = path.as_os_str().to_string_lossy();
    let full = if text.starts_with(r"\\") { text.to_string() } else { format!(r"\\?\{text}") };
    std::ffi::OsStr::new(&full).encode_wide().chain([0]).collect()
}

/// Move `from` to `to` and write over nothing: `AlreadyExists` when `to` is there - the system tells it, no look before it. A move to
/// another disk is not done by the system here: `Err` with the code 17, and the caller copies.
pub fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    let (from, to) = (verbatim(from), verbatim(to));
    // SAFETY: both end with the zero and live through the call; no flag - no replace, no copy across disks.
    unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), MOVE_FILE_FLAGS(0)) }.map_err(|e| {
        let code = e.code().0 as u32 & 0xFFFF;
        // 80: the file exists, 183: the name is taken
        if code == 80 || code == 183 { Error::from(ErrorKind::AlreadyExists) } else { Error::from_raw_os_error(code as i32) }
    })
}

/// How the recycle bin of a volume is set for the user: its largest size in bytes when it is set, and whether the bin is turned off.
fn bin_setting(volume_guid: &str) -> (Option<u64>, bool) {
    let mut max = None;
    let mut off = false;
    // SAFETY: calls of the system on buffers that live through them; the keys are closed.
    unsafe {
        let mut user = HKEY::default();
        if RegOpenCurrentUser(KEY_READ.0, &mut user).is_err() {
            return (None, false);
        }
        let path: Vec<u16> = format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{volume_guid}").encode_utf16().chain([0]).collect();
        let mut key = HKEY::default();
        if RegOpenKeyExW(user, PCWSTR(path.as_ptr()), Some(0), KEY_READ, &mut key).is_ok() {
            let dword = |name: &str| -> Option<u32> {
                let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
                let mut value = [0u8; 4];
                let mut len = 4u32;
                RegQueryValueExW(key, PCWSTR(name.as_ptr()), None, None, Some(value.as_mut_ptr()), Some(&mut len)).is_ok().then(|| u32::from_le_bytes(value))
            };
            max = dword("MaxCapacity").map(|mb| mb as u64 * 1024 * 1024);
            off = dword("NukeOnDelete") == Some(1);
            let _ = RegCloseKey(key);
        }
        let _ = RegCloseKey(user);
    }
    (max, off)
}

/// The bytes of a tree, nothing followed; None - more than `limit`, or more than a million entries, or it cannot be read.
fn tree_bytes(path: &Path, limit: u64) -> Option<u64> {
    let mut todo = vec![path.to_path_buf()];
    let (mut bytes, mut entries) = (0u64, 0u32);
    while let Some(p) = todo.pop() {
        entries += 1;
        let meta = std::fs::symlink_metadata(&p).ok()?;
        if entries > 1_000_000 || crate::files::is_link(&meta) {
            return None;
        }
        if meta.is_dir() {
            for e in std::fs::read_dir(&p).ok()? {
                todo.push(e.ok()?.path());
            }
        } else {
            bytes = bytes.saturating_add(meta.len());
            if bytes > limit {
                return None;
            }
        }
    }
    Some(bytes)
}

/// Why `path` would not go to the recycle bin, but be destroyed: the shell, asked to delete with no questions, destroys what the bin does
/// not take - a disk that is not fixed has none, the bin may be turned off, an item larger than the bin is no item of it, a path past
/// `MAX_PATH` the shell cannot handle. All that is looked at BEFORE; None - the bin takes it.
fn not_for_the_bin(path: &Path) -> Option<String> {
    let text = path.to_string_lossy();
    if text.chars().count() >= 259 {
        return Some("the path is too long for the trash".into());
    }
    let Some(drive) = text.get(..2).filter(|d| d.as_bytes()[1] == b':') else { return Some("no disk letter".into()) };
    let root: Vec<u16> = format!("{drive}\\").encode_utf16().chain([0]).collect();
    // SAFETY: `root` ends with the zero; the buffers live through the calls.
    let (kind, total, guid) = unsafe {
        let kind = windows::Win32::Storage::FileSystem::GetDriveTypeW(PCWSTR(root.as_ptr()));
        let (mut free, mut total) = (0u64, 0u64);
        let _ = windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(PCWSTR(root.as_ptr()), Some(&mut free), Some(&mut total), None);
        let mut name = [0u16; 64];
        let got = GetVolumeNameForVolumeMountPointW(PCWSTR(root.as_ptr()), &mut name).is_ok();
        let text = String::from_utf16_lossy(&name[..name.iter().position(|c| *c == 0).unwrap_or(name.len())]);
        (kind, total, got.then(|| text.trim_start_matches(r"\\?\Volume").trim_end_matches('\\').to_string()))
    };
    if kind != 3 {
        return Some("the disk is not a fixed one: it has no trash".into());
    }
    let (max, off) = guid.as_deref().map(bin_setting).unwrap_or((None, false));
    if off {
        return Some("the trash of this disk is turned off".into());
    }
    // the size the bin holds at most: as the user set it, else the tenth of the disk, which is the default of Windows
    let capacity = max.unwrap_or(total / 10);
    if capacity == 0 {
        return Some("the size of the trash of this disk is not known".into());
    }
    // with a margin: the shell compares sizes by its own count
    let limit = capacity / 10 * 9;
    if tree_bytes(path, limit).is_none() {
        return Some(format!("the item is larger than the trash of this disk can take ( {} bytes ) or cannot be measured", capacity));
    }
    None
}

/// The record `$I...` of the recycle bin: the path the item had, and when it was deleted ( FILETIME ). Both forms: Vista to 8 ( version 1:
/// the path in 520 bytes ) and 10 ( version 2: its length, then the path ).
pub fn bin_record(bytes: &[u8]) -> Option<(String, u64)> {
    let word = |at: usize| bytes.get(at..at + 8).map(|b| u64::from_le_bytes(b.try_into().unwrap()));
    let units = |from: usize, to: usize| -> Option<String> {
        let raw = bytes.get(from..to)?;
        let wide: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0).collect();
        Some(String::from_utf16_lossy(&wide))
    };
    match word(0)? {
        1 => Some((units(24, 24 + 520)?, word(16)?)),
        2 => {
            let chars = u32::from_le_bytes(bytes.get(24..28)?.try_into().ok()?) as usize;
            Some((units(28, 28 + chars.min(32_768) * 2)?, word(16)?))
        }
        _ => None,
    }
}

/// `$I` records of the recycle bin of `drive` ( `C:` ) that name `original` and were made at `since` ( FILETIME ) or later - the folders
/// of the other users of the disk cannot be read, and are not looked at.
fn in_the_bin(drive: &str, original: &str, since: u64) -> bool {
    let Ok(folders) = std::fs::read_dir(format!("{drive}\\$Recycle.Bin")) else { return false };
    for folder in folders.flatten() {
        let Ok(records) = std::fs::read_dir(folder.path()) else { continue };
        for record in records.flatten() {
            if !record.file_name().to_string_lossy().starts_with("$I") {
                continue;
            }
            let Ok(bytes) = std::fs::read(record.path()) else { continue };
            if let Some((was, at)) = bin_record(&bytes) {
                if at >= since && was.eq_ignore_ascii_case(original) {
                    return true;
                }
            }
        }
    }
    false
}

/// The time now as a FILETIME.
fn filetime_now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64 / 100 + 116_444_736_000_000_000).unwrap_or(0) }

/// The item to the recycle bin of the user - the caller acts as that user. Never a permanent delete:
///  1. BEFORE, `not_for_the_bin` refuses what the shell would destroy instead of recycling ( no bin on that disk, an item larger than the
///     bin, a path past 260 characters ): `Err` of the kind `Unsupported`, nothing is touched;
///  2. the shell deletes it with `FOF_ALLOWUNDO` and no questions, and says how it went;
///  3. AFTER, the item must be gone from its place, and a record `$I` in the bin of the disk must name its path, made not before the call
///     began. Else `Err` of the kind `Other`: if the item is gone but no record was found, the text of the error says so.
pub fn trash(path: &Path) -> std::io::Result<()> {
    let text = path.to_string_lossy().replace('/', "\\");
    if let Some(why) = not_for_the_bin(Path::new(&text)) {
        return Err(Error::new(ErrorKind::Unsupported, why));
    }
    if std::fs::symlink_metadata(&text).is_err() {
        return Err(Error::from(ErrorKind::NotFound));
    }
    // SAFETY: COM on this thread for the shell; `from` ends with two zeros and lives through the call.
    let result = unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        let from: Vec<u16> = text.encode_utf16().chain([0, 0]).collect();
        let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NO_UI).0 as u16, ..Default::default() };
        let began = filetime_now().saturating_sub(60 * 10_000_000);
        let code = SHFileOperationW(&mut op);
        (code, op.fAnyOperationsAborted.as_bool(), began)
    };
    let (code, aborted, began) = result;
    if code != 0 || aborted {
        return Err(Error::new(ErrorKind::Other, format!("the shell did not move it to the trash ( code {code:#x}{} )", if aborted { ", aborted" } else { "" })));
    }
    let gone = std::fs::symlink_metadata(&text).is_err();
    let drive = &text[..2];
    if !gone {
        return Err(Error::new(ErrorKind::Other, "the item is still where it was"));
    }
    if !in_the_bin(drive, &text, began) {
        return Err(Error::new(ErrorKind::Other, "the item is gone, and no record of the trash names it: look in the trash and in its folder"));
    }
    Ok(())
}

#[cfg(test)]
mod trash_tests {
    use super::*;

    /// A record of version 2, as Windows 10 writes it, and one of version 1.
    #[test]
    fn a_record_of_the_bin_is_read() {
        let path = r"C:\Users\anna\Documents\a ж.txt";
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let mut v2 = Vec::new();
        v2.extend(2u64.to_le_bytes());
        v2.extend(12u64.to_le_bytes());
        v2.extend(133_000_000_000_000_000u64.to_le_bytes());
        v2.extend((wide.len() as u32).to_le_bytes());
        v2.extend(wide.iter().flat_map(|u| u.to_le_bytes()));
        assert_eq!(bin_record(&v2), Some((path.to_string(), 133_000_000_000_000_000)));
        let mut v1 = Vec::new();
        v1.extend(1u64.to_le_bytes());
        v1.extend(12u64.to_le_bytes());
        v1.extend(133_000_000_000_000_001u64.to_le_bytes());
        let mut block: Vec<u8> = wide.iter().flat_map(|u| u.to_le_bytes()).collect();
        block.resize(520, 0);
        v1.extend(block);
        assert_eq!(bin_record(&v1), Some((path.to_string(), 133_000_000_000_000_001)));
        // not a record
        assert_eq!(bin_record(&[]), None);
        assert_eq!(bin_record(&[3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), None);
        assert_eq!(bin_record(&2u64.to_le_bytes()), None);
    }

    /// What the bin does not take is refused BEFORE anything is touched: no real item is made or deleted here.
    #[test]
    fn what_the_bin_does_not_take_is_refused_first() {
        // a path past 259 characters
        let long = format!(r"C:\{}", "a".repeat(300));
        assert!(not_for_the_bin(Path::new(&long)).unwrap().contains("too long"));
        // no disk letter
        assert!(not_for_the_bin(Path::new(r"\\server\share\x")).is_some());
        // trash() of such a path is an error of the kind Unsupported and touches nothing
        assert_eq!(trash(Path::new(&long)).unwrap_err().kind(), ErrorKind::Unsupported);
        // a record is matched by its path without regard to case
        assert!(!in_the_bin("Z:", r"Z:\none", 0));
    }

    /// The real trash: ONE small file of its own goes to the recycle bin of the user who runs the test - run by hand: `cargo test real_trash
    /// -- --ignored`. The file stays in the bin: restore it or empty the bin.
    #[test]
    #[ignore = "puts one test file into the real recycle bin"]
    fn real_trash_of_one_file() {
        let base = std::env::var_os("BROWSE_TEST_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let file = base.join(format!("adhoc-trash-test-{}.txt", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(&file, "a file made by the test of the trash of AdHoc RemoteDesk").unwrap();
        let moved = trash(&file);
        println!("{moved:?}");
        assert!(moved.is_ok(), "{moved:?}");
        assert!(!file.exists(), "the file is still there");
        // and a path that is not there: NotFound, nothing done
        assert_eq!(trash(&base.join("no-such-file-for-the-trash-test")).unwrap_err().kind(), ErrorKind::NotFound);
    }
}
