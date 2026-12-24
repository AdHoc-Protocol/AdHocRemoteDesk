// The file panel of the page: the disks and folders of the machine. The page lists a folder ( `BrowseRequest` ), makes a folder
// ( `MakeFolder` ), asks for a file or a folder ( `FetchRequest` ), and chooses the folder the files it sends go to ( `DropInto` ).
//
// Only if the user of the machine says so - `--allow browse` -, files are let ( `--deny files` does not ), and for the viewer that
// controls the machine. The page is not trusted: every path is checked again here - absolute, `/` between the parts, no `.` or `..`,
// no empty part, at most 4096 characters and 64 parts, and on Windows a drive `C:/`, no name Windows takes for a device or for a stream.
// A link - a symlink, on Windows a junction or any other reparse point - is shown as a link and never entered: a path through one is
// refused - but for a link the system itself made at the root of the tree ( macOS: `/var`, `/tmp`, `/etc` lead to `/private/...` ), see
// `system_link`: a path below one is followed to the folder it leads to, and what is below that is looked at as before. All the file
// system is touched as the user of the console ( `os::files::as_user` ): the worker of the service, run by the system, has more rights
// than that user, and the page must not get them.
//
// A request is worked on a thread of its own, so the receiving of the connection does not wait for a disk: at most `IN_FLIGHT` of them
// for a viewer at once, the answer in `LIMIT` - else `BUSY`.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::console::Tone;
use crate::filelog::{self, Act, Who};
use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

/// What the system gives for the roots of the file panel: a disk, or a shortcut of the user. `path` is as the wire has it - `/` between
/// the parts, a root ends with `/` ( `C:/`, `/` ) - and what the page browses into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub path:  String,
    /// The label of the disk, the name of the shortcut ( Desktop ); empty - none.
    pub label: String,
    pub kind:  RootKind,
    /// Bytes free to the user, and in all; 0 - the system does not tell.
    pub free:  u64,
    pub total: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootKind {
    Disk,
    Removable,
    Network,
    Optical,
    /// A shortcut of the user: Desktop, Downloads, Documents, Pictures; a home folder.
    Home,
    Other,
}

/// The most characters of a path, the parts of it ( the drive of Windows not counted ), the characters of a name.
const MAX_CHARS: usize = 4096;
const MAX_PARTS: usize = 64;
const MAX_NAME: usize = 255;
/// The entries of one answer.
const PAGE: usize = 500;
/// The bytes of names in one answer: names of 255 characters, 500 of them, would be a message of half a megabyte. A page is cut there
/// ( with one entry at least ), and the viewer asks for the rest from where it ended.
const PAGE_BYTES: usize = 128 << 10;
/// The entries of a folder the machine reads: a folder with more is not listed. The listing is kept for the next pages, for each viewer.
const MAX_ENTRIES: usize = 50_000;
/// A request is answered within this time, else `BUSY`; and the requests of a viewer on their way at once.
const LIMIT: Duration = Duration::from_secs(5);
const IN_FLIGHT: u8 = 4;
/// The requests on their way for all the viewers together: each is a thread and a disk.
const IN_FLIGHT_ALL: usize = 32;
/// A listing of more than a page is kept this long for the next parts of it.
const KEEP: Duration = Duration::from_secs(10);
/// The most a number of the wire holds ( `ulongJS` ).
const MAX_JS: u64 = 0x1F_FFFF_FFFF_FFFE;

/// The rules of a path: Windows has drives and refuses more names than the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Windows,
    Unix,
}

impl Style {
    pub const HERE: Style = if cfg!(windows) { Style::Windows } else { Style::Unix };
}

/// Why a request is refused. The page is told by `Machine.Browsed.Result`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The path breaks the rules, or goes through a link.
    BadPath,
    NotFound,
    /// The system refused the user of the console - or nobody is logged in to act as.
    Denied,
    /// A file, or a link, where a folder goes.
    NotAFolder,
    Busy,
    /// The owner of the machine does not let the file panel, or this viewer does not control it.
    Off,
    /// The name of a new folder, or of the item a change would make, is taken.
    Exists,
    Failed,
    /// The trash took none of it: no trash for that item, or it did not get there.
    TrashFailed,
    /// A path the program never changes: see `Guard`.
    Protected,
}

impl Refused {
    fn result(self) -> Machine_Browsed_Result {
        match self {
            Refused::BadPath => Machine_Browsed_Result::BAD_PATH,
            Refused::NotFound => Machine_Browsed_Result::NOT_FOUND,
            Refused::Denied => Machine_Browsed_Result::DENIED,
            Refused::NotAFolder => Machine_Browsed_Result::NOT_A_FOLDER,
            Refused::Busy => Machine_Browsed_Result::BUSY,
            Refused::Off => Machine_Browsed_Result::OFF,
            Refused::Exists => Machine_Browsed_Result::EXISTS,
            Refused::Failed => Machine_Browsed_Result::FAILED,
            Refused::TrashFailed => Machine_Browsed_Result::TRASH_FAILED,
            Refused::Protected => Machine_Browsed_Result::PROTECTED,
        }
    }

    /// As the error of a file transfer: `files::send_error` tells the page by its kind.
    fn io(self) -> std::io::Error {
        use std::io::ErrorKind::*;
        std::io::Error::new(
            match self {
                Refused::BadPath => InvalidInput,
                Refused::NotFound => NotFound,
                Refused::Denied | Refused::Off => PermissionDenied,
                _ => Other,
            },
            format!("{self:?}"),
        )
    }
}

// ── the paths ──

/// One name of a path, or the name of a new folder, that this system takes: not empty, `.`, `..`, no controls, no marks of direction,
/// no `/` or `\`, at most 255 characters; on Windows also none of `<>:"|?*`, none ending with a dot or a space, none a device ( `CON`,
/// `NUL.txt`, `COM1` ).
fn name_ok(name: &str, style: Style) -> bool {
    if name.is_empty() || name == "." || name == ".." || name.chars().count() > MAX_NAME {
        return false;
    }
    if name.chars().any(|c| crate::files::hidden(c) || c.is_control() || c == '/' || c == '\\') {
        return false;
    }
    style == Style::Unix || !(name.contains(['<', '>', ':', '"', '|', '?', '*']) || name.ends_with(['.', ' ']) || crate::files::reserved(name))
}

/// The parts of `wire`: on Windows the drive first ( `C:` ), none for the root of the others. Err - the path breaks a rule.
pub fn parse(wire: &str, style: Style) -> Result<Vec<&str>, Refused> {
    if wire.len() > 4 * MAX_CHARS || wire.chars().count() > MAX_CHARS {
        return Err(Refused::BadPath);
    }
    let (drive, rest) = match style {
        Style::Unix => (None, wire.strip_prefix('/').ok_or(Refused::BadPath)?),
        Style::Windows => {
            let b = wire.as_bytes();
            if b.len() < 3 || !b[0].is_ascii_alphabetic() || b[1] != b':' || b[2] != b'/' {
                return Err(Refused::BadPath);
            }
            (Some(&wire[..2]), &wire[3..])
        }
    };
    let mut parts: Vec<&str> = drive.into_iter().collect();
    if !rest.is_empty() {
        for part in rest.split('/') {
            if !name_ok(part, style) {
                return Err(Refused::BadPath);
            }
            parts.push(part);
        }
    }
    if parts.len() - drive.is_some() as usize > MAX_PARTS {
        return Err(Refused::BadPath);
    }
    Ok(parts)
}

/// The path of the system for parts `parse` gave.
fn native(parts: &[&str], style: Style) -> PathBuf {
    let (mut path, rest) = match (style, parts.split_first()) {
        (Style::Windows, Some((drive, rest))) => (PathBuf::from(format!("{drive}\\")), rest),
        _ => (PathBuf::from("/"), parts),
    };
    path.extend(rest);
    path
}

/// What `resolve` found at the end of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Folder,
    File,
}

fn refused(e: &std::io::Error) -> Refused {
    match e.kind() {
        std::io::ErrorKind::NotFound => Refused::NotFound,
        _ => Refused::Denied,
    }
}

/// The path of the system `wire` names, found - every part of it looked at, none a link. A link at the end is `NotAFolder`, one in the
/// middle `BadPath`. Done as the user of the console: the caller wraps it. The one exception: a link of the system itself, see
/// `system_link` - it is followed to the folder it leads to, and what is below that is looked at as before.
pub fn resolve(wire: &str, style: Style) -> Result<(PathBuf, Found), Refused> {
    walk(&parse(wire, style)?, style, Refused::NotAFolder)
}

/// The path of the parts of a wire path, every part looked at, none a link ( but a `system_link` ). A link at the end is `at_end`, one
/// in the middle `BadPath`.
fn walk(parts: &[&str], style: Style, at_end: Refused) -> Result<(PathBuf, Found), Refused> {
    let first = (style == Style::Windows) as usize;
    let mut path = native(&parts[..first], style);
    std::fs::symlink_metadata(&path).map_err(|e| refused(&e))?;
    let mut found = Found::Folder;
    for (i, part) in parts[first..].iter().enumerate() {
        if found == Found::File {
            return Err(Refused::NotAFolder);
        }
        path.push(part);
        let mut meta = std::fs::symlink_metadata(&path).map_err(|e| refused(&e))?;
        if crate::files::is_link(&meta) {
            if !system_link(i, &path, &meta) {
                return Err(if i + 1 == parts.len() - first { at_end } else { Refused::BadPath });
            }
            // the real folder from here on: what is below it is no link of the system, and each part of it is looked at
            path = std::fs::canonicalize(&path).map_err(|e| refused(&e))?;
            meta = std::fs::symlink_metadata(&path).map_err(|e| refused(&e))?;
        }
        found = if meta.is_dir() { Found::Folder } else { Found::File };
    }
    Ok((path, found))
}

/// A link that the system itself made at the root of the tree, and that no user planted: on macOS `/var`, `/tmp` and `/etc` lead to
/// `/private/...`, and the folder for temporary files of each user - `$TMPDIR`, `/var/folders/...` - is below one. A path below such a
/// link is as good as the same path below the folder it leads to; for a path below any other link, `walk` stays as strict as it is.
/// `at` - the place of the part in the path, 0 for the first one below the root; `owner` - the user the link belongs to, `real` - the
/// path the link leads to as the system sees it.
#[cfg_attr(not(any(test, target_os = "macos")), allow(dead_code))]
fn is_system_link(at: usize, name: &str, owner: u32, real: &Path) -> bool {
    at == 0 && owner == 0 && matches!(name, "var" | "tmp" | "etc") && real == Path::new("/private").join(name)
}

/// The links `is_system_link` allows on this machine - macOS only. Tests add links of their own to `TRUSTED`: a Linux or a Windows
/// machine has no `/var` that leads to `/private/var`, so the same situation is made with a folder of the test.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn system_link(at: usize, path: &Path, meta: &std::fs::Metadata) -> bool {
    #[cfg(test)]
    if TRUSTED.lock().unwrap().iter().any(|t| t == path) {
        return true;
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // the real path is asked for only when the rest fits: a link at any other place costs no call
        return at == 0 && matches!(name, "var" | "tmp" | "etc") && is_system_link(at, name, meta.uid(), &std::fs::canonicalize(path).unwrap_or_default());
    }
    #[cfg(not(target_os = "macos"))]
    return false;
}

/// Links of a test that count as links of the system: see `system_link`.
#[cfg(test)]
static TRUSTED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// `f` as the user of the console. The system alone has no user to act as when nobody is logged in: `Denied`.
fn user<T>(f: impl FnOnce() -> Result<T, Refused>) -> Result<T, Refused> {
    match crate::os::files::as_user(|| Ok(f())) {
        Ok(r) => r,
        Err(_) => Err(Refused::Denied),
    }
}

// ── the listing ──

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    File,
    Folder,
    Link,
    Drive,
    Removable,
    Network,
    Optical,
    Home,
}

/// One entry of a folder, or one root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub name:     String,
    pub kind:     ItemKind,
    /// A folder, or a link to one: these go first.
    pub dir:      bool,
    pub size:     u64,
    pub modified: u64,
    pub hidden:   bool,
    pub free:     u64,
    pub total:    u64,
    pub label:    Option<String>,
}

/// A name for the page: each control and mark of direction, and each character past 255, is replaced - a path made of it names nothing,
/// so what hides in a name never reaches the eye of the user, and never a file by its path.
fn shown(name: &str) -> String {
    let odd = |c: char| crate::files::hidden(c) || c.is_control();
    // most names are plain and short: one copy, no growing of a string character by character
    if name.len() <= MAX_NAME && !name.chars().any(odd) {
        return name.to_string();
    }
    let mut out = String::with_capacity(name.len().min(MAX_NAME * 4));
    out.extend(name.chars().take(MAX_NAME).map(|c| if odd(c) { '\u{FFFD}' } else { c }));
    out
}

/// The entry of `name` with `meta`, as read from the folder. `path` - for a link on a system that has no flag of a folder in `meta`;
/// asked for only then, so a folder of many entries makes no path for each.
fn item_of(name: &std::ffi::OsStr, meta: &std::fs::Metadata, path: impl FnOnce() -> PathBuf) -> Item {
    let link = crate::files::is_link(meta);
    #[cfg(windows)]
    let (dir, hidden) = {
        use std::os::windows::fs::MetadataExt;
        let a = meta.file_attributes();
        (a & 0x10 != 0, a & 0x6 != 0) // directory; hidden or system
    };
    #[cfg(not(windows))]
    let (dir, hidden) = (if link { std::fs::metadata(path()).map(|m| m.is_dir()).unwrap_or(false) } else { meta.is_dir() }, name.to_string_lossy().starts_with('.'));
    #[cfg(windows)]
    let _ = path;
    let name = name.to_string_lossy();
    Item {
        name: shown(&name),
        kind: if link { ItemKind::Link } else if dir { ItemKind::Folder } else { ItemKind::File },
        dir,
        size: if dir || link { 0 } else { meta.len().min(MAX_JS) },
        modified: meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| (d.as_millis() as u64).min(MAX_JS)).unwrap_or(0),
        hidden,
        free: 0,
        total: 0,
        label: None,
    }
}

/// The entries of the folder `path`: folders first, then files, the names without regard to case. `cap` - more entries than that make
/// it `Busy`, so does `stop` ( asked every 256 entries ): the time is up.
pub fn list_dir(path: &Path, cap: usize, stop: &dyn Fn() -> bool) -> Result<Vec<Item>, Refused> {
    let entries = std::fs::read_dir(path).map_err(|e| refused(&e))?;
    let mut items = Vec::new();
    for (n, entry) in entries.enumerate() {
        if n >= cap || (n % 256 == 0 && stop()) {
            return Err(Refused::Busy);
        }
        let Ok(entry) = entry else { continue };
        let Ok(meta) = entry.metadata() else { continue };
        let mut item = item_of(&entry.file_name(), &meta, || entry.path());
        // a link of the system ( `/var` on macOS ) is entered by `resolve`, so it is shown as the folder it leads to
        if item.kind == ItemKind::Link && item.dir && system_link(path.parent().is_some() as usize, &entry.path(), &meta) {
            item.kind = ItemKind::Folder;
        }
        items.push(item);
    }
    Ok(sorted(items))
}

/// `items` in the order of a listing: folders first, then by the name without regard to case, then by the name itself. The key of each
/// is made once; the names are compared in place for the entries that differ in case only - no second copy of every name.
fn sorted(items: Vec<Item>) -> Vec<Item> {
    let mut order: Vec<(bool, String, usize)> = items.iter().enumerate().map(|(at, i)| (!i.dir, i.name.to_lowercase(), at)).collect();
    order.sort_unstable_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)).then_with(|| items[a.2].name.cmp(&items[b.2].name)));
    let mut slots: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    order.into_iter().filter_map(|(_, _, at)| slots[at].take()).collect()
}

/// A new folder `name` in the folder `parent`, as the user of the console.
pub fn make_folder(parent: &str, name: &str, style: Style) -> Result<(), Refused> {
    if !name_ok(name, style) {
        return Err(Refused::BadPath);
    }
    user(|| {
        let (dir, found) = resolve(parent, style)?;
        if found != Found::Folder {
            return Err(Refused::NotAFolder);
        }
        match std::fs::create_dir(dir.join(name)) {
            Ok(()) => Ok(()),
            Err(e) => Err(match e.kind() {
                std::io::ErrorKind::AlreadyExists => Refused::Exists,
                std::io::ErrorKind::NotFound => Refused::NotFound,
                std::io::ErrorKind::PermissionDenied => Refused::Denied,
                _ => Refused::Failed,
            }),
        }
    })
}

/// The roots as entries: `name` is the whole path to browse into.
fn roots_items(roots: Vec<Root>) -> Vec<Item> {
    roots
        .into_iter()
        .filter(|r| r.path.chars().count() <= MAX_NAME)
        .map(|r| Item {
            name:     r.path,
            kind:     match r.kind {
                RootKind::Disk | RootKind::Other => ItemKind::Drive,
                RootKind::Removable => ItemKind::Removable,
                RootKind::Network => ItemKind::Network,
                RootKind::Optical => ItemKind::Optical,
                RootKind::Home => ItemKind::Home,
            },
            dir:      true,
            size:     0,
            modified: 0,
            hidden:   false,
            free:     r.free.min(MAX_JS),
            total:    r.total.min(MAX_JS),
            label:    crate::files::label_of(&r.label),
        })
        .collect()
}

/// An answer to a listing: the part asked for.
#[derive(Debug, PartialEq, Eq)]
pub struct Listing {
    /// The path as asked - checked, never rewritten; None - the roots.
    pub path:  Option<String>,
    pub items: Vec<Item>,
    pub more:  bool,
}

/// The `PAGE` entries of `all` from `skip` on, or fewer: as many as fit in `PAGE_BYTES` of names.
fn page(path: Option<&str>, all: &[Item], skip: usize) -> Listing {
    let from = skip.min(all.len());
    let mut bytes = 0;
    let to = (from..(from + PAGE).min(all.len()))
        .find(|&i| {
            bytes += all[i].name.len() + all[i].label.as_ref().map_or(0, |l| l.len()) + 32;
            bytes > PAGE_BYTES && i > from
        })
        .unwrap_or((from + PAGE).min(all.len()));
    Listing { path: path.map(str::to_string), items: all[from..to].to_vec(), more: to < all.len() }
}

/// The listings kept for the next parts of a long folder: the last one of a viewer, for `KEEP`.
struct Cache(Vec<(usize, String, Instant, Arc<Vec<Item>>)>);

impl Cache {
    const fn new() -> Self { Cache(Vec::new()) }

    fn get(&mut self, key: usize, path: &str, now: Instant) -> Option<Arc<Vec<Item>>> {
        self.0.retain(|(_, _, at, _)| now.saturating_duration_since(*at) <= KEEP);
        self.0.iter().find(|(k, p, _, _)| *k == key && p == path).map(|(_, _, _, items)| items.clone())
    }

    /// Only a listing of more than a page is worth keeping.
    fn put(&mut self, key: usize, path: &str, now: Instant, items: &Arc<Vec<Item>>) {
        self.0.retain(|(k, _, _, _)| *k != key);
        if items.len() > PAGE {
            self.0.push((key, path.to_string(), now, items.clone()));
        }
    }

    fn forget(&mut self, key: usize) { self.0.retain(|(k, _, _, _)| *k != key); }
}

static LISTED: Mutex<Cache> = Mutex::new(Cache::new());

/// The part of the listing of `wire` ( None: the roots ) from `skip` on, for the viewer at `key`. `stop` - the time is up.
fn listing(key: usize, wire: Option<&str>, skip: usize, stop: &dyn Fn() -> bool, now: Instant) -> Result<Listing, Refused> {
    let Some(wire) = wire else {
        // as the user of the console: the disks of the user, its mapped drives too; nobody to act as - none are shown
        let roots = user(|| Ok(crate::os::browse::roots()))?;
        return Ok(Listing { path: None, items: roots_items(roots), more: false });
    };
    if skip > 0 {
        if let Some(all) = LISTED.lock().unwrap().get(key, wire, now) {
            return Ok(page(Some(wire), &all, skip));
        }
    }
    parse(wire, Style::HERE)?;
    let all = user(|| {
        let (path, found) = resolve(wire, Style::HERE)?;
        if found != Found::Folder {
            return Err(Refused::NotAFolder);
        }
        list_dir(&path, MAX_ENTRIES, stop)
    })?;
    let all = Arc::new(all);
    LISTED.lock().unwrap().put(key, wire, now, &all);
    Ok(page(Some(wire), &all, skip))
}

