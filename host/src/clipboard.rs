// The clipboard of the machine and the page: what is copied on the machine goes to the viewer that controls it, what that viewer's
// page copied is set on the machine - of the others, not. Text is `text/plain; charset=UTF-8` with `\n` lines on the wire, as Chrome
// Remote Desktop has it; a picture is PNG, as the clipboards of the browsers take it. How the clipboard of the system is watched and set
// is the system's: `os::clip`; the system tells a picture copied by `image_changed`.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

/// As the description takes at most.
const MAX_BYTES: usize = 1 << 24;

/// The text both sides have now, hashed as it goes on the wire: a system may tell of one copy more than once, and what came
/// from the page does not go back.
static KNOWN: AtomicU64 = AtomicU64::new(0);

fn hash(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

pub fn register() {
    actor0::working::on_receive_d::ClipboardEvent.add(on_clipboard);
    actor0::working::on_receive_d::ClipboardFiles.add(on_files);
    actor0::working::on_receive_d::Viewer_ClipboardFilesRequest.add(on_files_request);
    actor0::working::on_receive_d::Viewer_GrabSelection.add(on_grab_selection);
    crate::os::clip::watch(changed);
}

/// The clipboard of `conn` is taken: it controls the machine, and its user lets the clipboard go ( `--deny clipboard` does not ).
fn takes(conn: &Connection) -> bool { crate::session::controls(conn) && crate::session::allowed().clipboard }

/// Files go by the clipboard: the clipboard and the files are both let.
fn files_let() -> bool {
    let allowed = crate::session::allowed();
    allowed.clipboard && allowed.files
}

/// The page that controls copied: its text goes to the clipboard of the machine.
fn on_clipboard(event: &mut ClipboardEvent, conn: &Connection, _actor: &Actor0) {
    if !takes(conn) {
        return;
    }
    let Some(data) = event.data.take() else { return };
    KNOWN.store(hash(&data), Ordering::Release);
    if event.image() {
        if !crate::os::clip::set_image(&data) {
            tsay!("📋", Bad, ClipPictureFailed);
        }
    } else if !crate::os::clip::set(&String::from_utf8_lossy(&data)) {
        tsay!("📋", Bad, ClipTextFailed);
    }
}

/// A line the user of the machine sends on - the line for whoever connects, the answer to a page - put on the clipboard of the
/// machine, so that it is pasted into a message as it is: true - it is there. No clipboard ( no desktop, a console over SSH ) - false.
#[cfg(not(target_os = "android"))] // the app of a phone shows the line itself
pub fn put_line(line: &str) -> bool {
    crate::os::clip::set(line)
}


/// The clipboard of the machine changed - not by the page: its text, with `\n` lines, goes to the viewer that controls.
fn changed(text: String) { send(text.into_bytes(), false); }

/// A picture was copied on the machine - not by the page: PNG, to the viewer that controls.
#[allow(dead_code)] // of the systems whose clipboard holds pictures
pub fn image_changed(png: Vec<u8>) { send(png, true); }

// ── files: copied on one side, pasted on the other ──

/// The files copied on the machine now: offered to the page that controls, sent when it pastes.
static FILES: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Files were copied on the machine - not by the page: the page that controls is told what and how much, and asks for them when its
/// user pastes. The folders are counted on a thread of their own: one may hold many files.
pub fn files_changed(paths: Vec<std::path::PathBuf>) {
    if !files_let() {
        return;
    }
    *FILES.lock().unwrap() = paths.clone();
    KNOWN.store(0, Ordering::Release); // a text copied after it goes, even the same as before
    let Some(conn) = crate::session::controller() else { return };
    offer(conn, paths, "Files copied");
}

/// `paths` are what the page may paste now: `conn` is told what and how much, the folders counted on a thread of their own.
fn offer(conn: std::sync::Arc<Connection>, paths: Vec<std::path::PathBuf>, what: &'static str) {
    let who = crate::filelog::Who::of(&conn);
    std::thread::Builder::new()
        .name("files copied".into())
        .spawn(move || {
            // what the clipboard holds is the paths of any file of the session: they are walked as the user of the console - the worker of
            // the service, run by the system, would count what that user cannot see
            let files = crate::os::files::as_user(|| Ok(crate::files::walk(&paths))).unwrap_or_default();
            let mut told = ClipboardFiles::default();
            told.names = Some(paths.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect::<Vec<_>>().join("\n"));
            told.count = files.len() as u32;
            told.bytes = files.iter().map(|(_, _, size)| size).sum();
            let list = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
            crate::filelog::event(&who, crate::filelog::Act::Other, "📋", crate::console::Tone::Quiet, format!("{what}: {} file(s), {} bytes - it gets them when it pastes: {list}", told.count, told.bytes));
            actor0::working::transmitter::send_clipboard_files(told, &conn);
        })
        .expect("the thread of the files copied");
}

/// The page asks for the files selected in the window of the file manager under a point: they are made the files to serve, as if the
/// user of the machine had copied them - nothing goes on the clipboard of the system - and the page is told, `count` 0 when nothing is
/// selected; the page then pastes: `Viewer.ClipboardFilesRequest`. Asked of the shell on a thread of its own: it may take a while.
fn on_grab_selection(grab: Viewer_GrabSelection, conn: &Connection, _actor: &Actor0) {
    if !takes(conn) || !files_let() {
        return crate::filelog::refused(&crate::filelog::Who::of(conn), "📋", "asked to grab the selection: refused - the viewer does not control, or the clipboard or files are not let".into());
    }
    let Some(conn) = crate::session::viewer(conn) else { return };
    let who = crate::filelog::Who::of(&conn);
    let at = grab.at();
    let spawned = std::thread::Builder::new().name("files grabbed".into()).spawn(move || {
        #[cfg(windows)]
        let paths = crate::os::droptarget::selection(at);
        #[cfg(not(windows))]
        let paths = {
            let _ = at;
            Vec::<std::path::PathBuf>::new()
        };
        if paths.is_empty() {
            crate::filelog::event(&who, crate::filelog::Act::Other, "📋", crate::console::Tone::Quiet, "grabbed the selection: nothing is selected under its point".into());
            actor0::working::transmitter::send_clipboard_files(ClipboardFiles::default(), &conn);
            return;
        }
        // the viewer may have lost the control meanwhile, or the files been let go
        if !takes(&conn) || !files_let() {
            return;
        }
        *FILES.lock().unwrap() = paths.clone();
        KNOWN.store(0, Ordering::Release);
        offer(conn, paths, "Files selected");
    });
    if spawned.is_err() {
        tsay!("📋", Bad, ClipNoThread);
    }
}

/// The page pastes: the files copied on the machine go to it.
fn on_files_request(_: &mut Viewer_ClipboardFilesRequest, conn: &Connection, _actor: &Actor0) {
    if !takes(conn) || !files_let() {
        return;
    }
    let paths = FILES.lock().unwrap().clone();
    if let Some(conn) = crate::session::viewer(conn) {
        crate::files::send_clipboard(conn, paths);
    }
}

/// The files the page sent just before are on the clipboard of the machine now: the paste of the page follows.
fn on_files(files: &mut ClipboardFiles, conn: &Connection, _actor: &Actor0) {
    if !takes(conn) || !files_let() {
        return;
    }
    crate::files::pasted(&crate::filelog::Who::of(conn), files.names.as_deref().unwrap_or_default());
}

fn send(bytes: Vec<u8>, image: bool) {
    if !crate::session::allowed().clipboard {
        return;
    }
    let Some(conn) = crate::session::controller() else { return };
    let h = hash(&bytes);
    if KNOWN.swap(h, Ordering::AcqRel) == h {
        return;
    }
    if bytes.len() > MAX_BYTES {
        return tsay!("📋", Warn, ClipTooBig, bytes.len());
    }
    let mut event = ClipboardEvent::default();
    event.data = Some(bytes);
    event.set_image(image);
    actor0::working::transmitter::send_clipboard_event(event, &conn);
}