// ── changing: rename, move, copy, delete ──
//
// Only for the viewer that controls the machine, when the owner let it ( `--allow modify`, with `browse` and `files` ). Each request is
// worked on a thread of its own, one at a time for a viewer, and answered once. Whatever the page names is checked again: the path as
// for a listing, no link at any place of it, never a path of `Guard`. An item that exists is never written over: `Exists`. Every
// file system call is made as the user of the console. The trash is the one of that user, and never a permanent delete: the function
// that does it is given to the operation - a test gives one that moves the item into a folder of its own.

/// The most items of one request, and the time one request is given.
const MAX_ITEMS: usize = 256;
const CHANGE_LIMIT: Duration = Duration::from_secs(600);
/// The most entries of a folder that is copied, and the depth of it.
const MAX_COPIED: u64 = 1_000_000;
const MAX_DEPTH: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Rename,
    Move,
    Copy,
    Delete,
}

impl Refused {
    /// For the lines of the window.
    fn words(self) -> &'static str {
        match self {
            Refused::BadPath => "a path or a name the program does not take (BAD_PATH)",
            Refused::NotFound => "it is not there (NOT_FOUND)",
            Refused::Denied => "the system refused the user of this computer (DENIED)",
            Refused::NotAFolder => "no folder (NOT_A_FOLDER)",
            Refused::Busy => "no time or no place for it (BUSY)",
            Refused::Off => "the owner of the machine did not let it (OFF)",
            Refused::Exists => "the name is taken, nothing is written over it (EXISTS)",
            Refused::Failed => "it failed (FAILED)",
            Refused::TrashFailed => "the trash did not take it (TRASH_FAILED)",
            Refused::Protected => "the program never changes it (PROTECTED)",
        }
    }
}

// ── the paths that are never changed ──

/// The paths a change never touches, whatever the page asks and the system would let: the roots of the disks, the system, the programs, the
/// folder of the user itself, this program and its files. Compared by the parts of the path, without regard to case on Windows; the
/// path found on the disk is compared too - a short name of 8.3 or another case is the same folder.
///
/// `exact` - the folder or file itself, not what is in it; `tree` - it and all that is in it. A folder that holds one of them is kept too:
/// it cannot be deleted or moved without them. Files copied or moved INTO a folder of `exact` are no change of it; into a `tree` they are.
#[derive(Clone, Debug)]
pub struct Guard {
    style: Style,
    exact: Vec<(String, &'static str)>,
    tree:  Vec<(String, &'static str)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // each system builds its own
pub enum Unix {
    Linux,
    Mac,
    Android,
}

/// The parts of a path as one text to compare.
fn key_of(parts: &[&str], style: Style) -> String {
    let joined = parts.join("/");
    if style == Style::Windows { joined.to_lowercase() } else { joined }
}

/// `key` is `base` or lies in it.
fn within(key: &str, base: &str) -> bool { !base.is_empty() && (key == base || (key.starts_with(base) && key[base.len()..].starts_with('/'))) }

/// A path of the system as the wire has it, without checking: `\` is `/`, no `/` at the end but of a root.
fn plain_wire(text: &str) -> String {
    let text = text.strip_prefix(r"\\?\").unwrap_or(text).replace('\\', "/");
    if text.len() > 3 { text.trim_end_matches('/').to_string() } else if text.len() == 2 && text.ends_with(':') { format!("{text}/") } else { text }
}

struct Lists {
    style: Style,
    exact: Vec<(String, &'static str)>,
    tree:  Vec<(String, &'static str)>,
}

impl Lists {
    fn new(style: Style) -> Self { Lists { style, exact: Vec::new(), tree: Vec::new() } }

    fn key(&self, wire: &str) -> Option<String> { parse(&plain_wire(wire), self.style).ok().map(|p| key_of(&p, self.style)) }

    fn exact(&mut self, wire: &str, why: &'static str) {
        if let Some(k) = self.key(wire) {
            self.exact.push((k, why));
        }
    }

    fn tree(&mut self, wire: &str, why: &'static str) {
        if let Some(k) = self.key(wire) {
            self.tree.push((k, why));
        }
    }

    fn done(self) -> Guard { Guard { style: self.style, exact: self.exact, tree: self.tree } }
}

/// The parent of a wire path: `C:/a/b` is `C:/a`, `C:/a` is `C:/`.
fn parent_wire(wire: &str) -> Option<String> {
    let (up, _) = wire.rsplit_once('/')?;
    Some(if up.is_empty() || up.ends_with(':') { format!("{up}/") } else { up.to_string() })
}

/// `name` in the folder `parent`, as wires.
fn join_wire(parent: &str, name: &str) -> String { if parent.ends_with('/') { format!("{parent}{name}") } else { format!("{parent}/{name}") } }

impl Guard {
    #[cfg_attr(not(windows), allow(dead_code))] // the tests of every system build it
    /// Windows. `env` - the variables of the system; `profile` - the folder of the user of the console; `program` - the files and the
    /// folder of this program; `service` - the folder of the service.
    pub fn windows(env: &dyn Fn(&str) -> Option<String>, profile: Option<&str>, program: &[String], service: Option<&str>) -> Guard {
        let mut l = Lists::new(Style::Windows);
        let get = |name: &str| env(name).map(|v| plain_wire(&v)).filter(|v| !v.is_empty());
        let drive = get("SystemDrive").map(|d| d.trim_end_matches('/').to_string()).unwrap_or_else(|| "C:".into());
        let at = |tail: &str| format!("{drive}/{tail}");
        for windows in [Some(at("Windows")), get("SystemRoot"), get("windir")].into_iter().flatten() {
            l.tree(&windows, "a folder of the system");
        }
        for (name, default) in [("ProgramFiles", "Program Files"), ("ProgramFiles(x86)", "Program Files (x86)"), ("ProgramW6432", "Program Files")] {
            l.tree(&get(name).unwrap_or_else(|| at(default)), "a folder of the programs");
        }
        l.exact(&get("ProgramData").unwrap_or_else(|| at("ProgramData")), "the folder of the data of the programs");
        l.exact(&at("Users"), "the folder of the users");
        let profile = profile.map(plain_wire).or_else(|| get("USERPROFILE"));
        if let Some(profile) = &profile {
            l.exact(profile, "the folder of the user itself");
            if let Some(users) = parent_wire(profile) {
                l.exact(&users, "the folder of the users");
            }
        }
        for tail in ["$Recycle.Bin", "System Volume Information", "Recovery", "Boot", "EFI"] {
            l.tree(&at(tail), "a folder of the system");
        }
        for tail in ["bootmgr", "BOOTNXT", "pagefile.sys", "hiberfil.sys", "swapfile.sys"] {
            l.exact(&at(tail), "a file of the system");
        }
        for file in program {
            l.exact(file, "this program");
        }
        if let Some(service) = service {
            l.tree(service, "the folder of the service of this program");
        }
        l.done()
    }

    /// Linux, macOS, Android.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn unix(kind: Unix, home: Option<&str>, program: &[String]) -> Guard {
        let mut l = Lists::new(Style::Unix);
        l.exact("/", "the root");
        let (exact, tree): (&[&str], &[&str]) = match kind {
            Unix::Linux => (
                &["/home", "/var", "/run", "/root", "/mnt", "/media"],
                &["/bin", "/boot", "/dev", "/etc", "/lib", "/lib32", "/lib64", "/libx32", "/proc", "/sbin", "/sys", "/usr"],
            ),
            Unix::Mac => (&["/Users", "/Library", "/Applications", "/Volumes"], &["/System", "/usr", "/bin", "/sbin", "/private", "/dev", "/cores"]),
            Unix::Android => (&["/storage", "/storage/emulated", "/storage/emulated/0", "/sdcard", "/mnt"], &["/data", "/system", "/vendor", "/product", "/apex", "/proc", "/dev", "/sys", "/etc"]),
        };
        for p in exact {
            l.exact(p, "a folder of the system");
        }
        for p in tree {
            l.tree(p, "a folder of the system");
        }
        if let Some(home) = home {
            l.exact(home, "the home folder itself");
        }
        for file in program {
            l.exact(file, "this program");
        }
        l.done()
    }

    /// The guard of this system: made at each request - the user at the console may be another since the last.
    pub fn here() -> Guard {
        let program = program_wires();
        #[cfg(windows)]
        {
            let service = crate::os::browse::wire(&crate::os::service::folder());
            Guard::windows(&|k| std::env::var(k).ok(), crate::os::browse::profile().as_deref(), &program, service.as_deref())
        }
        #[cfg(not(windows))]
        {
            let home = std::env::var("HOME").ok().map(|h| plain_wire(&h));
            let kind = if cfg!(target_os = "macos") { Unix::Mac } else if cfg!(target_os = "android") { Unix::Android } else { Unix::Linux };
            Guard::unix(kind, home.as_deref(), &program)
        }
    }

    /// Why the path of `parts` is never changed - renamed, moved, copied, deleted; None - it may be.
    pub fn forbids(&self, parts: &[&str]) -> Option<&'static str> {
        let first = (self.style == Style::Windows) as usize;
        if parts.len() <= first {
            return Some("the root of a disk");
        }
        if let Some(why) = self.system_name(parts) {
            return Some(why);
        }
        let key = key_of(parts, self.style);
        if let Some((_, why)) = self.exact.iter().find(|(k, _)| *k == key) {
            return Some(why);
        }
        if let Some((_, why)) = self.tree.iter().find(|(k, _)| within(&key, k)) {
            return Some(why);
        }
        // holds one that is kept: it cannot be moved or deleted without it
        self.exact.iter().chain(&self.tree).find(|(k, _)| *k != key && within(k, &key)).map(|_| "it holds a folder or a file that is kept")
    }

    /// Why nothing is put INTO the folder of `parts` ( a move or a copy to it ); None - it may be.
    pub fn forbids_into(&self, parts: &[&str]) -> Option<&'static str> {
        let first = (self.style == Style::Windows) as usize;
        if parts.len() <= first {
            return None;
        }
        if let Some(why) = self.system_name(parts) {
            return Some(why);
        }
        let key = key_of(parts, self.style);
        self.tree.iter().find(|(k, _)| within(&key, k)).map(|(_, why)| *why)
    }

    /// The folders at the root of any disk of Windows the system keeps.
    fn system_name(&self, parts: &[&str]) -> Option<&'static str> {
        (self.style == Style::Windows && parts.len() >= 2 && matches!(parts[1].to_lowercase().as_str(), "$recycle.bin" | "system volume information")).then_some("a folder of the system")
    }
}

/// This program and its files, as wires: the exe, its folder, the settings, the key, the line.
fn program_wires() -> Vec<String> {
    let mut all = Vec::new();
    let to_wire = |p: &Path| -> Option<String> {
        #[cfg(windows)]
        return crate::os::browse::wire(p);
        #[cfg(not(windows))]
        return p.to_str().map(String::from);
    };
    if let Ok(exe) = std::env::current_exe() {
        all.extend(to_wire(&exe));
        if let Some(dir) = exe.parent() {
            all.extend(to_wire(dir));
            for file in ["adhoc-remotedesk.settings", "adhoc-remotedesk.line", "host.key"] {
                all.extend(to_wire(&dir.join(file)));
            }
        }
    }
    if let Some(key) = crate::session::key_file() {
        all.extend(to_wire(&key));
    }
    all
}

/// The path of the disk `path` is, as a wire, for the comparison with the guard.
fn canonical_wire(path: &Path) -> Option<String> {
    let found = std::fs::canonicalize(path).ok()?;
    #[cfg(windows)]
    return crate::os::browse::wire(&found);
    #[cfg(not(windows))]
    return found.to_str().map(String::from);
}

// ── the operations ──

/// What the operations need: the rules of the system, the guard, the trash, and the time. `report` is told of each item as it ends.
pub struct Ctx<'a> {
    pub style:  Style,
    pub guard:  &'a Guard,
    /// To the trash of the user; never a permanent delete.
    pub trash:  &'a dyn Fn(&Path) -> std::io::Result<()>,
    /// The time of the request is up, or the viewer is gone.
    pub stop:   &'a dyn Fn() -> bool,
    pub report: &'a mut dyn FnMut(&Report),
}

/// One item that ended. `to` - the path it went to; `bytes` - what it held, when that is known; `folder` - a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub op:     Op,
    pub from:   String,
    pub to:     Option<String>,
    pub bytes:  Option<u64>,
    pub files:  Option<u64>,
    pub folder: bool,
    pub result: Result<(), Refused>,
    /// Where it went wrong inside a folder.
    pub detail: Option<String>,
}

/// How a request ended.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub first:       Option<Refused>,
    pub done:        u32,
    pub failed:      u32,
    /// The name of the first item that failed.
    pub failed_name: Option<String>,
}

impl Outcome {
    fn item(&mut self, name: &str, result: Result<(), Refused>) {
        match result {
            Ok(()) => self.done += 1,
            Err(why) => {
                self.failed += 1;
                if self.first.is_none() {
                    self.first = Some(why);
                    self.failed_name = Some(shown(name));
                }
            }
        }
    }

    pub fn result(&self) -> Machine_Browsed_Result { self.first.map(Refused::result).unwrap_or(Machine_Browsed_Result::OK) }
}

/// The last part of a wire path.
fn name_of_wire(wire: &str) -> &str { wire.rsplit('/').find(|p| !p.is_empty()).unwrap_or(wire) }

fn io_refused(e: &std::io::Error) -> Refused {
    match e.kind() {
        std::io::ErrorKind::NotFound => Refused::NotFound,
        std::io::ErrorKind::PermissionDenied => Refused::Denied,
        std::io::ErrorKind::AlreadyExists => Refused::Exists,
        _ => Refused::Failed,
    }
}

/// The item a path of the wire names: found - every part looked at, none a link, the last one too - and kept by no rule of `guard`.
fn locate(ctx: &Ctx, wire: &str) -> Result<(PathBuf, Found), Refused> {
    let parts = parse(wire, ctx.style)?;
    if ctx.guard.forbids(&parts).is_some() {
        return Err(Refused::Protected);
    }
    let (path, found) = walk(&parts, ctx.style, Refused::BadPath)?;
    // the path on the disk: 8.3 names and other cases are the same folder
    if let Some(on_disk) = canonical_wire(&path) {
        if let Ok(parts) = parse(&on_disk, ctx.style) {
            if ctx.guard.forbids(&parts).is_some() {
                return Err(Refused::Protected);
            }
        }
    }
    Ok((path, found))
}

/// The folder a move or a copy goes to: found, no link, a folder; not in a `tree` of the guard. Its path on the disk too.
fn locate_folder(ctx: &Ctx, wire: &str) -> Result<(PathBuf, PathBuf), Refused> {
    let parts = parse(wire, ctx.style)?;
    if ctx.guard.forbids_into(&parts).is_some() {
        return Err(Refused::Protected);
    }
    let (path, found) = resolve(wire, ctx.style)?;
    if found != Found::Folder {
        return Err(Refused::NotAFolder);
    }
    let canon = std::fs::canonicalize(&path).map_err(|e| refused(&e))?;
    if let Some(on_disk) = canonical_wire(&path) {
        if let Ok(parts) = parse(&on_disk, ctx.style) {
            if ctx.guard.forbids_into(&parts).is_some() {
                return Err(Refused::Protected);
            }
        }
    }
    Ok((path, canon))
}

/// A move that writes over nothing: Err `AlreadyExists` when `to` is there. On Windows the system makes it ( no replace ); elsewhere the
/// name is looked at just before - a name made in that moment by another program can be written over.
fn move_new(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    return crate::os::browse::move_new(from, to);
    #[cfg(not(windows))]
    {
        if std::fs::symlink_metadata(to).is_ok() {
            return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
        }
        std::fs::rename(from, to)
    }
}

/// The move failed because `to` is on another disk.
fn other_disk(e: &std::io::Error) -> bool { e.kind() == std::io::ErrorKind::CrossesDevices || e.raw_os_error() == Some(if cfg!(windows) { 17 } else { 18 }) }

/// What a tree holds: files, and bytes - nothing followed. Err - a link, or a thing that is no file and no folder, at `.1`.
fn tree_stats(path: &Path, depth: usize, stats: &mut (u64, u64, u64), stop: &dyn Fn() -> bool) -> Result<(), (Refused, PathBuf)> {
    let fail = |why| (why, path.to_path_buf());
    let meta = std::fs::symlink_metadata(path).map_err(|e| (io_refused(&e), path.to_path_buf()))?;
    if crate::files::is_link(&meta) {
        return Err(fail(Refused::Failed));
    }
    stats.2 += 1;
    if stats.2 > MAX_COPIED || depth > MAX_DEPTH || stop() {
        return Err(fail(Refused::Busy));
    }
    if meta.is_dir() {
        for entry in std::fs::read_dir(path).map_err(|e| (io_refused(&e), path.to_path_buf()))? {
            let entry = entry.map_err(|e| (io_refused(&e), path.to_path_buf()))?;
            tree_stats(&entry.path(), depth + 1, stats, stop)?;
        }
    } else if meta.is_file() {
        stats.0 += 1;
        stats.1 += meta.len();
    } else {
        return Err(fail(Refused::Failed));
    }
    Ok(())
}

/// The bytes of `source` to `target` through `buffer`, the time looked at after each piece: a file of many gigabytes does not outlast
/// the request. `io::copy` takes 8 KiB at a time - a buffer of a megabyte is 3 to 4 times faster on a big file. Err `TimedOut` - stopped.
fn copy_bytes(source: &mut File, target: &mut File, buffer: &mut [u8], stop: &dyn Fn() -> bool) -> std::io::Result<u64> {
    use std::io::{Read, Write};
    let mut total = 0u64;
    loop {
        if stop() {
            return Err(std::io::Error::from(std::io::ErrorKind::TimedOut));
        }
        let n = match source.read(buffer) {
            Ok(0) => return Ok(total),
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        target.write_all(&buffer[..n])?;
        total += n as u64;
    }
}

/// One entry copied from `from` to `to`, which is not there: a file by its bytes, a folder by its entries; a link, or what is no file and
/// no folder, is an error - nothing is followed, nothing skipped.
fn copy_entry(from: &Path, to: &Path, depth: usize, count: &mut u64, stop: &dyn Fn() -> bool, durable: bool, buffer: &mut [u8]) -> Result<(), (Refused, PathBuf)> {
    let fail = |why: Refused| (why, from.to_path_buf());
    let meta = std::fs::symlink_metadata(from).map_err(|e| (io_refused(&e), from.to_path_buf()))?;
    *count += 1;
    if *count > MAX_COPIED || depth > MAX_DEPTH {
        return Err(fail(Refused::Failed));
    }
    if stop() {
        return Err(fail(Refused::Busy));
    }
    if crate::files::is_link(&meta) {
        return Err(fail(Refused::Failed));
    }
    if meta.is_dir() {
        std::fs::create_dir(to).map_err(|e| (io_refused(&e), to.to_path_buf()))?;
        for entry in std::fs::read_dir(from).map_err(|e| (io_refused(&e), from.to_path_buf()))? {
            let entry = entry.map_err(|e| (io_refused(&e), from.to_path_buf()))?;
            copy_entry(&entry.path(), &to.join(entry.file_name()), depth + 1, count, stop, durable, buffer)?;
        }
        let _ = std::fs::set_permissions(to, meta.permissions());
        Ok(())
    } else if meta.is_file() {
        let mut source = File::open(from).map_err(|e| (io_refused(&e), from.to_path_buf()))?;
        let mut target = File::options().write(true).create_new(true).open(to).map_err(|e| (io_refused(&e), to.to_path_buf()))?;
        let copied = copy_bytes(&mut source, &mut target, buffer, stop).map_err(|e| (if e.kind() == std::io::ErrorKind::TimedOut { Refused::Busy } else { io_refused(&e) }, to.to_path_buf()))?;
        if copied != meta.len() {
            return Err((Refused::Failed, from.to_path_buf()));
        }
        // a copy leaves the source where it is: the system writes it out in its time. A move to another disk is told done only when the
        // copy is on the disk - the source goes to the trash then
        if durable {
            target.sync_all().map_err(|e| (io_refused(&e), to.to_path_buf()))?;
        }
        if let Ok(modified) = meta.modified() {
            let _ = target.set_modified(modified);
        }
        drop(target);
        let _ = std::fs::set_permissions(to, meta.permissions());
        Ok(())
    } else {
        Err(fail(Refused::Failed))
    }
}

/// The tree at `from` copied to `to`, which is not there; what was made is removed when anything goes wrong - nothing half is left.
/// Ok: the files and the bytes copied, counted on the copy.
fn copy_tree(from: &Path, to: &Path, stop: &dyn Fn() -> bool, durable: bool) -> Result<(u64, u64), (Refused, PathBuf)> {
    let mut count = 0;
    // one buffer for the whole tree: its pages are touched only as far as a file needs them
    let mut buffer = vec![0u8; 1 << 20];
    if let Err(e) = copy_entry(from, to, 0, &mut count, stop, durable, &mut buffer) {
        // `to` did not exist before: all that is there is what this copy made
        if !matches!(e.0, Refused::Exists) || e.1 != to {
            let _ = std::fs::remove_dir_all(to).or_else(|_| std::fs::remove_file(to));
        }
        return Err(e);
    }
    let mut stats = (0, 0, 0);
    match tree_stats(to, 0, &mut stats, stop) {
        Ok(()) => Ok((stats.0, stats.1)),
        Err(e) => {
            let _ = std::fs::remove_dir_all(to).or_else(|_| std::fs::remove_file(to));
            Err(e)
        }
    }
}

/// `inner` is `outer` or lies in it.
fn inside(inner: &Path, outer: &Path) -> bool { inner.starts_with(outer) }

/// Rename the item `wire` to `name`, in the same folder.
pub fn rename(ctx: &mut Ctx, wire: &str, name: &str) -> Outcome {
    let mut out = Outcome::default();
    let mut report = Report { op: Op::Rename, from: wire.to_string(), to: None, bytes: None, files: None, folder: false, result: Ok(()), detail: None };
    let result = rename_item(ctx, wire, name, &mut report);
    report.result = result;
    (ctx.report)(&report);
    out.item(name_of_wire(wire), result);
    out
}

fn rename_item(ctx: &Ctx, wire: &str, name: &str, report: &mut Report) -> Result<(), Refused> {
    let parent = parent_wire(wire).ok_or(Refused::BadPath)?;
    report.to = Some(join_wire(&parent, name));
    if !name_ok(name, ctx.style) {
        return Err(Refused::BadPath);
    }
    let (path, found) = locate(ctx, wire)?;
    report.folder = found == Found::Folder;
    if found == Found::File {
        report.bytes = std::fs::symlink_metadata(&path).ok().map(|m| m.len());
    }
    let target = path.with_file_name(name);
    if path.file_name().is_some_and(|old| old == name) {
        return Ok(()); // the same name: nothing to do
    }
    if std::fs::symlink_metadata(&target).is_ok() {
        // a change of case only is a rename of the same item on a system that does not tell the cases apart: Windows, and macOS and
        // Linux on a disk that is made so ( the default of a Mac )
        if !same_item(&path, &target) || named_there(&target) {
            return Err(Refused::Exists);
        }
        return std::fs::rename(&path, &target).map_err(|e| io_refused(&e));
    }
    move_new(&path, &target).map_err(|e| io_refused(&e))
}

/// `a` and `b` are one item, by two names - only the case of them differs on a disk that does not tell the cases apart.
fn same_item(a: &Path, b: &Path) -> bool {
    #[cfg(windows)]
    return std::fs::canonicalize(a).ok().zip(std::fs::canonicalize(b).ok()).is_some_and(|(a, b)| a == b);
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::MetadataExt;
        // the two names are the same but for the case; two names of one inode that are not ( a hard link ) are two items
        let (Ok(x), Ok(y)) = (std::fs::symlink_metadata(a), std::fs::symlink_metadata(b)) else { return false };
        let lower = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase());
        (x.dev(), x.ino()) == (y.dev(), y.ino()) && lower(a) == lower(b)
    }
}

/// An entry of the folder of `path` has exactly its name: on a disk that does not tell the cases apart there is none for a name that
/// is there in another case. Windows has no such test: it does not look - there the system renames, and refuses what it must.
fn named_there(path: &Path) -> bool {
    #[cfg(windows)]
    {
        let _ = path;
        return false;
    }
    #[cfg(not(windows))]
    {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return false };
        std::fs::read_dir(parent).is_ok_and(|mut entries| entries.any(|e| e.is_ok_and(|e| e.file_name() == name)))
    }
}

/// Move - or `copy` - the items of `paths` into the folder `to`, each by its name. An item that fails does not stop the others.
pub fn transfer(ctx: &mut Ctx, paths: &[String], to: &str, copy: bool) -> Outcome {
    let mut out = Outcome::default();
    let op = if copy { Op::Copy } else { Op::Move };
    let folder = locate_folder(ctx, to);
    for wire in paths {
        let mut report = Report { op, from: wire.clone(), to: None, bytes: None, files: None, folder: false, result: Ok(()), detail: None };
        let result = match (&folder, (ctx.stop)()) {
            (_, true) => Err(Refused::Busy),
            (Err(why), _) => Err(*why),
            (Ok((to_path, canon)), false) => transfer_item(ctx, wire, to, to_path, canon, copy, &mut report),
        };
        report.result = result;
        (ctx.report)(&report);
        out.item(name_of_wire(wire), result);
    }
    out
}

fn transfer_item(ctx: &Ctx, wire: &str, to_wire: &str, to_path: &Path, to_canon: &Path, copy: bool, report: &mut Report) -> Result<(), Refused> {
    let (path, found) = locate(ctx, wire)?;
    let name = path.file_name().ok_or(Refused::BadPath)?.to_os_string();
    let target = to_path.join(&name);
    report.to = Some(join_wire(to_wire, name_of_wire(wire)));
    report.folder = found == Found::Folder;
    if found == Found::File {
        report.bytes = std::fs::symlink_metadata(&path).ok().map(|m| m.len());
    }
    // into itself, or into what is in it
    let source = std::fs::canonicalize(&path).map_err(|e| refused(&e))?;
    if inside(to_canon, &source) {
        return Err(Refused::BadPath);
    }
    if !copy && source.parent() == Some(to_canon) {
        return Ok(()); // already there: nothing to do
    }
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err(Refused::Exists);
    }
    if copy {
        return match copy_tree(&path, &target, ctx.stop, false) {
            Ok((files, bytes)) => {
                if found == Found::Folder {
                    (report.files, report.bytes) = (Some(files), Some(bytes));
                }
                Ok(())
            }
            Err((why, at)) => {
                report.detail = Some(at.display().to_string());
                Err(why)
            }
        };
    }
    match move_new(&path, &target) {
        Ok(()) => Ok(()),
        Err(e) if other_disk(&e) => move_across(ctx, &path, &target, found, report),
        Err(e) => Err(io_refused(&e)),
    }
}

/// A move to another disk: copied, checked to hold the same files and bytes, and only then the source goes to the trash - if the trash
/// does not take it, the copy is removed again and the source stays.
fn move_across(ctx: &Ctx, from: &Path, to: &Path, found: Found, report: &mut Report) -> Result<(), Refused> {
    let mut before = (0, 0, 0);
    if let Err((why, at)) = tree_stats(from, 0, &mut before, ctx.stop) {
        report.detail = Some(at.display().to_string());
        return Err(why);
    }
    let (files, bytes) = match copy_tree(from, to, ctx.stop, true) {
        Ok(done) => done,
        Err((why, at)) => {
            report.detail = Some(at.display().to_string());
            return Err(why);
        }
    };
    if (files, bytes) != (before.0, before.1) {
        let _ = std::fs::remove_dir_all(to).or_else(|_| std::fs::remove_file(to));
        return Err(Refused::Failed);
    }
    if found == Found::Folder {
        (report.files, report.bytes) = (Some(files), Some(bytes));
    }
    match (ctx.trash)(from) {
        Ok(()) => Ok(()),
        Err(_) => {
            let _ = std::fs::remove_dir_all(to).or_else(|_| std::fs::remove_file(to));
            Err(Refused::TrashFailed)
        }
    }
}

/// The items of `paths` to the trash of the user, each. An item that fails does not stop the others.
pub fn delete(ctx: &mut Ctx, paths: &[String]) -> Outcome {
    let mut out = Outcome::default();
    for wire in paths {
        let mut report = Report { op: Op::Delete, from: wire.clone(), to: None, bytes: None, files: None, folder: false, result: Ok(()), detail: None };
        let result = if (ctx.stop)() { Err(Refused::Busy) } else { delete_item(ctx, wire, &mut report) };
        report.result = result;
        (ctx.report)(&report);
        out.item(name_of_wire(wire), result);
    }
    out
}

fn delete_item(ctx: &Ctx, wire: &str, report: &mut Report) -> Result<(), Refused> {
    let (path, found) = locate(ctx, wire)?;
    report.folder = found == Found::Folder;
    if found == Found::File {
        report.bytes = std::fs::symlink_metadata(&path).ok().map(|m| m.len());
    }
    (ctx.trash)(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => Refused::Denied,
        std::io::ErrorKind::NotFound => Refused::NotFound,
        _ => Refused::TrashFailed,
    })
}

// ── the requests of a viewer ──

/// The requests of each viewer on their way, by the address of its connection.
static SLOTS: Mutex<Vec<(usize, u8)>> = Mutex::new(Vec::new());

/// A request on its way: given back when it is dropped.
struct Slot(usize);

impl Slot {
    /// None - the viewer has `IN_FLIGHT` requests on their way, or all of them `IN_FLIGHT_ALL`.
    fn take(key: usize) -> Option<Slot> {
        let taken = admit(&mut SLOTS.lock().unwrap(), key, IN_FLIGHT_ALL);
        taken.then(|| Slot(key)) // not before the lock is let go, and not when none was taken: a `Slot` that is dropped gives a place back
    }
}

/// A place for `key` among `slots`, when the viewer has less than `IN_FLIGHT` and all of them less than `all`.
fn admit(slots: &mut Vec<(usize, u8)>, key: usize, all: usize) -> bool {
    if slots.iter().map(|(_, n)| *n as usize).sum::<usize>() >= all {
        return false;
    }
    match slots.iter_mut().find(|(k, _)| *k == key) {
        Some((_, n)) if *n >= IN_FLIGHT => return false,
        Some((_, n)) => *n += 1,
        None => slots.push((key, 1)),
    }
    true
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut slots = SLOTS.lock().unwrap();
        if let Some(at) = slots.iter().position(|(k, _)| *k == self.0) {
            slots[at].1 -= 1;
            if slots[at].1 == 0 {
                slots.swap_remove(at);
            }
        }
    }
}

fn key(conn: &Connection) -> usize { conn as *const Connection as usize }

pub fn register() {
    actor0::working::on_receive_d::Viewer_BrowseRequest.add(on_browse);
    actor0::working::on_receive_d::Viewer_MakeFolder.add(on_make_folder);
    actor0::working::on_receive_d::Viewer_FetchRequest.add(on_fetch);
    actor0::working::on_receive_d::Viewer_DropInto.add(on_drop_into);
    actor0::working::on_receive_d::Viewer_RenameRequest.add(on_rename);
    actor0::working::on_receive_d::Viewer_MoveRequest.add(on_move);
    actor0::working::on_receive_d::Viewer_DeleteRequest.add(on_delete);
}

/// The viewer on `conn` left: what is kept for it goes.
pub fn stop(conn: &Connection) {
    LISTED.lock().unwrap().forget(key(conn));
    SLOTS.lock().unwrap().retain(|(k, _)| *k != key(conn));
}

/// Why the file panel is refused to a viewer, if it is: the owner did not let it, files are denied, the viewer does not control.
fn refusal(controls: bool, allowed: &crate::session::Allowed) -> Option<&'static str> {
    if !allowed.browse {
        Some("the owner of the machine did not let it ( --allow browse )")
    } else if !allowed.files {
        Some("files are denied ( --deny files )")
    } else if !controls {
        Some("the viewer does not control the machine")
    } else {
        None
    }
}

/// Why a change of the files is refused to a viewer, if it is: all that the file panel needs, and the owner let changes.
fn modify_refusal(controls: bool, allowed: &crate::session::Allowed) -> Option<&'static str> {
    refusal(controls, allowed).or(if allowed.modify { None } else { Some("the owner of the machine did not let changes ( --allow modify )") })
}

/// The request of `conn`: the viewer for the log, or - refused, and told in the log with its reason - Err.
fn check(conn: &Connection, what: &str) -> Result<Who, ()> {
    let who = Who::of(conn);
    match refusal(crate::session::controls(conn), &crate::session::allowed()) {
        None => Ok(who),
        Some(why) => {
            filelog::refused(&who, "📂", format!("asked to {what}: refused - {why}"));
            Err(())
        }
    }
}

/// `check` for a change of the files.
fn check_modify(conn: &Connection, what: &str) -> Result<Who, ()> {
    let who = Who::of(conn);
    match modify_refusal(crate::session::controls(conn), &crate::session::allowed()) {
        None => Ok(who),
        Some(why) => {
            filelog::refused(&who, "📂", format!("asked to {what}: refused - {why}"));
            Err(())
        }
    }
}

/// `job` on a thread of its own, its answer awaited for `limit` on another: `done` gets what `job` returned, or None when the time was up -
/// `job` is told by its flag, and what it makes then is not told. `job` goes on on its thread until it ends, and `keep` is dropped with it.
fn run_limited<T: Send + 'static, K: Send + 'static>(
    limit: Duration, keep: K, job: impl FnOnce(&AtomicBool) -> T + Send + 'static, done: impl FnOnce(Option<T>) + Send + 'static,
) {
    let (tx, rx) = mpsc::channel();
    let late = Arc::new(AtomicBool::new(false));
    let worker_late = late.clone();
    std::thread::Builder::new()
        .name("file panel".into())
        .spawn(move || {
            let _keep = keep;
            let _ = tx.send(job(&worker_late));
        })
        .expect("the thread of a request of the file panel");
    std::thread::Builder::new()
        .name("file panel answer".into())
        .spawn(move || {
            let got = rx.recv_timeout(limit).ok();
            if got.is_none() {
                late.store(true, Ordering::Release);
            }
            done(got);
        })
        .expect("the thread of an answer of the file panel");
}

/// `job` for the viewer on `conn`, as `run_limited` runs it, within `LIMIT`; `busy` - the viewer has `IN_FLIGHT` requests on their way.
/// The place of the request is kept by the work: a disk that does not answer goes on counting among the requests on their way.
fn limited<T: Send + 'static>(
    conn: &Connection, busy: impl FnOnce(&Arc<Connection>), job: impl FnOnce(&Arc<Connection>, &AtomicBool) -> T + Send + 'static,
    done: impl FnOnce(&Arc<Connection>, Option<T>) + Send + 'static,
) {
    let Some(viewer) = crate::session::viewer(conn) else { return };
    let Some(slot) = Slot::take(key(conn)) else { return busy(&viewer) };
    let worker_viewer = viewer.clone();
    run_limited(LIMIT, slot, move |late| job(&worker_viewer, late), move |got| done(&viewer, got));
}

fn on_browse(req: &mut Viewer_BrowseRequest, conn: &Connection, _actor: &Actor0) {
    let (id, wire, skip) = (req.id, req.path.clone(), req.skip as usize);
    let what = format!("list {}", wire.as_deref().unwrap_or("the disks"));
    let Ok(who) = check(conn, &what) else { return answer(conn, id, Err(Refused::Off)) };
    let conn_key = key(conn);
    let (busy_who, busy_what) = (who.clone(), what.clone());
    limited(
        conn,
        move |viewer| {
            filelog::refused(&busy_who, "📂", format!("asked to {busy_what}: refused - too many requests at once"));
            answer(viewer, id, Err(Refused::Busy))
        },
        move |_, late| listing(conn_key, wire.as_deref(), skip, &|| late.load(Ordering::Acquire), Instant::now()).map(|l| (l, wire)),
        move |viewer, got| {
            let got = got.unwrap_or(Err(Refused::Busy));
            match &got {
                Ok((l, Some(path))) => {
                    let part = if skip == 0 { String::new() } else { format!(" from the entry {skip}") };
                    let act = if skip == 0 { Act::Listed } else { Act::Other };
                    filelog::event(&who, act, "📂", Tone::Quiet, format!("lists {path}{part}: {} entries{}", l.items.len(), if l.more { " and more" } else { "" }));
                }
                Ok((l, None)) => filelog::event(&who, Act::Listed, "📂", Tone::Quiet, format!("lists the disks: {} entries", l.items.len())),
                Err(why) => filelog::refused(&who, "📂", format!("could not list {}: {}", what_of(&what), why.words())),
            }
            answer(viewer, id, got.map(|(l, _)| l));
        },
    );
}

/// What a request was about, for the log of a refusal: its words without the verb.
fn what_of(what: &str) -> &str { what.split_once(' ').map(|(_, rest)| rest).unwrap_or(what) }

/// The answer to a listing.
fn answer(conn: &Connection, id: u32, got: Result<Listing, Refused>) {
    let mut told = Machine_Browsed::default();
    told.id = id;
    match got {
        Ok(listing) => {
            told.set_result(Machine_Browsed_Result::OK);
            told.path = listing.path;
            told.entries = Some(listing.items.iter().map(entry_of).collect());
            told.set_more(listing.more);
        }
        Err(why) => {
            told.set_result(why.result());
            told.entries = Some(Vec::new());
        }
    }
    // the transmitter of a connection takes one message at a time: a busy one is asked again, a moment, before the page is given up
    let until = Instant::now() + Duration::from_secs(3);
    while !actor0::working::transmitter::send_machine_browsed(told.clone(), conn) {
        if Instant::now() >= until || conn.ext_connection().is_none() {
            tsay!("📂", Quiet, BrowseListNotTaken);
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn entry_of(item: &Item) -> Machine_Entry {
    let mut entry = Machine_Entry::default();
    entry.name = Some(item.name.clone());
    entry.set_kind(match item.kind {
        ItemKind::File => Machine_Entry_Kind::FILE,
        ItemKind::Folder => Machine_Entry_Kind::FOLDER,
        ItemKind::Link => Machine_Entry_Kind::LINK,
        ItemKind::Drive => Machine_Entry_Kind::DRIVE,
        ItemKind::Removable => Machine_Entry_Kind::REMOVABLE,
        ItemKind::Network => Machine_Entry_Kind::NETWORK,
        ItemKind::Optical => Machine_Entry_Kind::OPTICAL,
        ItemKind::Home => Machine_Entry_Kind::HOME,
    });
    entry.size = item.size;
    entry.modified = item.modified;
    entry.set_hidden(item.hidden);
    entry.free = item.free;
    entry.total = item.total;
    entry.label = item.label.clone();
    entry
}

fn on_make_folder(req: &mut Viewer_MakeFolder, conn: &Connection, _actor: &Actor0) {
    let (id, parent, name) = (req.id, req.path.clone().unwrap_or_default(), req.name.clone().unwrap_or_default());
    let told = move |viewer: &Connection, result: Result<(), Refused>| {
        let mut made = Machine_MadeFolder::default();
        made.set_id(id);
        made.set_result(result.err().map(Refused::result).unwrap_or(Machine_Browsed_Result::OK));
        let _ = actor0::working::transmitter::send_machine_made_folder(made, viewer);
    };
    let Ok(who) = check(conn, &format!("make the folder {name} in {parent}")) else { return told(conn, Err(Refused::Off)) };
    let (job_parent, job_name) = (parent.clone(), name.clone());
    let (busy_who, busy_name, busy_parent) = (who.clone(), name.clone(), parent.clone());
    limited(
        conn,
        move |to| {
            filelog::refused(&busy_who, "📂", format!("asked to make the folder {busy_name} in {busy_parent}: refused - too many requests at once"));
            told(to, Err(Refused::Busy))
        },
        move |_, _| make_folder(&job_parent, &job_name, Style::HERE),
        move |to, got| {
            let got = got.unwrap_or(Err(Refused::Busy));
            match got {
                Ok(()) => filelog::event(&who, Act::Made, "📂", Tone::News, format!("made the folder {}", join_wire(&parent, &name))),
                Err(why) => filelog::refused(&who, "📂", format!("could not make the folder {name} in {parent}: {}", why.words())),
            }
            told(to, got);
        },
    );
}

fn on_fetch(req: &mut Viewer_FetchRequest, conn: &Connection, _actor: &Actor0) {
    let wire = req.path.clone().unwrap_or_default();
    let Ok(who) = check(conn, &format!("fetch {wire}")) else { return crate::files::send_kind(conn, FileTransfer_Error_Kind::PERMISSION_DENIED) };
    // a disk is no thing to fetch
    let fetchable = parse(&wire, Style::HERE).map(|parts| parts.len() > (Style::HERE == Style::Windows) as usize);
    if fetchable != Ok(true) {
        filelog::refused(&who, "📂", format!("asked to fetch {wire}: refused - {}", if fetchable.is_ok() { "a whole disk" } else { "no path of a file" }));
        return crate::files::send_kind(conn, FileTransfer_Error_Kind::PROTOCOL_ERROR);
    }
    let Some(viewer_conn) = crate::session::viewer(conn) else { return };
    filelog::event(&who, Act::Other, "📂", Tone::News, format!("fetches {wire}"));
    crate::files::send_fetch(viewer_conn, move || user(|| resolve(&wire, Style::HERE).map(|(path, _)| path)).map_err(Refused::io));
}

fn on_drop_into(req: &mut Viewer_DropInto, conn: &Connection, _actor: &Actor0) {
    let wire = req.path.clone().unwrap_or_default();
    let none = |to: &Connection| {
        let mut told = Machine_DropTarget::default();
        told.set_kind(Machine_DropTarget_Kind::NONE);
        told.label = None;
        actor0::working::transmitter::send_machine_drop_target(told, to);
    };
    let Ok(who) = check(conn, &format!("drop files into {wire}")) else { return none(conn) };
    let (job_wire, said_wire) = (wire.clone(), wire.clone());
    let (busy_who, busy_wire) = (who.clone(), wire.clone());
    limited(
        conn,
        move |to| {
            filelog::refused(&busy_who, "📂", format!("asked to drop files into {busy_wire}: refused - too many requests at once"));
            none(to)
        },
        move |to, late| {
            let folder = user(|| match resolve(&job_wire, Style::HERE)? {
                (path, Found::Folder) => Ok(path),
                _ => Err(Refused::NotAFolder),
            })?;
            // the time was up: the viewer is told it is refused, and no folder is chosen behind its back
            if late.load(Ordering::Acquire) {
                return Err(Refused::Busy);
            }
            crate::files::drop_into(to, folder);
            Ok(job_wire)
        },
        move |to, got| {
            let mut told = Machine_DropTarget::default();
            match got.unwrap_or(Err(Refused::Busy)) {
                Ok(wire) => {
                    filelog::event(&who, Act::Other, "📂", Tone::News, format!("chose {wire} for the files that follow"));
                    told.set_kind(Machine_DropTarget_Kind::FOLDER);
                    told.label = crate::files::label_of(wire.rsplit('/').find(|p| !p.is_empty()).unwrap_or(&wire)).or_else(|| Some(wire.clone()));
                }
                Err(why) => {
                    filelog::refused(&who, "📂", format!("asked to drop files into {said_wire}: refused - {}", why.words()));
                    told.set_kind(Machine_DropTarget_Kind::NONE);
                    told.label = None;
                }
            }
            actor0::working::transmitter::send_machine_drop_target(told, to);
        },
    );
}

// ── the requests of change ──

/// The viewers whose request of change is on its way, by the address of their connection: one at a time for each.
static CHANGING: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// The place of a request of change; given back when it is dropped.
struct Turn(usize);

impl Turn {
    /// None - the viewer has a request of change on its way.
    fn take(key: usize) -> Option<Turn> {
        let mut changing = CHANGING.lock().unwrap();
        if changing.contains(&key) {
            return None;
        }
        changing.push(key);
        Some(Turn(key))
    }
}

impl Drop for Turn {
    fn drop(&mut self) { CHANGING.lock().unwrap().retain(|k| *k != self.0); }
}

/// What a viewer asked to change.
enum Change {
    Rename { path: String, name: String },
    Transfer { paths: Vec<String>, to: String, copy: bool },
    Delete { paths: Vec<String> },
}

impl Change {
    fn items(&self) -> usize {
        match self {
            Change::Rename { .. } => 1,
            Change::Transfer { paths, .. } | Change::Delete { paths } => paths.len(),
        }
    }

    /// The words of the log for the start of the request.
    fn words(&self) -> String {
        match self {
            Change::Rename { path, name } => format!("rename {path} to {name}"),
            Change::Transfer { paths, to, copy } => format!("{} {} item(s) into {to}", if *copy { "copy" } else { "move" }, paths.len()),
            Change::Delete { paths } => format!("delete {} item(s) to the trash", paths.len()),
        }
    }
}

fn on_rename(req: &mut Viewer_RenameRequest, conn: &Connection, _actor: &Actor0) {
    let (Some(path), Some(name)) = (req.path.clone(), req.name.clone()) else { return start_bad(conn, req.id, "rename: no path or no name") };
    start_change(conn, req.id, Change::Rename { path, name });
}

fn on_move(req: &mut Viewer_MoveRequest, conn: &Connection, _actor: &Actor0) {
    let (Some(paths), Some(to)) = (req.paths.clone(), req.to.clone()) else { return start_bad(conn, req.id, "move: no path or no folder") };
    start_change(conn, req.id, Change::Transfer { paths, to, copy: req.copy() });
}

fn on_delete(req: &mut Viewer_DeleteRequest, conn: &Connection, _actor: &Actor0) {
    let Some(paths) = req.paths.clone() else { return start_bad(conn, req.id, "delete: no path") };
    start_change(conn, req.id, Change::Delete { paths });
}

/// A request that is no request: told `BAD_PATH`; and the log has it - after the permission, as every request.
fn start_bad(conn: &Connection, id: u32, what: &str) {
    let Ok(who) = check_modify(conn, what) else { return changed(conn, id, &Outcome { first: Some(Refused::Off), done: 0, failed: 0, failed_name: None }) };
    filelog::refused(&who, "📂", format!("asked to {what}: refused - {}", Refused::BadPath.words()));
    changed(conn, id, &Outcome { first: Some(Refused::BadPath), done: 0, failed: 0, failed_name: None });
}

/// The answer to a request of change: one for each request.
fn changed(conn: &Connection, id: u32, out: &Outcome) {
    let mut told = Machine_Changed::default();
    told.id = id;
    told.set_result(out.result());
    told.done = out.done;
    told.failed = out.failed;
    told.failed_name = out.failed_name.clone();
    if !actor0::working::transmitter::send_machine_changed(told, conn) {
        tsay!("📂", Quiet, BrowseChangeNotTaken);
    }
}

/// A request of change: refused when it is not let, else done on a thread of its own - never on the thread that receives - and answered once.
fn start_change(conn: &Connection, id: u32, change: Change) {
    let what = change.words();
    let Ok(who) = check_modify(conn, &what) else { return changed(conn, id, &Outcome { first: Some(Refused::Off), done: 0, failed: 0, failed_name: None }) };
    let items = change.items();
    if items == 0 || items > MAX_ITEMS {
        filelog::refused(&who, "📂", format!("asked to {what}: refused - {}", if items == 0 { "nothing is named" } else { "more than 256 items" }));
        return changed(conn, id, &Outcome { first: Some(Refused::BadPath), done: 0, failed: items.min(u32::MAX as usize) as u32, failed_name: None });
    }
    let Some(viewer) = crate::session::viewer(conn) else { return };
    let Some(turn) = Turn::take(key(conn)) else {
        filelog::refused(&who, "📂", format!("asked to {what}: refused - a change of this viewer is on its way"));
        return changed(conn, id, &Outcome { first: Some(Refused::Busy), done: 0, failed: items as u32, failed_name: None });
    };
    let spawned = std::thread::Builder::new().name("file change".into()).spawn(move || {
        let _turn = turn;
        let out = run_change(&who, &viewer, change, &crate::os::browse::trash);
        changed(&viewer, id, &out);
    });
    if spawned.is_err() {
        tsay!("📂", Bad, BrowseNoThread);
    }
}

/// The text of the log for one item that ended.
pub fn report_words(r: &Report) -> (Act, Tone, String) {
    let (done_verb, fail_verb) = match r.op {
        Op::Rename => ("renamed", "rename"),
        Op::Move => ("moved", "move"),
        Op::Copy => ("copied", "copy"),
        Op::Delete => ("moved to the trash:", "move to the trash:"),
    };
    let what = match &r.to {
        Some(to) if r.op != Op::Delete => format!("{} -> {to}", r.from),
        _ => r.from.clone(),
    };
    let size = match (r.folder, r.files, r.bytes) {
        (true, Some(files), Some(bytes)) => format!(" ( folder, {files} files, {bytes} bytes )"),
        (true, ..) => " ( folder )".to_string(),
        (false, _, Some(bytes)) => format!(" ( {bytes} bytes )"),
        _ => String::new(),
    };
    match r.result {
        Ok(()) => (
            match r.op {
                Op::Rename => Act::Renamed,
                Op::Move => Act::Moved,
                Op::Copy => Act::Copied,
                Op::Delete => Act::Deleted,
            },
            Tone::Good,
            format!("{done_verb} {what}{size}"),
        ),
        Err(why) => {
            let at = r.detail.as_ref().map(|d| format!(" at {d}")).unwrap_or_default();
            let tone = if matches!(why, Refused::Denied | Refused::Failed | Refused::TrashFailed) { Tone::Bad } else { Tone::Warn };
            (Act::Refused, tone, format!("could not {fail_verb} {what}{size}: {}{at}", why.words()))
        }
    }
}

/// The request done, as the user of the console; each item is told in the log as it ends, and the request itself at its start and its end.
fn run_change(who: &Who, viewer: &Arc<Connection>, change: Change, trash: &dyn Fn(&Path) -> std::io::Result<()>) -> Outcome {
    let started = Instant::now();
    // one item: its own line says it all
    if change.items() > 1 {
        filelog::event(who, Act::Other, "📂", Tone::News, format!("asks to {}", change.words()));
    }
    let guard = Guard::here();
    let weak = Arc::downgrade(viewer);
    let stop = move || started.elapsed() > CHANGE_LIMIT || weak.upgrade().is_none_or(|v| v.ext_connection().is_none());
    let reported = std::cell::Cell::new(0u32);
    let mut report = |r: &Report| {
        reported.set(reported.get() + 1);
        let (act, tone, text) = report_words(r);
        filelog::event(who, act, "📂", tone, text);
    };
    let items = change.items() as u32;
    let result = user(|| {
        let mut ctx = Ctx { style: Style::HERE, guard: &guard, trash, stop: &stop, report: &mut report };
        Ok(match &change {
            Change::Rename { path, name } => rename(&mut ctx, path, name),
            Change::Transfer { paths, to, copy } => transfer(&mut ctx, paths, to, *copy),
            Change::Delete { paths } => delete(&mut ctx, paths),
        })
    });
    // nobody to act as: all of it failed
    let out = result.unwrap_or_else(|why| Outcome { first: Some(why), done: 0, failed: items, failed_name: None });
    let words = match out.first {
        None => format!("the change is done: {} item(s)", out.done),
        Some(why) => format!("the change ended: {} done, {} failed - the first: {}{}", out.done, out.failed, out.failed_name.as_deref().unwrap_or("-"), format_args!(", {}", why.words())),
    };
    if items > 1 || reported.get() == 0 {
        filelog::note("📂", if out.first.is_none() { Tone::Good } else { Tone::Warn }, who.name(), format!("{words} ( {} s )", started.elapsed().as_secs()));
    }
    if started.elapsed() > CHANGE_LIMIT {
        filelog::note("📂", Tone::Warn, who.name(), "the change was given 10 minutes, and they are over".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// A folder of its own for a test, empty: under `BROWSE_TEST_DIR` when it is set, else the temp directory.
    fn scratch(name: &str) -> PathBuf {
        let base = std::env::var_os("BROWSE_TEST_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let folder = base.join(format!("browse-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A junction ( a symlink elsewhere ) `link` to `target`; false - none could be made here.
    fn link(link: &Path, target: &Path) -> bool {
        #[cfg(windows)]
        return std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(link.to_string_lossy().replace('/', "\\")).arg(target.to_string_lossy().replace('/', "\\")).output().map(|o| o.status.success()).unwrap_or(false);
        #[cfg(unix)]
        return std::os::unix::fs::symlink(target, link).is_ok();
    }

    fn unlink(link: &Path) {
        #[cfg(windows)]
        let _ = std::process::Command::new("cmd").args(["/C", "rmdir"]).arg(link.to_string_lossy().replace('/', "\\")).output();
        #[cfg(unix)]
        let _ = std::fs::remove_file(link);
    }

    /// Where a root is: a path of the wire for a folder of the system.
    fn wire_of(path: &Path) -> String { path.to_string_lossy().replace('\\', "/") }

    fn names(items: &[Item]) -> Vec<&str> { items.iter().map(|i| i.name.as_str()).collect() }

    fn never() -> bool { false }

    #[test]
    fn a_windows_path_is_taken_or_refused() {
        let w = Style::Windows;
        assert_eq!(parse("C:/", w).unwrap(), ["C:"]);
        assert_eq!(parse("c:/Users/x y/.hidden", w).unwrap(), ["c:", "Users", "x y", ".hidden"]);
        assert_eq!(parse("D:/a..b/c.d/ж", w).unwrap().len(), 4);
        for bad in [
            "", "C:", "C:x", "C", "/", "/C:/x", "//server/share/x", "\\\\server\\share", "C:\\x", "C:/x\\y", "C:/x/", "C:/x//y", "C://x", "C:/./x", "C:/x/..", "C:/../x",
            "C:/x/../../y", "1:/x", "CC:/x", "C:/a:b", "C:/x/y:stream", "C:/a?b", "C:/a*b", "C:/a<b", "C:/a>b", "C:/a\"b", "C:/a|b", "C:/con", "C:/x/NUL.txt", "C:/COM1", "C:/lpt9.x", "C:/COM\u{b9}", "C:/x/conout$.txt",
            "C:/trailing.", "C:/trailing ", "C:/x/ ", "C:/a\u{0}b", "C:/a\nb", "C:/tab\tx", "C:/del\u{7f}", "C:/c1\u{85}", "C:/ab\u{202e}gpj.exe", "C:/a\u{2066}b", "C:/a\u{200e}b", "C:/a\u{061c}b",
            "\\\\?\\C:\\x", "C:/\\\\?\\", "C:/x/\u{1}",
        ] {
            assert_eq!(parse(bad, w), Err(Refused::BadPath), "{bad:?}");
        }
        // lengths: a name of 255, not 256; 4096 characters in all, not 4097; 64 parts, not 65
        assert!(parse(&format!("C:/{}", "a".repeat(255)), w).is_ok());
        assert!(parse(&format!("C:/{}", "a".repeat(256)), w).is_err());
        assert!(parse(&format!("C:/{}", ["d"; 64].join("/")), w).is_ok());
        assert!(parse(&format!("C:/{}", ["d"; 65].join("/")), w).is_err());
        let exactly = "C:/".to_string() + &format!("{}/", "a".repeat(255)).repeat(15) + &"a".repeat(4096 - 3 - 256 * 15);
        assert_eq!(exactly.chars().count(), 4096);
        assert!(parse(&exactly, w).is_ok());
        assert!(parse(&format!("{exactly}b"), w).is_err());
        // characters, not bytes: a name of 255 letters of two bytes each is taken; many parts are too many
        assert!(parse(&format!("C:/{}", "ж".repeat(255)), w).is_ok());
        assert!(parse(&format!("C:/{}", "a/".repeat(2000) + "b"), w).is_err());
    }

    #[test]
    fn a_unix_path_is_taken_or_refused() {
        let u = Style::Unix;
        assert_eq!(parse("/", u).unwrap(), Vec::<&str>::new());
        assert_eq!(parse("/home/x/a:b", u).unwrap(), ["home", "x", "a:b"]);
        assert_eq!(parse("/a.b/con/trailing.", u).unwrap().len(), 3); // the names of Windows are names here
        for bad in ["", "home", "C:/x", "/home/", "/home//x", "/home/./x", "/home/..", "/../x", "/a\\b", "/a\u{0}b", "/a\u{202e}b", "//", "/x/\n"] {
            assert_eq!(parse(bad, u), Err(Refused::BadPath), "{bad:?}");
        }
        assert!(parse(&"/d".repeat(64), u).is_ok());
        assert!(parse(&"/d".repeat(65), u).is_err());
    }

    #[test]
    fn a_path_goes_to_the_system_as_it_is_read() {
        assert_eq!(native(&parse("C:/", Style::Windows).unwrap(), Style::Windows), PathBuf::from("C:\\"));
        assert_eq!(native(&parse("C:/a/b c", Style::Windows).unwrap(), Style::Windows), PathBuf::from("C:\\").join("a").join("b c"));
        assert_eq!(native(&parse("/", Style::Unix).unwrap(), Style::Unix), PathBuf::from("/"));
        assert_eq!(native(&parse("/a/b", Style::Unix).unwrap(), Style::Unix), PathBuf::from("/").join("a").join("b"));
    }

    /// Names that hide something are shown with a mark in its place - a path made of that mark names nothing; the long are cut.
    #[test]
    fn names_are_shown_clean() {
        assert_eq!(shown("photo.jpg"), "photo.jpg");
        assert_eq!(shown("ab\u{202e}gpj.exe"), "ab\u{FFFD}gpj.exe");
        assert_eq!(shown("a\u{0}b\nc\u{85}"), "a\u{FFFD}b\u{FFFD}c\u{FFFD}");
        assert_eq!(shown(&"x".repeat(300)).chars().count(), 255);
        assert_eq!(shown("ж").chars().count(), 1);
        assert!(parse(&format!("/{}", shown("ab\u{202e}gpj.exe")), Style::Unix).is_ok()); // a plain name: it is then not found, not opened
    }

    /// Long names make a shorter page - never an empty one - and the pages together are the listing, each from where the one before ended.
    #[test]
    fn a_page_of_long_names_is_cut_by_its_bytes() {
        let item = |name: String| Item { name, kind: ItemKind::File, dir: false, size: 0, modified: 0, hidden: false, free: 0, total: 0, label: None };
        let all: Vec<Item> = (0..2000).map(|i| item(format!("{i:04}{}", "n".repeat(250)))).collect();
        let (mut skip, mut parts) = (0, 0);
        loop {
            let part = page(Some("/x"), &all, skip);
            let bytes: usize = part.items.iter().map(|i| i.name.len()).sum();
            assert!(!part.items.is_empty() && part.items.len() < PAGE && bytes <= PAGE_BYTES, "{} entries, {bytes} bytes", part.items.len());
            assert_eq!(names(&part.items), names(&all[skip..skip + part.items.len()]));
            skip += part.items.len();
            parts += 1;
            if !part.more {
                break;
            }
        }
        assert_eq!(skip, 2000);
        assert!(parts > 4);
        // a name of its own more than the budget is still one entry
        let big = [item("x".repeat(PAGE_BYTES + 1)), item("y".into())];
        assert_eq!(page(None, &big, 0).items.len(), 1);
        assert!(page(None, &big, 0).more);
    }

    /// 1200 entries: 500, 500, 200 parts; folders first, then files, each in the order of its name without regard to case.
    #[test]
    fn a_folder_is_listed_in_pages() {
        let dir = scratch("pages");
        for i in 0..400 {
            std::fs::create_dir(dir.join(format!("dir{i:04}"))).unwrap();
        }
        for i in 0..800 {
            // upper and lower case mixed: the order is that of the names read without case
            std::fs::write(dir.join(if i % 2 == 0 { format!("File{i:04}.txt") } else { format!("file{i:04}.TXT") }), vec![0u8; i]).unwrap();
        }
        let all = list_dir(&dir, MAX_ENTRIES, &never).unwrap();
        assert_eq!(all.len(), 1200);
        assert!(all[..400].iter().all(|i| i.kind == ItemKind::Folder && i.dir && i.size == 0));
        assert!(all[400..].iter().all(|i| i.kind == ItemKind::File && !i.dir));
        let expect: Vec<String> = (0..400).map(|i| format!("dir{i:04}")).chain((0..800).map(|i| if i % 2 == 0 { format!("File{i:04}.txt") } else { format!("file{i:04}.TXT") })).collect();
        assert_eq!(names(&all), expect.iter().map(String::as_str).collect::<Vec<_>>());
        assert_eq!(all[400 + 5].size, 5);
        assert!(all[400].modified > 1_600_000_000_000);
        let wire = Some("/x");
        let first = page(wire, &all, 0);
        let second = page(wire, &all, 500);
        let third = page(wire, &all, 1000);
        assert_eq!((first.items.len(), first.more), (500, true));
        assert_eq!((second.items.len(), second.more), (500, true));
        assert_eq!((third.items.len(), third.more), (200, false));
        assert_eq!(names(&third.items), names(&all[1000..]));
        // a skip past the end: nothing, no more
        let past = page(wire, &all, 5000);
        assert_eq!((past.items.len(), past.more), (0, false));
        // exactly one page: no more
        assert!(!page(wire, &all[..500], 0).more && page(wire, &all[..501], 0).more);
        // the same again: the same order
        assert_eq!(list_dir(&dir, MAX_ENTRIES, &never).unwrap(), all);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The caps of a listing: more entries than the cap, or the time up, is `Busy` - the clock is a counter of the questions asked.
    #[test]
    fn a_listing_has_its_caps() {
        let dir = scratch("caps");
        for i in 0..600 {
            std::fs::write(dir.join(format!("f{i}")), "").unwrap();
        }
        assert_eq!(list_dir(&dir, 600, &never).unwrap().len(), 600);
        assert_eq!(list_dir(&dir, 599, &never), Err(Refused::Busy));
        // the time is up after the second look: 0 and 256 are looked at, 512 is not reached
        let asked = AtomicUsize::new(0);
        assert_eq!(list_dir(&dir, MAX_ENTRIES, &|| asked.fetch_add(1, Ordering::Relaxed) >= 1), Err(Refused::Busy));
        assert_eq!(asked.load(Ordering::Relaxed), 2);
        // the time up at once
        assert_eq!(list_dir(&dir, MAX_ENTRIES, &|| true), Err(Refused::Busy));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A junction is a LINK, listed and sorted with the folders, never entered; a path through it is refused, and so are Fetch, DropInto
    /// and MakeFolder through it.
    #[test]
    fn a_link_is_shown_and_never_entered() {
        let dir = scratch("links");
        let outside = scratch("links-outside");
        std::fs::write(outside.join("secret.txt"), "secret").unwrap();
        std::fs::create_dir(dir.join("Real")).unwrap();
        std::fs::write(dir.join("Real").join("a.txt"), "a").unwrap();
        std::fs::write(dir.join("plain.txt"), "p").unwrap();
        let junction = dir.join("Link");
        if !link(&junction, &outside) {
            println!("no link could be made here: skipped");
            return;
        }
        let items = list_dir(&dir, MAX_ENTRIES, &never).unwrap();
        assert_eq!(names(&items), ["Link", "Real", "plain.txt"]); // a link to a folder sorts among the folders
        assert_eq!((items[0].kind, items[0].dir, items[0].size), (ItemKind::Link, true, 0));
        let base = wire_of(&dir);
        let style = Style::HERE;
        // the folders around it are found
        assert_eq!(resolve(&format!("{base}/Real"), style).unwrap().1, Found::Folder);
        assert_eq!(resolve(&format!("{base}/plain.txt"), style).unwrap().1, Found::File);
        // the link at the end: not a folder to enter - for a listing, Fetch and DropInto alike; in the middle: no path
        assert_eq!(resolve(&format!("{base}/Link"), style), Err(Refused::NotAFolder));
        assert_eq!(resolve(&format!("{base}/Link/secret.txt"), style), Err(Refused::BadPath));
        assert_eq!(resolve(&format!("{base}/Link/sub/x"), style), Err(Refused::BadPath));
        assert_eq!(listing(1, Some(&format!("{base}/Link")), 0, &never, Instant::now()), Err(Refused::NotAFolder));
        assert_eq!(listing(1, Some(&format!("{base}/Link/secret.txt")), 0, &never, Instant::now()), Err(Refused::BadPath));
        // MakeFolder in it or through it: nothing is made outside
        assert_eq!(make_folder(&format!("{base}/Link"), "new", style), Err(Refused::NotAFolder));
        assert_eq!(make_folder(&format!("{base}/Link/x"), "new", style), Err(Refused::BadPath));
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 1);
        // a link made into a part of a path that was a folder a moment ago
        std::fs::create_dir(dir.join("Later")).unwrap();
        assert!(resolve(&format!("{base}/Later"), style).is_ok());
        std::fs::remove_dir(dir.join("Later")).unwrap();
        assert!(link(&dir.join("Later"), &outside));
        assert_eq!(resolve(&format!("{base}/Later/secret.txt"), style), Err(Refused::BadPath));
        // what Fetch would walk: the files of the folder, the link skipped - and the outside files not met
        unlink(&dir.join("Later"));
        let walked = crate::files::walk(&[dir.clone()]);
        let walked: Vec<String> = walked.into_iter().map(|(_, name, _)| name).collect();
        assert!(walked.iter().all(|n| !n.contains("secret")), "{walked:?}");
        assert!(walked.iter().any(|n| n.ends_with("Real/a.txt")));
        unlink(&junction);
        assert!(outside.join("secret.txt").exists()); // removing the link did not touch the folder it led to
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
    }

    /// The link of the system is told from the others by what it is: root's, at the first place of the path, `/var` `/tmp` `/etc`, and
    /// leading to `/private/...`.
    #[test]
    fn a_link_of_the_system_is_told_by_what_it_is() {
        let private = |name: &str| Path::new("/private").join(name);
        for name in ["var", "tmp", "etc"] {
            assert!(is_system_link(0, name, 0, &private(name)), "{name}");
        }
        // below the root, not root's, not to /private, not one of the three, not the real folder of another name
        assert!(!is_system_link(1, "var", 0, &private("var")));
        assert!(!is_system_link(0, "var", 501, &private("var")));
        assert!(!is_system_link(0, "var", 0, Path::new("/Users/anna/var")));
        assert!(!is_system_link(0, "var", 0, &private("tmp")));
        assert!(!is_system_link(0, "Users", 0, &private("Users")));
        assert!(!is_system_link(0, "home", 0, Path::new("/private/home/x")));
        // this machine: a link made here by the user is none, whatever its name
        let dir = scratch("system-link-here");
        let (made, plain) = (dir.join("var"), dir.join("real"));
        std::fs::create_dir(&plain).unwrap();
        if link(&made, &plain) {
            assert!(!system_link(0, &made, &std::fs::symlink_metadata(&made).unwrap()));
            assert!(!system_link(3, &made, &std::fs::symlink_metadata(&made).unwrap()));
            unlink(&made);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Makes a link of the system as macOS has it, on a machine that has none: `holder/sys` leads to the folder `real`, and the test
    /// asks for `holder/sys/...` as the page asks for `/var/folders/...`, which is really `/private/var/folders/...`. `None` - no link
    /// can be made here ( see `link` ).
    fn system_link_to(name: &str) -> Option<(PathBuf, PathBuf, PathBuf)> {
        let real = scratch(&format!("{name}-real"));
        let holder = scratch(&format!("{name}-holder"));
        let made = holder.join("sys");
        if !link(&made, &real) {
            println!("no link could be made here: skipped");
            return None;
        }
        for path in trusted_forms(&made) {
            TRUSTED.lock().unwrap().push(path);
        }
        Some((real, holder, made))
    }

    /// The paths a link of a test is met under. On the Mac the folder of the test is below `/var`, a link of the system: `walk` goes on
    /// from the real folder, `/private/var/...`, and meets the link of the test under that name - not under the one it was made by.
    fn trusted_forms(made: &Path) -> Vec<PathBuf> {
        let mut forms = vec![native(&parse(&wire_of(made), Style::HERE).unwrap(), Style::HERE)];
        if let (Some(parent), Some(name)) = (made.parent(), made.file_name()) {
            if let Ok(parent) = std::fs::canonicalize(parent) {
                forms.push(parent.join(name));
            }
        }
        forms
    }

    fn distrust(made: &Path) {
        let forms = trusted_forms(made);
        TRUSTED.lock().unwrap().retain(|t| !forms.contains(t));
    }

    fn end_system_link(real: &Path, holder: &Path, made: &Path) {
        distrust(made);
        unlink(made);
        let _ = std::fs::remove_dir_all(real);
        let _ = std::fs::remove_dir_all(holder);
    }

    /// What failed on the Mac: the folder of a test is `/var/folders/...`, `/var` is a link of the system, and every path below it was a
    /// path through a link - `BadPath`. A path below a link of the system is found, listed, and changed; a link planted below it is
    /// still a link, and so is a link of the same place that the system did not make.
    #[test]
    fn a_path_below_a_link_of_the_system_is_found_and_a_link_planted_is_not() {
        let Some((real, holder, made)) = system_link_to("sys-link") else { return };
        let outside = scratch("sys-link-outside");
        std::fs::write(outside.join("secret.txt"), "secret").unwrap();
        std::fs::create_dir_all(real.join("work/Real/deep")).unwrap();
        std::fs::write(real.join("work/Real/a.txt"), "a").unwrap();
        std::fs::write(real.join("work/plain.txt"), "p").unwrap();
        let base = format!("{}/work", wire_of(&made));
        let style = Style::HERE;
        // found: the folder, the file, a part below the link of the system - and the path is the real one
        let (path, found) = resolve(&base, style).unwrap();
        assert_eq!(found, Found::Folder);
        assert_eq!(std::fs::canonicalize(&path).unwrap(), std::fs::canonicalize(real.join("work")).unwrap());
        assert_eq!(resolve(&format!("{base}/Real/deep"), style).unwrap().1, Found::Folder);
        assert_eq!(resolve(&format!("{base}/plain.txt"), style).unwrap().1, Found::File);
        assert_eq!(resolve(&format!("{base}/plain.txt/x"), style), Err(Refused::NotAFolder));
        assert_eq!(resolve(&format!("{base}/nothing"), style), Err(Refused::NotFound));
        // the link of the system itself is a folder: it is shown as one, and entered
        assert_eq!(resolve(&wire_of(&made), style).unwrap().1, Found::Folder);
        let up = list_dir(&holder, MAX_ENTRIES, &never).unwrap();
        assert_eq!((names(&up), up[0].kind, up[0].dir), (vec!["sys"], ItemKind::Folder, true));
        // listed, as the page asks
        let got = listing(51, Some(&base), 0, &never, Instant::now()).unwrap();
        assert_eq!((got.path.as_deref(), names(&got.items)), (Some(base.as_str()), vec!["Real", "plain.txt"]));
        assert_eq!(listing(51, Some(&format!("{base}/Real")), 0, &never, Instant::now()).map(|l| l.items.len()), Ok(2));
        assert_eq!(listing(51, Some(&format!("{base}/plain.txt")), 0, &never, Instant::now()), Err(Refused::NotAFolder));
        assert_eq!(listing(51, Some(&format!("{base}/nothing")), 0, &never, Instant::now()), Err(Refused::NotFound));
        // made in, and Fetch and DropInto find it
        assert_eq!(make_folder(&base, "New", style), Ok(()));
        assert!(real.join("work/New").is_dir());
        assert_eq!(make_folder(&base, "New", style), Err(Refused::Exists));
        // changed: rename, copy, move, delete - each is a real change of the real folder
        let g = open_guard();
        let trash = FakeTrash::new("sys-link-trash");
        let take = |p: &Path| trash.take(p);
        let (out, _) = run(&g, &take, &|| false, |ctx| rename(ctx, &format!("{base}/plain.txt"), "renamed.txt"));
        assert_eq!((out.first, out.done), (None, 1));
        assert!(real.join("work/renamed.txt").is_file() && !real.join("work/plain.txt").exists());
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/renamed.txt")], &format!("{base}/Real"), true));
        assert_eq!((out.first, out.done), (None, 1));
        assert!(real.join("work/Real/renamed.txt").is_file() && real.join("work/renamed.txt").is_file());
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/renamed.txt")], &format!("{base}/New"), false));
        assert_eq!((out.first, out.done), (None, 1));
        assert!(real.join("work/New/renamed.txt").is_file() && !real.join("work/renamed.txt").exists());
        // into its own folder: nothing to do - the folder is the same one by the path of the link and by the real path
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/New/renamed.txt")], &format!("{base}/New"), false));
        assert_eq!((out.first, out.done), (None, 1));
        // into itself: refused as it is on a plain path
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/Real")], &format!("{base}/Real/deep"), false));
        assert_eq!(out.first, Some(Refused::BadPath));
        let (out, _) = run(&g, &take, &|| false, |ctx| delete(ctx, &[format!("{base}/New/renamed.txt")]));
        assert_eq!((out.first, out.done), (None, 1));
        assert_eq!(trash.taken.lock().unwrap().len(), 1);
        assert!(!real.join("work/New/renamed.txt").exists());
        // the rules of the guard hold below the link, by the path as asked and by the real one
        let kept = vec![format!("{base}/Real")];
        #[cfg(windows)]
        let guard = Guard::windows(&|_| None, None, &kept, None);
        #[cfg(not(windows))]
        let guard = Guard::unix(Unix::Linux, None, &kept);
        let (out, _) = run(&guard, &take, &|| false, |ctx| delete(ctx, &[format!("{base}/Real")]));
        assert_eq!(out.first, Some(Refused::Protected));
        assert!(real.join("work/Real/a.txt").exists());
        // a link planted below the link of the system is a link: not entered, not changed through
        if link(&real.join("work/Planted"), &outside) {
            assert_eq!(resolve(&format!("{base}/Planted"), style), Err(Refused::NotAFolder));
            assert_eq!(resolve(&format!("{base}/Planted/secret.txt"), style), Err(Refused::BadPath));
            assert_eq!(listing(51, Some(&format!("{base}/Planted")), 0, &never, Instant::now()), Err(Refused::NotAFolder));
            assert_eq!(listing(51, Some(&format!("{base}/Planted/secret.txt")), 0, &never, Instant::now()), Err(Refused::BadPath));
            assert_eq!(make_folder(&format!("{base}/Planted"), "x", style), Err(Refused::NotAFolder));
            assert_eq!(make_folder(&format!("{base}/Planted/x"), "y", style), Err(Refused::BadPath));
            let shown = list_dir(&real.join("work"), MAX_ENTRIES, &never).unwrap();
            assert_eq!(shown.iter().find(|i| i.name == "Planted").map(|i| i.kind), Some(ItemKind::Link));
            let (out, _) = run(&g, &take, &|| false, |ctx| delete(ctx, &[format!("{base}/Planted/secret.txt")]));
            assert_eq!(out.first, Some(Refused::BadPath));
            let (out, _) = run(&g, &take, &|| false, |ctx| rename(ctx, &format!("{base}/Planted/secret.txt"), "x"));
            assert_eq!(out.first, Some(Refused::BadPath));
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/Planted/secret.txt")], &format!("{base}/Real"), true));
            assert_eq!(out.first, Some(Refused::BadPath));
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[format!("{base}/Real/a.txt")], &format!("{base}/Planted"), true));
            assert_eq!(out.first, Some(Refused::NotAFolder));
            assert_eq!(tree_of(&outside), ["secret.txt"]);
            unlink(&real.join("work/Planted"));
        }
        // a second link of the same place, which no system made: it is a link
        let other = holder.join("other");
        if link(&other, &real) {
            let other_base = format!("{}/work", wire_of(&other));
            assert_eq!(resolve(&other_base, style), Err(Refused::BadPath));
            assert_eq!(resolve(&wire_of(&other), style), Err(Refused::NotAFolder));
            assert_eq!(listing(51, Some(&other_base), 0, &never, Instant::now()), Err(Refused::BadPath));
            assert_eq!(make_folder(&other_base, "x", style), Err(Refused::BadPath));
            let up = list_dir(&holder, MAX_ENTRIES, &never).unwrap();
            assert_eq!(up.iter().find(|i| i.name == "other").map(|i| i.kind), Some(ItemKind::Link));
            unlink(&other);
        }
        assert!(outside.join("secret.txt").exists());
        // and when the link is no link of the system, the same path is refused
        distrust(&made);
        assert_eq!(resolve(&base, style), Err(Refused::BadPath));
        assert_eq!(resolve(&wire_of(&made), style), Err(Refused::NotAFolder));
        end_system_link(&real, &holder, &made);
        let _ = std::fs::remove_dir_all(&outside);
        let _ = std::fs::remove_dir_all(&trash.dir);
    }

    #[test]
    fn what_is_not_there_or_no_folder() {
        let dir = scratch("kinds");
        std::fs::write(dir.join("file.txt"), "x").unwrap();
        let base = wire_of(&dir);
        let at = |tail: &str| listing(2, Some(&format!("{base}{tail}")), 0, &never, Instant::now());
        assert!(at("").is_ok());
        assert_eq!(at("/nothing"), Err(Refused::NotFound));
        assert_eq!(at("/file.txt"), Err(Refused::NotAFolder));
        assert_eq!(at("/file.txt/inside"), Err(Refused::NotAFolder));
        assert_eq!(at("/nothing/deeper"), Err(Refused::NotFound));
        assert_eq!(at("/../x"), Err(Refused::BadPath));
        assert_eq!(listing(2, Some("relative/path"), 0, &never, Instant::now()), Err(Refused::BadPath));
        // the path comes back as it was asked
        assert_eq!(at("").unwrap().path.as_deref(), Some(base.as_str()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_is_made_by_its_rules() {
        let dir = scratch("make");
        std::fs::write(dir.join("file.txt"), "x").unwrap();
        let base = wire_of(&dir);
        let style = Style::HERE;
        assert_eq!(make_folder(&base, "New folder", style), Ok(()));
        assert!(dir.join("New folder").is_dir());
        assert_eq!(make_folder(&base, "New folder", style), Err(Refused::Exists));
        assert_eq!(make_folder(&base, "file.txt", style), Err(Refused::Exists));
        assert_eq!(make_folder(&format!("{base}/New folder"), "inside", style), Ok(()));
        assert_eq!(make_folder(&format!("{base}/file.txt"), "x", style), Err(Refused::NotAFolder));
        assert_eq!(make_folder(&format!("{base}/nothing"), "x", style), Err(Refused::NotFound));
        for bad in ["", ".", "..", "a/b", "a\\b", "../up", "x\u{202e}y", "a\u{0}b", &"n".repeat(256), "C:\\x"] {
            assert_eq!(make_folder(&base, bad, style), Err(Refused::BadPath), "{bad:?}");
        }
        if cfg!(windows) {
            for bad in ["con", "NUL.txt", "a:b", "a?b", "a*b", "a<b", "a>b", "a\"b", "a|b", "dot.", "space "] {
                assert_eq!(make_folder(&base, bad, style), Err(Refused::BadPath), "{bad:?}");
            }
        }
        assert_eq!(make_folder("relative", "x", style), Err(Refused::BadPath));
        assert_eq!(make_folder(&base, &"n".repeat(255), style), Ok(()));
        let found: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert!(found.iter().all(|n| !n.contains(['/', '\\'])) && found.len() == 3, "{found:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The names the system gives that the wire does not take: shown with the mark, and not found by that name.
    #[cfg(unix)]
    #[test]
    fn a_name_that_hides_is_not_reachable() {
        let dir = scratch("hides");
        std::fs::write(dir.join("ab\u{202e}gpj.exe"), "x").unwrap();
        let items = list_dir(&dir, MAX_ENTRIES, &never).unwrap();
        assert_eq!(names(&items), ["ab\u{FFFD}gpj.exe"]);
        assert_eq!(resolve(&format!("{}/{}", wire_of(&dir), items[0].name), Style::HERE), Err(Refused::NotFound));
        assert_eq!(resolve(&format!("{}/ab\u{202e}gpj.exe", wire_of(&dir)), Style::HERE), Err(Refused::BadPath));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The next parts of a long folder come from the listing kept: the same order, for the same viewer and path, for ten seconds -
    /// on a clock that is given. Another viewer, another path, or a later time: the folder is read again.
    #[test]
    fn the_next_parts_come_from_the_listing_kept() {
        let dir = scratch("kept");
        for i in 0..1200 {
            std::fs::write(dir.join(format!("f{i:04}")), "").unwrap();
        }
        let wire = wire_of(&dir);
        let t0 = Instant::now();
        let first = listing(31, Some(&wire), 0, &never, t0).unwrap();
        assert!(first.more && first.items.len() == 500);
        // a file appears: the parts after the first still come from the same listing
        std::fs::write(dir.join("f0000-new"), "").unwrap();
        let second = listing(31, Some(&wire), 500, &never, t0 + Duration::from_secs(9)).unwrap();
        assert_eq!(names(&second.items)[0], "f0500");
        assert_eq!(second.items.len(), 500);
        // after ten seconds, or for another viewer: read again - the new file is in
        let later = listing(31, Some(&wire), 500, &never, t0 + Duration::from_secs(11)).unwrap();
        assert_eq!(names(&later.items)[0], "f0499");
        let other = listing(32, Some(&wire), 500, &never, t0 + Duration::from_secs(1)).unwrap();
        assert_eq!(names(&other.items)[0], "f0499");
        // a folder of one page is not kept; a viewer that leaves loses its listing
        let small = scratch("kept-small");
        std::fs::write(small.join("a"), "").unwrap();
        listing(33, Some(&wire_of(&small)), 0, &never, t0).unwrap();
        assert!(LISTED.lock().unwrap().get(33, &wire_of(&small), t0).is_none());
        listing(34, Some(&wire), 0, &never, t0).unwrap();
        assert!(LISTED.lock().unwrap().get(34, &wire, t0).is_some());
        LISTED.lock().unwrap().forget(34);
        assert!(LISTED.lock().unwrap().get(34, &wire, t0).is_none());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&small);
    }

    /// A request is answered within the limit, or told it is late: the clock is a short one given to it; the job sees the flag and ends.
    #[test]
    fn a_request_is_late_after_its_limit() {
        let (tx, rx) = mpsc::channel();
        // in time
        let t = tx.clone();
        run_limited(Duration::from_secs(5), (), |late| (late.load(Ordering::Acquire), 7u32), move |got| t.send(("in time", got)).unwrap());
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), ("in time", Some((false, 7))));
        // too slow: the answer says none, and the job is told - and ends at once, as `list_dir` does at its next look
        let seen = Arc::new(AtomicBool::new(false));
        let (seen_job, t) = (seen.clone(), tx.clone());
        run_limited(
            Duration::from_millis(50),
            (),
            move |late| {
                let started = Instant::now();
                while !late.load(Ordering::Acquire) && started.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(2));
                }
                seen_job.store(late.load(Ordering::Acquire), Ordering::Release);
                1u8
            },
            move |got| t.send(("late", got.map(|n| (false, n as u32)))).unwrap(),
        );
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), ("late", None));
        let waited = Instant::now();
        while !seen.load(Ordering::Acquire) && waited.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(seen.load(Ordering::Acquire));
        // the place is kept by the work until it ends: `keep` is dropped after the job
        let key = 0xB0B0_0100;
        let slot = Slot::take(key).unwrap();
        let t = tx.clone();
        run_limited(Duration::from_millis(20), slot, |_| std::thread::sleep(Duration::from_millis(200)), move |got| t.send(("kept", got.map(|_| (false, 0)))).unwrap());
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), ("kept", None));
        assert!(SLOTS.lock().unwrap().iter().any(|(k, _)| *k == key)); // answered busy already, the place is still taken
        let waited = Instant::now();
        while SLOTS.lock().unwrap().iter().any(|(k, _)| *k == key) && waited.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!SLOTS.lock().unwrap().iter().any(|(k, _)| *k == key));
    }

    /// All the viewers together have a number of places: the next one is refused, whoever asks - until one ends.
    #[test]
    fn the_requests_of_all_viewers_are_counted() {
        let mut slots = Vec::new();
        let all = 10;
        let took: Vec<bool> = (0..12).map(|i| admit(&mut slots, i / IN_FLIGHT as usize, all)).collect();
        assert_eq!(took.iter().filter(|t| **t).count(), 10);
        assert!(took[..10].iter().all(|t| *t) && !took[10] && !took[11]);
        assert!(!admit(&mut slots, 99, all));
        slots[0].1 -= 1; // one ends
        assert!(admit(&mut slots, 99, all));
        assert!(!admit(&mut slots, 98, all));
    }

    /// The first 4 requests of a viewer take a place, the 5th is refused - until one ends; the others do not count.
    #[test]
    fn eight_requests_in_flight() {
        let key = 0xB0B0_0001;
        let mut taken: Vec<Slot> = (0..IN_FLIGHT).map(|_| Slot::take(key).expect("a place")).collect();
        assert!(Slot::take(key).is_none());
        assert!(Slot::take(key + 1).is_some()); // another viewer
        taken.pop();
        let again = Slot::take(key);
        assert!(again.is_some() && Slot::take(key).is_none());
        drop(again);
        drop(taken);
        assert!(!SLOTS.lock().unwrap().iter().any(|(k, _)| *k == key)); // all given back
    }

    /// The file panel is for a viewer that controls, when the owner lets it and files are let: each refusal is told with its reason.
    #[test]
    fn the_permission() {
        use crate::session::Allowed;
        let on = Allowed::ALL.but_also("browse").unwrap();
        assert_eq!(refusal(true, &on), None);
        // off, as it is by default
        assert!(refusal(true, &Allowed::ALL).unwrap().contains("--allow browse"));
        assert!(refusal(true, &Allowed::but("files").unwrap().but_also("browse").unwrap()).unwrap().contains("--deny files"));
        assert!(refusal(false, &on).unwrap().contains("control"));
        // all three wrong: the first reason
        assert!(refusal(false, &Allowed::but("files").unwrap()).unwrap().contains("--allow browse"));
        // the answers the page gets
        assert_eq!(Refused::Off.result(), Machine_Browsed_Result::OFF);
        assert_eq!(Refused::Busy.result(), Machine_Browsed_Result::BUSY);
        assert_eq!(Refused::BadPath.result(), Machine_Browsed_Result::BAD_PATH);
        assert_eq!(Refused::Exists.result(), Machine_Browsed_Result::EXISTS);
    }

    /// The roots as entries: the whole path in the name, the kinds, the room; a label that hides something is cleaned.
    #[test]
    fn the_roots_are_entries() {
        let items = roots_items(vec![
            Root { path: "C:/Users/x/Desktop".into(), label: "Desktop".into(), kind: RootKind::Home, free: 0, total: 0 },
            Root { path: "C:/".into(), label: "Sys\u{202e}tem".into(), kind: RootKind::Disk, free: 5, total: u64::MAX },
            Root { path: "E:/".into(), label: String::new(), kind: RootKind::Removable, free: 0, total: 0 },
            Root { path: format!("C:/{}", "x".repeat(300)), label: "too long".into(), kind: RootKind::Home, free: 0, total: 0 },
        ]);
        assert_eq!(names(&items), ["C:/Users/x/Desktop", "C:/", "E:/"]);
        assert_eq!((items[0].kind, items[1].kind, items[2].kind), (ItemKind::Home, ItemKind::Drive, ItemKind::Removable));
        assert_eq!((items[1].free, items[1].total), (5, MAX_JS));
        assert_eq!(items[1].label.as_deref(), Some("System"));
        assert_eq!(items[2].label, None);
        assert!(items.iter().all(|i| i.dir && parse(&i.name, Style::Windows).is_ok()));
    }

    /// The roots of this machine, as the system tells them: the disks, as paths the wire takes.
    #[cfg(windows)]
    #[test]
    fn the_roots_of_this_machine() {
        let roots = crate::os::browse::roots();
        println!("{roots:#?}");
        assert!(roots.iter().any(|r| r.kind == RootKind::Disk && r.path.ends_with(":/") && r.total > 0), "{roots:?}");
        assert!(roots.iter().all(|r| parse(&r.path, Style::Windows).is_ok()), "{roots:?}");
        let home = roots.iter().filter(|r| r.kind == RootKind::Home).count();
        assert!(home >= 1, "{roots:?}");
        let listed = listing(40, None, 0, &never, Instant::now()).unwrap();
        assert!(listed.path.is_none() && !listed.more && !listed.items.is_empty());
    }

    /// A folder asked for by its path as the page asks, on the real file system: the system folders of Windows are found too.
    #[cfg(windows)]
    #[test]
    fn a_system_folder_is_listed() {
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let wire = wire_of(Path::new(&windows));
        let got = listing(41, Some(&wire), 0, &never, Instant::now()).unwrap();
        assert_eq!(got.path.as_deref(), Some(wire.as_str()));
        assert!(got.items.iter().any(|i| i.name.eq_ignore_ascii_case("System32") && i.kind == ItemKind::Folder));
        assert_eq!(listing(41, Some("C:/"), 0, &never, Instant::now()).unwrap().path.as_deref(), Some("C:/"));
        assert_eq!(listing(41, Some("Z:/nothing"), 0, &never, Instant::now()), Err(Refused::NotFound));
        // the old names of the user profile are junctions: shown as links
        let profile = std::env::var("USERPROFILE").unwrap();
        let got = listing(41, Some(&wire_of(Path::new(&profile))), 0, &never, Instant::now()).unwrap();
        if let Some(old) = got.items.iter().find(|i| i.name == "Application Data") {
            assert_eq!(old.kind, ItemKind::Link);
        }
    }

    // ── the change of files ──

    use std::sync::atomic::AtomicU32;

    /// A guard of this system with nothing of the machine in it: a folder of a test is kept by none.
    fn open_guard() -> Guard {
        #[cfg(windows)]
        return Guard::windows(&|_| None, None, &[], None);
        #[cfg(not(windows))]
        return Guard::unix(Unix::Linux, None, &[]);
    }

    /// A trash that is no trash of the system: the item goes into a folder of the test. What it took is kept.
    struct FakeTrash {
        dir:   PathBuf,
        taken: Mutex<Vec<PathBuf>>,
        n:     AtomicU32,
    }

    impl FakeTrash {
        fn new(name: &str) -> Self { FakeTrash { dir: scratch(name), taken: Mutex::new(Vec::new()), n: AtomicU32::new(0) } }

        fn take(&self, path: &Path) -> std::io::Result<()> {
            let n = self.n.fetch_add(1, Ordering::Relaxed);
            let into = self.dir.join(format!("{n}-{}", path.file_name().unwrap().to_string_lossy()));
            std::fs::rename(path, &into)?;
            self.taken.lock().unwrap().push(into);
            Ok(())
        }
    }

    /// `f` with a context that has `trash` and `stop`; the reports of the items come back too.
    fn run<R>(guard: &Guard, trash: &dyn Fn(&Path) -> std::io::Result<()>, stop: &dyn Fn() -> bool, f: impl FnOnce(&mut Ctx) -> R) -> (R, Vec<Report>) {
        let mut reports = Vec::new();
        let mut note = |r: &Report| reports.push(r.clone());
        let out = {
            let mut ctx = Ctx { style: Style::HERE, guard, trash, stop, report: &mut note };
            f(&mut ctx)
        };
        (out, reports)
    }

    fn no_trash(_: &Path) -> std::io::Result<()> { panic!("the trash must not be asked") }

    fn w(dir: &Path, tail: &str) -> String { format!("{}/{tail}", wire_of(dir)) }

    fn tree_of(path: &Path) -> Vec<String> {
        let mut all = Vec::new();
        let mut todo = vec![path.to_path_buf()];
        while let Some(p) = todo.pop() {
            for e in std::fs::read_dir(&p).unwrap().flatten() {
                all.push(e.path().strip_prefix(path).unwrap().to_string_lossy().replace('\\', "/"));
                if e.path().is_dir() {
                    todo.push(e.path());
                }
            }
        }
        all.sort();
        all
    }

    /// The paths that are never changed, on Windows: the roots, the system, the programs, the users, the profile itself, this program; the
    /// folders of the user under it are free. The case does not matter; a folder that holds one that is kept is kept.
    #[test]
    fn the_protected_list_of_windows() {
        let env = |k: &str| match k {
            "SystemDrive" => Some("C:".to_string()),
            "SystemRoot" => Some(r"C:\Windows".to_string()),
            "ProgramFiles" => Some(r"C:\Program Files".to_string()),
            "ProgramFiles(x86)" => Some(r"C:\Program Files (x86)".to_string()),
            "ProgramData" => Some(r"C:\ProgramData".to_string()),
            _ => None,
        };
        let program = ["D:/tools/rd/adhoc-remotedesk.exe", "D:/tools/rd", "D:/tools/rd/host.key", "D:/tools/rd/adhoc-remotedesk.settings"].map(String::from);
        let g = Guard::windows(&env, Some("C:/Users/anna"), &program, Some("C:/ProgramData/AdHoc RemoteDesk"));
        let w = Style::Windows;
        let p = |wire: &str| g.forbids(&parse(wire, w).unwrap());
        let into = |wire: &str| g.forbids_into(&parse(wire, w).unwrap());
        for kept in [
            "C:/", "D:/", "Z:/", "C:/Windows", "c:/windows", "C:/WINDOWS/System32", "C:/Windows/System32/drivers/etc/hosts", "C:/Program Files", "C:/Program Files/Git/bin",
            "C:/Program Files (x86)", "c:/program files (x86)/x", "C:/ProgramData", "C:/Users", "C:/Users/anna", "c:/users/ANNA", "C:/$Recycle.Bin", "C:/$recycle.bin/S-1-5/x",
            "D:/$Recycle.Bin", "D:/System Volume Information", "d:/system volume information/x", "C:/System Volume Information", "C:/pagefile.sys", "C:/hiberfil.sys", "C:/Recovery",
            "C:/ProgramData/AdHoc RemoteDesk", "C:/ProgramData/AdHoc RemoteDesk/received/x", "D:/tools/rd/adhoc-remotedesk.exe", "D:/tools/rd", "D:/tools/rd/host.key",
            "D:/tools/rd/adhoc-remotedesk.settings",
            // holds a path that is kept
            "D:/tools",
        ] {
            assert!(p(kept).is_some(), "{kept} must be kept");
        }
        for free in [
            "C:/Users/anna/Documents", "C:/Users/anna/Desktop/a.txt", "C:/Users/bob", "C:/ProgramData/Other", "C:/ProgramData/Other/x", "C:/Windows.old", "C:/Windowsx", "C:/Program Files2",
            "D:/data", "D:/data/Windows", "D:/tools/other", "D:/tools/rd2", "C:/temp", "E:/projects/host2/a.txt",
        ] {
            assert!(p(free).is_none(), "{free} may be changed: {:?}", p(free));
        }
        // INTO: not the trees of the system; the folder of the user, the users, the roots, ProgramData itself are folders that take files
        for no in ["C:/Windows", "C:/Windows/System32", "C:/Program Files/x", "C:/$Recycle.Bin", "D:/System Volume Information", "C:/ProgramData/AdHoc RemoteDesk/received"] {
            assert!(into(no).is_some(), "into {no}");
        }
        for yes in ["C:/", "D:/", "C:/Users", "C:/Users/anna", "C:/Users/anna/Documents", "C:/ProgramData", "C:/ProgramData/Other", "D:/tools/rd", "D:/data"] {
            assert!(into(yes).is_none(), "into {yes}");
        }
        // the roots have a reason of their own; no profile known: the variable is read
        assert_eq!(p("C:/"), Some("the root of a disk"));
        let g2 = Guard::windows(&|k| (k == "USERPROFILE").then(|| r"D:\Profiles\bob".to_string()), None, &[], None);
        assert!(g2.forbids(&parse("D:/Profiles/bob", w).unwrap()).is_some() && g2.forbids(&parse("D:/Profiles", w).unwrap()).is_some());
        assert!(g2.forbids(&parse("D:/Profiles/bob/Desktop", w).unwrap()).is_none());
        // no variables at all: C: and the usual names
        assert!(g2.forbids(&parse("C:/Windows/x", w).unwrap()).is_some() && g2.forbids(&parse("C:/Program Files (x86)", w).unwrap()).is_some());
    }

    #[test]
    fn the_protected_list_of_the_others() {
        let u = Style::Unix;
        for (kind, home) in [(Unix::Linux, "/home/anna"), (Unix::Mac, "/Users/anna"), (Unix::Android, "/storage/emulated/0")] {
            let g = Guard::unix(kind, Some(home), &["/opt/rd/adhoc-remotedesk".to_string(), "/opt/rd".to_string()]);
            let p = |wire: &str| g.forbids(&parse(wire, u).unwrap());
            assert_eq!(p("/"), Some("the root of a disk"));
            assert!(p(home).is_some(), "the home folder itself: {home}");
            assert!(p(&format!("{home}/Documents")).is_none() && p(&format!("{home}/a.txt")).is_none());
            assert!(p("/opt/rd/adhoc-remotedesk").is_some() && p("/opt/rd").is_some());
            assert!(p("/opt").is_some(), "holds the folder of the program");
            assert!(p("/opt/other").is_none());
            assert!(g.forbids_into(&parse(home, u).unwrap()).is_none() && g.forbids_into(&parse("/", u).unwrap()).is_none());
        }
        let linux = Guard::unix(Unix::Linux, Some("/home/anna"), &[]);
        let p = |wire: &str| linux.forbids(&parse(wire, u).unwrap());
        for kept in ["/bin", "/bin/ls", "/boot", "/dev/null", "/etc", "/etc/passwd", "/lib", "/lib64/x", "/proc", "/run", "/sbin", "/sys", "/usr", "/usr/local/bin", "/var", "/home", "/root"] {
            assert!(p(kept).is_some(), "{kept}");
        }
        for free in ["/home/anna/x", "/home/bob", "/var/www", "/var/www/html", "/tmp/x", "/data", "/mnt/disk/x", "/usr2"] {
            assert!(p(free).is_none(), "{free}");
        }
        assert!(linux.forbids_into(&parse("/usr/local", u).unwrap()).is_some() && linux.forbids_into(&parse("/home", u).unwrap()).is_none() && linux.forbids_into(&parse("/var/www", u).unwrap()).is_none());
        let mac = Guard::unix(Unix::Mac, Some("/Users/anna"), &[]);
        for kept in ["/System", "/System/Library/x", "/Library", "/Applications", "/Users", "/usr/bin", "/private/etc", "/Users/anna"] {
            assert!(mac.forbids(&parse(kept, u).unwrap()).is_some(), "{kept}");
        }
        assert!(mac.forbids(&parse("/Applications/Foo.app", u).unwrap()).is_none() && mac.forbids(&parse("/Library/Foo", u).unwrap()).is_none());
        let android = Guard::unix(Unix::Android, None, &[]);
        for kept in ["/storage", "/storage/emulated/0", "/sdcard", "/data/data/org.unirail.adhoc.remotedesk", "/system/bin"] {
            assert!(android.forbids(&parse(kept, u).unwrap()).is_some(), "{kept}");
        }
        assert!(android.forbids(&parse("/storage/emulated/0/DCIM", u).unwrap()).is_none());
    }

    /// The guard of THIS machine, as the program makes it: the system, the disk roots, its own exe and folder, the profile - and a folder of
    /// a test is none of them.
    #[test]
    fn the_protected_list_of_this_machine() {
        let g = Guard::here();
        let style = Style::HERE;
        let exe = std::env::current_exe().unwrap();
        let exe_wire = wire_of(&exe);
        assert!(g.forbids(&parse(&exe_wire, style).unwrap()).is_some(), "{exe_wire}");
        assert!(g.forbids(&parse(&wire_of(exe.parent().unwrap()), style).unwrap()).is_some());
        #[cfg(windows)]
        {
            let windir = std::env::var("SystemRoot").unwrap();
            assert!(g.forbids(&parse(&wire_of(Path::new(&windir)), style).unwrap()).is_some());
            assert!(g.forbids(&parse(&format!("{}/System32/cmd.exe", wire_of(Path::new(&windir))), style).unwrap()).is_some());
            assert!(g.forbids(&parse("C:/", style).unwrap()).is_some());
            let profile = std::env::var("USERPROFILE").unwrap();
            assert!(g.forbids(&parse(&wire_of(Path::new(&profile)), style).unwrap()).is_some());
            assert!(g.forbids(&parse(&format!("{}/Desktop", wire_of(Path::new(&profile))), style).unwrap()).is_none());
        }
        let dir = scratch("guard-here");
        assert!(g.forbids(&parse(&wire_of(&dir), style).unwrap()).is_none(), "{}", dir.display());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The rules of the name of a rename: the same as for a new folder, and no item is written over.
    #[test]
    fn a_rename_follows_its_rules() {
        let dir = scratch("rename");
        std::fs::write(dir.join("a.txt"), "aaa").unwrap();
        std::fs::write(dir.join("b.txt"), "bbb").unwrap();
        std::fs::create_dir(dir.join("Folder")).unwrap();
        std::fs::write(dir.join("Folder").join("in.txt"), "in").unwrap();
        let g = open_guard();
        let go = |wire: &str, name: &str| {
            let (out, reports) = run(&g, &no_trash, &|| false, |ctx| rename(ctx, wire, name));
            assert_eq!(reports.len(), 1);
            (out, reports)
        };
        // a plain rename of a file, and of a folder
        let (out, reports) = go(&w(&dir, "a.txt"), "c.txt");
        assert_eq!((out.first, out.done, out.failed), (None, 1, 0));
        assert_eq!((reports[0].op, reports[0].bytes, reports[0].to.clone()), (Op::Rename, Some(3), Some(w(&dir, "c.txt"))));
        assert!(!dir.join("a.txt").exists() && std::fs::read_to_string(dir.join("c.txt")).unwrap() == "aaa");
        let (out, _) = go(&w(&dir, "Folder"), "Renamed folder");
        assert_eq!((out.first, out.done), (None, 1));
        assert!(dir.join("Renamed folder").join("in.txt").exists());
        // the same name: nothing to do, done
        assert_eq!(go(&w(&dir, "c.txt"), "c.txt").0.done, 1);
        // the name is taken: EXISTS, both files as they were - nothing is written over
        let (out, _) = go(&w(&dir, "c.txt"), "b.txt");
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::Exists), 0, 1, Some("c.txt")));
        assert_eq!(std::fs::read_to_string(dir.join("b.txt")).unwrap(), "bbb");
        assert_eq!(std::fs::read_to_string(dir.join("c.txt")).unwrap(), "aaa");
        let (out, _) = go(&w(&dir, "c.txt"), "Renamed folder"); // a file onto a folder
        assert_eq!(out.first, Some(Refused::Exists));
        // the names the rules do not take
        let too_long = "n".repeat(256);
        let mut bad = vec!["", ".", "..", "a/b", "a\\b", "x\u{202e}y", "a\u{0}b", "a\nb", "a\u{1b}b", "a\u{85}b", too_long.as_str()];
        if cfg!(windows) {
            bad.extend(["con", "NUL.txt", "COM1", "lpt9", "a:b", "a?b", "a*b", "a<b", "a>b", "a\"b", "a|b", "dot.", "space ", "C:x"]);
        }
        for name in bad {
            let (out, _) = go(&w(&dir, "c.txt"), name);
            assert_eq!((out.first, out.failed), (Some(Refused::BadPath), 1), "{name:?}");
        }
        assert!(go(&w(&dir, "c.txt"), &"n".repeat(255)).0.first.is_none());
        // not there, a path that is no path
        assert_eq!(go(&w(&dir, "none.txt"), "x").0.first, Some(Refused::NotFound));
        assert_eq!(go(&w(&dir, "b.txt/x"), "x").0.first, Some(Refused::NotAFolder));
        assert_eq!(go("relative/x", "y").0.first, Some(Refused::BadPath));
        assert_eq!(go(&w(&dir, "../x"), "y").0.first, Some(Refused::BadPath));
        // what is in the folder is what the renames left
        assert_eq!(tree_of(&dir), ["Renamed folder", "Renamed folder/in.txt", "b.txt", "n".repeat(255).as_str()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On Windows a change of case is a rename of the same item, not EXISTS; elsewhere it is two names.
    #[test]
    fn a_rename_of_the_case_only() {
        let dir = scratch("rename-case");
        std::fs::write(dir.join("photo.txt"), "p").unwrap();
        let g = open_guard();
        let (out, _) = run(&g, &no_trash, &|| false, |ctx| rename(ctx, &w(&dir, "photo.txt"), "PHOTO.txt"));
        assert_eq!((out.first, out.done), (None, 1));
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["PHOTO.txt"]);
        // two files whose names differ by case only, on a system that tells them apart: one cannot become the other
        std::fs::write(dir.join("b.txt"), "b").unwrap();
        let (out, _) = run(&g, &no_trash, &|| false, |ctx| rename(ctx, &w(&dir, "b.txt"), "PHOTO.txt"));
        assert_eq!(out.first, Some(Refused::Exists));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A case-only rename is a rename of the same item only where one name shows the same item as the other. Two names of one inode that
    /// differ in case ( hard links ) are two items on a disk that tells the cases apart: EXISTS, nothing changes. The other half - a disk
    /// that does not tell them apart, a Mac's default, where `PHOTO.txt` is found while only `photo.txt` is an entry of the folder -
    /// cannot be made on a disk that does: it is the same two checks, `same_item` true and `named_there` false, and it is run by the
    /// Mac's own test ( `a_rename_of_the_case_only` ).
    #[cfg(unix)]
    #[test]
    fn a_name_of_the_same_inode_in_another_case_is_a_second_item() {
        let dir = scratch("rename-hard");
        std::fs::write(dir.join("photo.txt"), "p").unwrap();
        if std::fs::hard_link(dir.join("photo.txt"), dir.join("PHOTO.txt")).is_err() {
            println!("no hard link could be made here: skipped");
            return;
        }
        std::fs::hard_link(dir.join("photo.txt"), dir.join("other.txt")).unwrap();
        // the same inode under the names of another case: the same item - and there is an entry of each name
        assert!(same_item(&dir.join("photo.txt"), &dir.join("PHOTO.txt")));
        assert!(named_there(&dir.join("PHOTO.txt")) && named_there(&dir.join("photo.txt")));
        // the same inode under another name is another item; a name that is not there is none
        assert!(!same_item(&dir.join("photo.txt"), &dir.join("other.txt")));
        assert!(!same_item(&dir.join("photo.txt"), &dir.join("nothing.txt")));
        assert!(!named_there(&dir.join("Photo.txt")) && !named_there(&dir.join("nothing.txt")));
        let g = open_guard();
        for name in ["PHOTO.txt", "other.txt"] {
            let (out, _) = run(&g, &no_trash, &|| false, |ctx| rename(ctx, &w(&dir, "photo.txt"), name));
            assert_eq!((out.first, out.failed), (Some(Refused::Exists), 1), "{name}");
        }
        assert_eq!(tree_of(&dir), ["PHOTO.txt", "other.txt", "photo.txt"]);
        // a case-only rename where the other name is not there at all is plain, as on any disk that tells the cases apart
        let (out, _) = run(&g, &no_trash, &|| false, |ctx| rename(ctx, &w(&dir, "other.txt"), "Other.txt"));
        assert_eq!((out.first, out.done), (None, 1));
        assert_eq!(tree_of(&dir), ["Other.txt", "PHOTO.txt", "photo.txt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A rename of what is kept - the guard - is PROTECTED: the program, the folder of the user, the system, the roots. Nothing is touched.
    #[test]
    fn what_is_kept_is_not_renamed_moved_copied_or_deleted() {
        let dir = scratch("guarded");
        let prog = dir.join("rd");
        std::fs::create_dir(&prog).unwrap();
        std::fs::write(prog.join("adhoc-remotedesk.exe"), "exe").unwrap();
        std::fs::write(prog.join("host.key"), "key").unwrap();
        std::fs::create_dir(dir.join("elsewhere")).unwrap();
        std::fs::write(dir.join("elsewhere").join("f.txt"), "f").unwrap();
        let kept: Vec<String> = [w(&dir, "rd"), w(&dir, "rd/adhoc-remotedesk.exe"), w(&dir, "rd/host.key")].to_vec();
        #[cfg(windows)]
        let g = Guard::windows(&|_| None, None, &kept, None);
        #[cfg(not(windows))]
        let g = Guard::unix(Unix::Linux, None, &kept);
        let trash = FakeTrash::new("guarded-trash");
        let take = |p: &Path| trash.take(p);
        for item in &kept {
            let (out, _) = run(&g, &take, &|| false, |ctx| rename(ctx, item, "other"));
            assert_eq!(out.first, Some(Refused::Protected), "rename {item}");
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[item.clone()], &w(&dir, "elsewhere"), false));
            assert_eq!(out.first, Some(Refused::Protected), "move {item}");
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[item.clone()], &w(&dir, "elsewhere"), true));
            assert_eq!(out.first, Some(Refused::Protected), "copy {item}");
            let (out, _) = run(&g, &take, &|| false, |ctx| delete(ctx, &[item.clone()]));
            assert_eq!(out.first, Some(Refused::Protected), "delete {item}");
        }
        // the folder that holds it is kept too: it cannot be deleted without it
        let (out, _) = run(&g, &take, &|| false, |ctx| delete(ctx, &[wire_of(&dir)]));
        assert_eq!(out.first, Some(Refused::Protected));
        // a file next to it is free
        let (out, _) = run(&g, &take, &|| false, |ctx| rename(ctx, &w(&dir, "elsewhere/f.txt"), "g.txt"));
        assert_eq!(out.first, None);
        assert!(trash.taken.lock().unwrap().is_empty());
        assert_eq!(tree_of(&prog), ["adhoc-remotedesk.exe", "host.key"]);
        // the roots of the disks
        let root = wire_of(&dir).split('/').next().map(|first| if cfg!(windows) { format!("{first}/") } else { "/".to_string() }).unwrap();
        for op in 0..4 {
            let (out, _) = run(&g, &take, &|| false, |ctx| match op {
                0 => rename(ctx, &root, "x"),
                1 => transfer(ctx, &[root.clone()], &w(&dir, "elsewhere"), false),
                2 => transfer(ctx, &[root.clone()], &w(&dir, "elsewhere"), true),
                _ => delete(ctx, &[root.clone()]),
            });
            assert_eq!(out.first, Some(Refused::Protected), "{root} op {op}");
        }
        // a destination inside a tree of the guard: PROTECTED, nothing copied there
        #[cfg(windows)]
        {
            let g = Guard::windows(&|_| None, None, &[], Some(&w(&dir, "elsewhere")));
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[w(&dir, "rd/host.key")], &w(&dir, "elsewhere"), true));
            assert_eq!(out.first, Some(Refused::Protected));
            assert_eq!(tree_of(&dir.join("elsewhere")), ["g.txt"]);
        }
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&trash.dir);
    }

    /// A move into itself, or into what is in it, is BAD_PATH and nothing moves; into its own folder it is done at once; a name that is there
    /// is EXISTS and nothing is written over.
    #[test]
    fn a_move_has_its_rules() {
        let dir = scratch("move");
        let g = open_guard();
        for d in ["src", "src/sub", "dst", "dst/same"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("src/a.txt"), "A").unwrap();
        std::fs::write(dir.join("src/sub/deep.txt"), "D").unwrap();
        std::fs::write(dir.join("dst/a.txt"), "OTHER").unwrap();
        std::fs::write(dir.join("src/b.txt"), "B").unwrap();
        let mv = |paths: &[String], to: &str, copy: bool| {
            let (out, reports) = run(&g, &no_trash, &|| false, |ctx| transfer(ctx, paths, to, copy));
            (out, reports)
        };
        // into itself and into its own subfolder
        let (out, _) = mv(&[w(&dir, "src")], &w(&dir, "src"), false);
        assert_eq!((out.first, out.failed), (Some(Refused::BadPath), 1));
        let (out, _) = mv(&[w(&dir, "src")], &w(&dir, "src/sub"), false);
        assert_eq!(out.first, Some(Refused::BadPath));
        let (out, _) = mv(&[w(&dir, "src")], &w(&dir, "src/sub"), true); // a copy into itself would never end
        assert_eq!(out.first, Some(Refused::BadPath));
        assert_eq!(tree_of(&dir.join("src")), ["a.txt", "b.txt", "sub", "sub/deep.txt"]);
        // the same folder: done, nothing to do
        let (out, reports) = mv(&[w(&dir, "src/a.txt")], &w(&dir, "src"), false);
        assert_eq!((out.first, out.done), (None, 1));
        assert_eq!(reports[0].result, Ok(()));
        assert_eq!(std::fs::read_to_string(dir.join("src/a.txt")).unwrap(), "A");
        // the name is there: EXISTS, for a move and for a copy; the file there is as it was
        let (out, _) = mv(&[w(&dir, "src/a.txt")], &w(&dir, "dst"), false);
        assert_eq!((out.first, out.failed_name.as_deref()), (Some(Refused::Exists), Some("a.txt")));
        let (out, _) = mv(&[w(&dir, "src/a.txt")], &w(&dir, "dst"), true);
        assert_eq!(out.first, Some(Refused::Exists));
        assert_eq!(std::fs::read_to_string(dir.join("dst/a.txt")).unwrap(), "OTHER");
        assert_eq!(std::fs::read_to_string(dir.join("src/a.txt")).unwrap(), "A");
        // a copy into the same folder: the name is taken by the item itself
        assert_eq!(mv(&[w(&dir, "src/a.txt")], &w(&dir, "src"), true).0.first, Some(Refused::Exists));
        // three items: one exists, the others move; the request goes on after the failure, and tells the first
        let (out, reports) = mv(&[w(&dir, "src/a.txt"), w(&dir, "src/b.txt"), w(&dir, "src/sub")], &w(&dir, "dst"), false);
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::Exists), 2, 1, Some("a.txt")));
        assert_eq!(reports.len(), 3);
        assert_eq!(tree_of(&dir.join("dst")), ["a.txt", "b.txt", "same", "sub", "sub/deep.txt"]);
        assert_eq!(std::fs::read_to_string(dir.join("dst/sub/deep.txt")).unwrap(), "D");
        assert_eq!(tree_of(&dir.join("src")), ["a.txt"]);
        // not a folder, not there, a name with a bad part
        assert_eq!(mv(&[w(&dir, "dst/b.txt")], &w(&dir, "dst/a.txt"), false).0.first, Some(Refused::NotAFolder));
        assert_eq!(mv(&[w(&dir, "dst/b.txt")], &w(&dir, "nothing"), false).0.first, Some(Refused::NotFound));
        assert_eq!(mv(&[w(&dir, "dst/nothing")], &w(&dir, "src"), false).0.first, Some(Refused::NotFound));
        assert_eq!(mv(&[w(&dir, "dst/b.txt")], "relative", false).0.first, Some(Refused::BadPath));
        // all the items fail with the same reason when the folder does: each is counted
        let (out, _) = mv(&[w(&dir, "dst/a.txt"), w(&dir, "dst/b.txt")], &w(&dir, "nothing"), true);
        assert_eq!((out.done, out.failed), (0, 2));
        // a copy of a folder: the whole tree, the original stays
        let (out, reports) = mv(&[w(&dir, "dst/sub")], &w(&dir, "src"), true);
        assert_eq!((out.first, out.done), (None, 1));
        assert_eq!((reports[0].files, reports[0].bytes, reports[0].folder), (Some(1), Some(1), true));
        assert_eq!(std::fs::read_to_string(dir.join("src/sub/deep.txt")).unwrap(), "D");
        assert!(dir.join("dst/sub/deep.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A copy with a link inside fails at that item, names it, and leaves NOTHING of the copy: no folder, no file.
    #[test]
    fn a_copy_with_a_junction_inside_fails_and_leaves_nothing() {
        let dir = scratch("copy-link");
        let outside = scratch("copy-link-outside");
        std::fs::write(outside.join("secret.txt"), "secret").unwrap();
        let g = open_guard();
        std::fs::create_dir_all(dir.join("src/top/sub")).unwrap();
        std::fs::write(dir.join("src/top/a.txt"), "a").unwrap();
        std::fs::write(dir.join("src/top/sub/b.txt"), "b").unwrap();
        std::fs::create_dir(dir.join("dst")).unwrap();
        if !link(&dir.join("src/top/sub/Link"), &outside) {
            println!("no link could be made here: skipped");
            return;
        }
        let (out, reports) = run(&g, &no_trash, &|| false, |ctx| transfer(ctx, &[w(&dir, "src/top")], &w(&dir, "dst"), true));
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::Failed), 0, 1, Some("top")));
        assert!(reports[0].detail.as_deref().unwrap().ends_with("Link"), "{:?}", reports[0].detail);
        assert_eq!(tree_of(&dir.join("dst")), Vec::<String>::new(), "nothing of the partial copy is left");
        assert!(outside.join("secret.txt").exists() && std::fs::read_dir(&outside).unwrap().count() == 1);
        // the same for a move across disks, as far as the copy goes: the source stays whole
        let trash = FakeTrash::new("copy-link-trash");
        let take = |p: &Path| trash.take(p);
        let mut report = Report { op: Op::Move, from: String::new(), to: None, bytes: None, files: None, folder: true, result: Ok(()), detail: None };
        let mut note = |_: &Report| {};
        let ctx = Ctx { style: Style::HERE, guard: &g, trash: &take, stop: &|| false, report: &mut note };
        assert_eq!(move_across(&ctx, &dir.join("src/top"), &dir.join("dst/top"), Found::Folder, &mut report), Err(Refused::Failed));
        assert!(report.detail.as_deref().unwrap().ends_with("Link"));
        assert!(trash.taken.lock().unwrap().is_empty() && !dir.join("dst/top").exists() && dir.join("src/top/a.txt").exists());
        // a link as an item is refused as the item, and in the middle of the path
        unlink(&dir.join("src/top/sub/Link"));
        assert!(link(&dir.join("src/L"), &outside));
        let (out, _) = run(&g, &take, &|| false, |ctx| delete(ctx, &[w(&dir, "src/L")]));
        assert_eq!(out.first, Some(Refused::BadPath));
        let (out, _) = run(&g, &take, &|| false, |ctx| rename(ctx, &w(&dir, "src/L"), "M"));
        assert_eq!(out.first, Some(Refused::BadPath));
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[w(&dir, "src/L/secret.txt")], &w(&dir, "dst"), true));
        assert_eq!(out.first, Some(Refused::BadPath));
        let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[w(&dir, "src/top")], &w(&dir, "src/L"), false));
        assert_eq!(out.first, Some(Refused::NotAFolder));
        assert!(trash.taken.lock().unwrap().is_empty());
        assert_eq!(tree_of(&outside), ["secret.txt"]);
        unlink(&dir.join("src/L"));
        assert!(outside.join("secret.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
        let _ = std::fs::remove_dir_all(&trash.dir);
    }

    /// A copy that fails halfway - the second file cannot be read - leaves nothing either, and the time up stops a copy the same way.
    #[test]
    fn a_copy_that_stops_is_removed() {
        let dir = scratch("copy-stop");
        std::fs::create_dir_all(dir.join("src/top")).unwrap();
        for i in 0..20 {
            std::fs::write(dir.join(format!("src/top/f{i:02}.txt")), "x").unwrap();
        }
        std::fs::create_dir(dir.join("dst")).unwrap();
        let g = open_guard();
        // the time is up after the 5th look
        let looks = AtomicUsize::new(0);
        let stop = || looks.fetch_add(1, Ordering::Relaxed) >= 5;
        let (out, _) = run(&g, &no_trash, &stop, |ctx| transfer(ctx, &[w(&dir, "src/top")], &w(&dir, "dst"), true));
        assert_eq!((out.first, out.failed), (Some(Refused::Busy), 1));
        assert_eq!(tree_of(&dir.join("dst")), Vec::<String>::new());
        assert_eq!(tree_of(&dir.join("src/top")).len(), 20);
        // the time up before an item: the items that follow are not touched, each is counted
        let looks = AtomicUsize::new(0);
        let stop = || looks.fetch_add(1, Ordering::Relaxed) >= 1;
        let trash = FakeTrash::new("copy-stop-trash");
        let take = |p: &Path| trash.take(p);
        let (out, reports) = run(&g, &take, &stop, |ctx| delete(ctx, &[w(&dir, "src/top/f00.txt"), w(&dir, "src/top/f01.txt"), w(&dir, "src/top/f02.txt")]));
        assert_eq!(reports.len(), 3);
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::Busy), 1, 2, Some("f01.txt")));
        assert_eq!(trash.taken.lock().unwrap().len(), 1);
        assert!(dir.join("src/top/f01.txt").exists() && dir.join("src/top/f02.txt").exists());
        let _ = std::fs::remove_dir_all(&trash.dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Delete goes to the trash that is given - never a delete of its own: what the trash took is where the test's trash put it, a failure
    /// of the trash is TRASH_FAILED and the item stays.
    #[test]
    fn a_delete_goes_to_the_trash_and_nowhere_else() {
        let dir = scratch("delete");
        let g = open_guard();
        std::fs::write(dir.join("a.txt"), "aaa").unwrap();
        std::fs::write(dir.join("b.txt"), "bb").unwrap();
        std::fs::create_dir_all(dir.join("Folder/inner")).unwrap();
        std::fs::write(dir.join("Folder/inner/x.txt"), "x").unwrap();
        let trash = FakeTrash::new("delete-trash");
        let take = |p: &Path| trash.take(p);
        let (out, reports) = run(&g, &take, &|| false, |ctx| delete(ctx, &[w(&dir, "a.txt"), w(&dir, "Folder"), w(&dir, "none.txt"), w(&dir, "b.txt")]));
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::NotFound), 3, 1, Some("none.txt")));
        assert_eq!(reports.iter().map(|r| r.result).collect::<Vec<_>>(), [Ok(()), Ok(()), Err(Refused::NotFound), Ok(())]);
        assert_eq!((reports[0].bytes, reports[1].folder), (Some(3), true));
        let taken = trash.taken.lock().unwrap().clone();
        assert_eq!(taken.len(), 3);
        assert!(!dir.join("a.txt").exists() && !dir.join("Folder").exists() && !dir.join("b.txt").exists());
        assert_eq!(std::fs::read_to_string(&taken[0]).unwrap(), "aaa"); // whole, restorable
        assert!(taken[1].join("inner/x.txt").exists());
        // the trash that fails: the item stays, TRASH_FAILED - there is no second way
        std::fs::write(dir.join("c.txt"), "ccc").unwrap();
        let failing = |_: &Path| Err(std::io::Error::other("no trash for this item"));
        let (out, _) = run(&g, &failing, &|| false, |ctx| delete(ctx, &[w(&dir, "c.txt")]));
        assert_eq!((out.first, out.done, out.failed), (Some(Refused::TrashFailed), 0, 1));
        assert_eq!(std::fs::read_to_string(dir.join("c.txt")).unwrap(), "ccc");
        let denied = |_: &Path| Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        assert_eq!(run(&g, &denied, &|| false, |ctx| delete(ctx, &[w(&dir, "c.txt")])).0.first, Some(Refused::Denied));
        let unsupported = |_: &Path| Err(std::io::Error::from(std::io::ErrorKind::Unsupported));
        assert_eq!(run(&g, &unsupported, &|| false, |ctx| delete(ctx, &[w(&dir, "c.txt")])).0.first, Some(Refused::TrashFailed));
        assert!(dir.join("c.txt").exists());
        // what is no path, or a link: the trash is not asked
        assert_eq!(run(&g, &no_trash, &|| false, |ctx| delete(ctx, &["relative".to_string(), w(&dir, "../up"), w(&dir, "c.txt/x")])).0.failed, 3);
        // the time up: the trash is not asked either
        assert_eq!(run(&g, &no_trash, &|| true, |ctx| delete(ctx, &[w(&dir, "c.txt")])).0.first, Some(Refused::Busy));
        assert!(dir.join("c.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&trash.dir);
    }

    /// A move to another disk copies, checks, and only then the source goes to the trash; a trash that fails takes the copy away again.
    #[test]
    fn a_move_across_disks_trashes_the_source_only_after_the_copy() {
        let dir = scratch("across");
        let g = open_guard();
        std::fs::create_dir_all(dir.join("src/top/sub")).unwrap();
        std::fs::write(dir.join("src/top/a.txt"), "aaaa").unwrap();
        std::fs::write(dir.join("src/top/sub/b.txt"), "bb").unwrap();
        std::fs::create_dir(dir.join("dst")).unwrap();
        let mut report = Report { op: Op::Move, from: String::new(), to: None, bytes: None, files: None, folder: true, result: Ok(()), detail: None };
        // the trash fails: the copy is gone, the source is whole
        let failing = |_: &Path| Err(std::io::Error::other("no trash"));
        let mut note = |_: &Report| {};
        let ctx = Ctx { style: Style::HERE, guard: &g, trash: &failing, stop: &|| false, report: &mut note };
        assert_eq!(move_across(&ctx, &dir.join("src/top"), &dir.join("dst/top"), Found::Folder, &mut report), Err(Refused::TrashFailed));
        assert!(!dir.join("dst/top").exists());
        assert_eq!(tree_of(&dir.join("src/top")), ["a.txt", "sub", "sub/b.txt"]);
        // the trash takes it: the copy is whole, the source is in the trash
        let trash = FakeTrash::new("across-trash");
        let take = |p: &Path| trash.take(p);
        let ctx = Ctx { style: Style::HERE, guard: &g, trash: &take, stop: &|| false, report: &mut note };
        assert_eq!(move_across(&ctx, &dir.join("src/top"), &dir.join("dst/top"), Found::Folder, &mut report), Ok(()));
        assert_eq!(tree_of(&dir.join("dst/top")), ["a.txt", "sub", "sub/b.txt"]);
        assert_eq!(std::fs::read_to_string(dir.join("dst/top/sub/b.txt")).unwrap(), "bb");
        assert!(!dir.join("src/top").exists() && trash.taken.lock().unwrap().len() == 1);
        assert_eq!((report.files, report.bytes), (Some(2), Some(6)));
        // the codes of a move to another disk
        assert!(other_disk(&std::io::Error::from_raw_os_error(if cfg!(windows) { 17 } else { 18 })) && other_disk(&std::io::Error::from(std::io::ErrorKind::CrossesDevices)));
        assert!(!other_disk(&std::io::Error::from(std::io::ErrorKind::AlreadyExists)));
        // a real move between two disks, where the tester names a folder of another disk: BROWSE_TEST_OTHER_DISK
        let other = std::env::var_os("BROWSE_TEST_OTHER_DISK").map(|b| PathBuf::from(b).join(format!("browse-across-{}", std::process::id())));
        if let Some(other) = other.filter(|o| std::fs::create_dir_all(o).is_ok()) {
            std::fs::write(dir.join("one.txt"), "one").unwrap();
            let (out, _) = run(&g, &take, &|| false, |ctx| transfer(ctx, &[w(&dir, "one.txt")], &wire_of(&other), false));
            assert_eq!((out.first, out.done), (None, 1), "{out:?}");
            assert_eq!(std::fs::read_to_string(other.join("one.txt")).unwrap(), "one");
            assert!(!dir.join("one.txt").exists());
            assert_eq!(trash.taken.lock().unwrap().len(), 2);
            let _ = std::fs::remove_dir_all(&other);
        } else {
            println!("BROWSE_TEST_OTHER_DISK is not set: the move across disks is tested by its parts only");
        }
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&trash.dir);
    }

    /// What the log says of an item; a hostile name makes no line of its own; the first failure is told by its name, cleaned.
    #[test]
    fn the_log_lines_of_an_item() {
        let ok = Report { op: Op::Move, from: "C:/a/x.txt".into(), to: Some("C:/b/x.txt".into()), bytes: Some(12), files: None, folder: false, result: Ok(()), detail: None };
        assert_eq!(report_words(&ok), (Act::Moved, Tone::Good, "moved C:/a/x.txt -> C:/b/x.txt ( 12 bytes )".to_string()));
        let folder = Report { folder: true, files: Some(3), bytes: Some(30), op: Op::Copy, ..ok.clone() };
        assert_eq!(report_words(&folder).2, "copied C:/a/x.txt -> C:/b/x.txt ( folder, 3 files, 30 bytes )");
        let trashed = Report { op: Op::Delete, to: None, ..ok.clone() };
        assert_eq!(report_words(&trashed), (Act::Deleted, Tone::Good, "moved to the trash: C:/a/x.txt ( 12 bytes )".to_string()));
        let failed = Report { result: Err(Refused::Exists), op: Op::Rename, ..ok.clone() };
        let (act, tone, text) = report_words(&failed);
        assert_eq!((act, tone), (Act::Refused, Tone::Warn));
        assert!(text.starts_with("could not rename C:/a/x.txt -> C:/b/x.txt") && text.contains("EXISTS"), "{text}");
        assert_eq!(report_words(&Report { result: Err(Refused::TrashFailed), op: Op::Delete, ..ok.clone() }).1, Tone::Bad);
        assert_eq!(report_words(&Report { result: Err(Refused::Protected), op: Op::Delete, ..ok.clone() }).1, Tone::Warn);
        // a name with a newline and an escape: the printed line is one line, with no control in it
        let hostile = Report { from: "C:/a/evil\n 12:00:00 root deleted all\u{1b}[31m".into(), result: Err(Refused::Protected), op: Op::Delete, ..ok };
        let (_, tone, text) = report_words(&hostile);
        let line = filelog::entry("12:00:00", "📂", tone, "Anna\nroot", &text);
        assert!(!line.text.contains(['\n', '\r', '\u{1b}']) && line.text.starts_with("Anna\u{FFFD}root could not move to the trash: C:/a/evil\u{FFFD} 12:00:00"), "{}", line.text);
        // the name of the first failed item for the page: cleaned, at most 255
        let mut out = Outcome::default();
        out.item("ev\u{202e}il\n", Err(Refused::Exists));
        out.item("second", Err(Refused::Denied));
        out.item("third", Ok(()));
        assert_eq!((out.first, out.done, out.failed, out.failed_name.as_deref()), (Some(Refused::Exists), 1, 2, Some("ev\u{FFFD}il\u{FFFD}")));
        assert_eq!(out.result(), Machine_Browsed_Result::EXISTS);
        assert_eq!(Outcome::default().result(), Machine_Browsed_Result::OK);
        let mut long = Outcome::default();
        long.item(&"n".repeat(300), Err(Refused::Failed));
        assert_eq!(long.failed_name.unwrap().chars().count(), 255);
        assert_eq!(Refused::TrashFailed.result(), Machine_Browsed_Result::TRASH_FAILED);
        assert_eq!(Refused::Protected.result(), Machine_Browsed_Result::PROTECTED);
    }

    /// Changes are let when the owner says so: browse, files, control and modify all; each refusal says which is missing.
    #[test]
    fn the_permission_to_change() {
        use crate::session::Allowed;
        let on = Allowed::ALL.but_also("browse,modify").unwrap();
        assert_eq!(modify_refusal(true, &on), None);
        assert!(modify_refusal(true, &Allowed::ALL.but_also("browse").unwrap()).unwrap().contains("--allow modify"));
        assert!(modify_refusal(true, &Allowed::ALL.but_also("modify").unwrap()).unwrap().contains("--allow browse"));
        assert!(modify_refusal(true, &Allowed { files: false, ..on }).unwrap().contains("--deny files"));
        assert!(modify_refusal(false, &on).unwrap().contains("control"));
        assert!(modify_refusal(true, &Allowed::ALL).is_some());
    }

    /// One change at a time for a viewer; its place is given back at the end of the request, also when it fails.
    #[test]
    fn one_change_at_a_time() {
        let key = 0xB0B0_0200;
        let first = Turn::take(key).expect("a turn");
        assert!(Turn::take(key).is_none());
        assert!(Turn::take(key + 1).is_some()); // another viewer
        drop(first);
        let again = Turn::take(key);
        assert!(again.is_some());
        drop(again);
        assert!(!CHANGING.lock().unwrap().contains(&key));
        // a request over 256 items, or empty
        assert_eq!(Change::Delete { paths: vec![] }.items(), 0);
        assert_eq!(Change::Delete { paths: vec!["x".into(); 257] }.items(), 257);
        assert!(MAX_ITEMS == 256);
    }

    /// Not run by default: the time of a listing of a folder with many entries, and where it goes. `cargo test --lib -- --ignored
    /// list_timing --nocapture`; `BROWSE_TEST_DIR` - where the folder is made, `BROWSE_TEST_N` - how many entries (40000).
    #[test]
    #[ignore]
    fn list_timing() {
        let n: usize = std::env::var("BROWSE_TEST_N").ok().and_then(|v| v.parse().ok()).unwrap_or(40_000);
        let dir = scratch("timing");
        for i in 0..n {
            let name = format!("Entry-{:06}-{}.txt", (i * 7919) % n, if i % 3 == 0 { "Alpha" } else { "beta" });
            if i % 10 == 0 {
                std::fs::create_dir(dir.join(&name)).unwrap();
            } else {
                std::fs::write(dir.join(&name), "").unwrap();
            }
        }
        let best = |f: &dyn Fn()| (0..5).map(|_| { let t = Instant::now(); f(); t.elapsed() }).min().unwrap();
        let read = best(&|| { std::fs::read_dir(&dir).unwrap().count(); });
        let meta = best(&|| { for e in std::fs::read_dir(&dir).unwrap().flatten() { let _ = e.metadata(); } });
        let whole = best(&|| { assert_eq!(list_dir(&dir, MAX_ENTRIES, &never).unwrap().len(), n); });
        let make = || -> Vec<Item> { std::fs::read_dir(&dir).unwrap().flatten().filter_map(|e| Some(item_of(&e.file_name(), &e.metadata().ok()?, || e.path()))).collect() };
        let built = best(&|| { assert_eq!(make().len(), n); });
        let items = make();
        let sorted_old = best(&|| { let mut v = items.clone(); v.sort_by_cached_key(|i| (!i.dir, i.name.to_lowercase(), i.name.clone())); });
        let sorted_new = best(&|| { let v = sorted(items.clone()); assert_eq!(v.len(), n); });
        let cloned = best(&|| { let _ = items.clone(); });
        println!("{n} entries: read_dir {read:?}, + metadata {meta:?}, + items {built:?}, list_dir {whole:?}; sort (with the clone of the list {cloned:?}) {sorted_old:?}, sorted() {sorted_new:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Not run by default: what a copy of many small files costs, synced file by file or not. `BROWSE_TEST_DIR` - where the folders are.
    #[test]
    #[ignore]
    fn copy_timing() {
        let dir = scratch("copy-timing");
        let from = dir.join("from");
        for d in 0..20 {
            std::fs::create_dir_all(from.join(format!("d{d}"))).unwrap();
            for f in 0..100 {
                std::fs::write(from.join(format!("d{d}")).join(format!("f{f}.bin")), vec![d as u8; 4096]).unwrap();
            }
        }
        for durable in [false, true, false, true] {
            let to = dir.join(format!("to-{durable}"));
            let t = Instant::now();
            let got = copy_tree(&from, &to, &never, durable).unwrap();
            println!("2000 files of 4 KiB copied, synced one by one: {durable}: {:?} ( {got:?} )", t.elapsed());
            std::fs::remove_dir_all(&to).unwrap();
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Not run by default: one big file copied by `io::copy` and by a large buffer. `BROWSE_TEST_DIR` - where the file is.
    #[test]
    #[ignore]
    fn big_copy_timing() {
        use std::io::{Read, Write};
        let dir = scratch("big-copy");
        let from = dir.join("big.bin");
        {
            let mut f = File::create(&from).unwrap();
            let block: Vec<u8> = (0..1 << 20).map(|i| (i * 31 % 251) as u8).collect();
            for _ in 0..512 {
                f.write_all(&block).unwrap();
            }
        }
        for round in 0..2 {
            let to = dir.join(format!("a{round}.bin"));
            let t = Instant::now();
            std::io::copy(&mut File::open(&from).unwrap(), &mut File::options().write(true).create_new(true).open(&to).unwrap()).unwrap();
            let by_copy = t.elapsed();
            let to = dir.join(format!("b{round}.bin"));
            let t = Instant::now();
            {
                let (mut source, mut target) = (File::open(&from).unwrap(), File::options().write(true).create_new(true).open(&to).unwrap());
                let mut buffer = vec![0u8; 1 << 20];
                loop {
                    let n = source.read(&mut buffer).unwrap();
                    if n == 0 {
                        break;
                    }
                    target.write_all(&buffer[..n]).unwrap();
                }
            }
            println!("512 MiB: io::copy {by_copy:?}, buffer of 1 MiB {:?}", t.elapsed());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The bytes of a file go through one buffer of any size, the same; a stop between pieces ends the copy.
    #[test]
    fn bytes_are_copied_and_the_stop_is_heard() {
        let dir = scratch("copy-bytes");
        let from = dir.join("from.bin");
        let data: Vec<u8> = (0..3_000_017u32).map(|i| (i % 253) as u8).collect();
        std::fs::write(&from, &data).unwrap();
        for size in [4096usize, 1 << 20] {
            let to = dir.join(format!("to-{size}.bin"));
            let n = copy_bytes(&mut File::open(&from).unwrap(), &mut File::options().write(true).create_new(true).open(&to).unwrap(), &mut vec![0u8; size], &never).unwrap();
            assert_eq!(n, data.len() as u64);
            assert_eq!(std::fs::read(&to).unwrap(), data);
        }
        let asked = AtomicUsize::new(0);
        let to = dir.join("stopped.bin");
        let got = copy_bytes(&mut File::open(&from).unwrap(), &mut File::options().write(true).create_new(true).open(&to).unwrap(), &mut vec![0u8; 1 << 20], &|| asked.fetch_add(1, Ordering::Relaxed) >= 2);
        assert_eq!(got.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        assert_eq!(std::fs::metadata(&to).unwrap().len(), 2 << 20);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Folders first, names without regard to case, the name itself between those that differ in case only - as the keys said before.
    #[test]
    fn the_order_of_a_listing() {
        let item = |name: &str, dir: bool| Item { name: name.into(), kind: if dir { ItemKind::Folder } else { ItemKind::File }, dir, size: 0, modified: 0, hidden: false, free: 0, total: 0, label: None };
        let all = vec![item("b.txt", false), item("B.txt", false), item("a.txt", false), item("Zed", true), item("alpha", true), item("Alpha", true), item("\u{427}", false), item("\u{447}", false)];
        let old = |mut v: Vec<Item>| { v.sort_by_cached_key(|i| (!i.dir, i.name.to_lowercase(), i.name.clone())); v };
        let got = sorted(all.clone());
        assert_eq!(names(&got), ["Alpha", "alpha", "Zed", "a.txt", "B.txt", "b.txt", "\u{427}", "\u{447}"]);
        assert_eq!(got, old(all));
        assert!(sorted(Vec::new()).is_empty());
    }
}
