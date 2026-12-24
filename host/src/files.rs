// Files both ways, in groups: `Metadata`, `Data` in chunks, `Done`; the receiver answers each file once, in order, `Success` ( merged:
// `count` files ) or `Error`. The sender does not wait for the answer before the next file, but keeps no more than 64 files and 64 MiB
// without one ( `queue.rs` ). Only if the user of the machine lets the viewers ( `--deny files` does not ).
//
// To the machine - only from the viewer that controls it: the file of the page is written to the Downloads folder of the user, under a
// name no file there has yet. A file of a paste ( `Metadata.clipboard` ) goes to the folder of that paste, under its path: the
// `ClipboardFiles` that follows puts what the user copied there on the clipboard of the machine. A file dropped on the screen goes to the
// folder under the point the page dropped it at ( `DropAt` with `commit`: the Explorer window or the desktop there, written as the user
// of the console ), else to Downloads; a file named with a `/` is of a dropped folder: it goes under its path, the top folder renamed
// `name (2)` if one is there, once for the drop. No file is written over another, no folder entered through a link. A file is written
// while the next one arrives; it is saved to the disk on a thread of its own, and answered when it is - the answers of the files that
// are saved together go as one `Success`. A file that fails fails alone: the files after it go on.
// From the machine - to any viewer: the page asks, the user of the machine picks the file in the dialog of the system; or the page
// pastes what was copied on the machine, every file of the folders copied; or the page names a file or a folder. Each `Metadata` says how
// many files follow it. A file goes out in chunks of 64 KiB - no more than `AHEAD` of them wait to be sent, so the frames of the video, in
// the same queue, are not held behind a file; each chunk sent wakes the sender for the next.

mod queue;

use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::console::Tone;
use crate::filelog::{self, Act, Who};
use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};
use queue::{Answers, Begin, Fail, Reply, State, Window};

const CHUNK: usize = 64 * 1024;
/// Chunks of a file queued and not yet sent: 128 KiB at most in front of a frame of the video.
const AHEAD: u64 = 2;

/// The file coming from a page.
enum Incoming {
    None,
    /// The file is being made, out of the lock of the inboxes: it counts as being written.
    Opening,
    /// `size` as the page said it; `user` - made as the user of the console ( a folder of the viewer's choice ), removed so too; `seq` -
    /// its place in the answers. The file is written out of the lock of the inboxes: `data` holds it meanwhile.
    Writing { file: Arc<File>, path: PathBuf, written: u64, size: u64, user: bool, seq: u64 },
    /// The file failed, or the transfer was cancelled: what is still on the wire is dropped until the next `Metadata`.
    Dropping,
}

/// What a viewer sends to the machine: the file that is coming, and the answers owed for the files that came.
struct Inbox {
    /// Tells this viewer from another that has the address of this one later.
    id:      u64,
    current: Incoming,
    answers: Answers,
    /// The viewer, for the thread that sends the answers held for company.
    conn:    Arc<Connection>,
}

/// The files coming from the pages, by the address of the connection.
static INBOXES: Mutex<Vec<(usize, Inbox)>> = Mutex::new(Vec::new());

static INBOX_IDS: AtomicU64 = AtomicU64::new(1);

/// A file going to a page.
struct Outgoing {
    conn:   usize,
    /// Set to stop it.
    cancel: AtomicBool,
    /// Chunks of it the transport has sent.
    sent:   AtomicU64,
    /// Chunks of it given to the transport, of all its files: the sender alone counts them.
    queued: AtomicU64,
    /// The thread sending it: a chunk sent wakes it.
    sender: OnceLock<std::thread::Thread>,
}

/// The files going to the pages.
static OUTGOING: Mutex<Vec<Arc<Outgoing>>> = Mutex::new(Vec::new());

/// The files sent to each page and not yet answered, by the address of the connection: they outlive the thread that sent them.
static FLIGHTS: Mutex<Vec<(usize, Window)>> = Mutex::new(Vec::new());

/// The window of the page on `key`; None - the page left: `stop` took it, and none is made for a thread that goes on after it.
fn with_window<R>(key: usize, f: impl FnOnce(&mut Window) -> R) -> Option<R> {
    let mut all = FLIGHTS.lock().unwrap();
    all.iter_mut().find(|(k, _)| *k == key).map(|(_, w)| f(w))
}

/// The window of the page on `key` is there: made, with the transfer to it, before the thread that sends begins.
fn open_window(key: usize) {
    let mut all = FLIGHTS.lock().unwrap();
    if !all.iter().any(|(k, _)| *k == key) {
        all.push((key, Window::default()));
    }
}

/// The thread that sends the file to the page on `key`, if one does, looks again: an answer came.
fn wake_sender(key: usize) {
    if let Some(o) = OUTGOING.lock().unwrap().iter().find(|o| o.conn == key) {
        if let Some(sender) = o.sender.get() {
            sender.unpark();
        }
    }
}

fn key(conn: &Connection) -> usize { conn as *const Connection as usize }

/// The inbox of the viewer on `conn`, with `all` locked; None - it sent no file yet.
fn inbox_of<'a>(all: &'a mut [(usize, Inbox)], conn: &Connection) -> Option<&'a mut Inbox> {
    let key = key(conn);
    all.iter_mut().find(|(c, _)| *c == key).map(|(_, i)| i)
}

/// The file going to the page on `conn` stops. Its entry stays till its thread ends - a dialog that waits for the user is a thread too,
/// and a page that cancels and asks again is not let make another - unless the viewer `left`: nobody is there to ask again.
fn cancel_outgoing(conn: &Connection, left: bool) -> bool {
    let key = key(conn);
    let mut outgoing = OUTGOING.lock().unwrap();
    let Some(at) = outgoing.iter().position(|o| o.conn == key) else { return false };
    let o = if left { outgoing.swap_remove(at) } else { outgoing[at].clone() };
    o.cancel.store(true, Ordering::Release);
    if let Some(sender) = o.sender.get() {
        sender.unpark();
    }
    true
}

pub fn register() {
    actor0::working::on_receive_d::FileTransfer_Metadata.add(on_metadata);
    actor0::working::on_receive_d::FileTransfer_Data.add(on_data);
    actor0::working::on_receive_d::FileTransfer_Done.add(on_done);
    actor0::working::on_receive_d::FileTransfer_Error.add(on_error);
    actor0::working::on_receive_d::FileTransfer_Success.add(on_success);
    actor0::working::on_receive_d::FileTransfer_RequestTransfer.add(on_request);
    actor0::working::on_serialize_d::FileTransfer_Data.add(on_chunk_sent);
    actor0::working::on_receive_d::Viewer_DropAt.add(on_drop_at);
}

/// The viewer on `conn` left: a file of it half written is removed, a file to it half sent stops.
pub fn stop(conn: &Connection) {
    let mut all = INBOXES.lock().unwrap();
    let half = all.iter().position(|(c, _)| *c == key(conn)).and_then(|at| take_writing(&mut all.swap_remove(at).1.current, Incoming::None));
    drop(all);
    if let Some(half) = half {
        half.remove();
    }
    LANDINGS.lock().unwrap().retain(|(c, _)| *c != key(conn));
    OVER.lock().unwrap().retain(|(c, _)| *c != key(conn));
    FLIGHTS.lock().unwrap().retain(|(c, _)| *c != key(conn));
    cancel_outgoing(conn, true);
}

// ── to the machine ──

/// A cause of a refusal said in words, for the lines of the log.
fn why(kind: FileTransfer_Error_Kind) -> &'static str {
    match kind {
        FileTransfer_Error_Kind::CANCELED => "cancelled",
        FileTransfer_Error_Kind::PROTOCOL_ERROR => "protocol error",
        FileTransfer_Error_Kind::PERMISSION_DENIED => "permission denied",
        FileTransfer_Error_Kind::OUT_OF_DISK_SPACE => "out of disk space",
        FileTransfer_Error_Kind::IO_ERROR => "i/o error",
        _ => "unknown",
    }
}

/// Sends one answer. false - the transport has no room: it goes at the next look.
fn send_reply(conn: &Connection, reply: Reply) -> bool {
    match reply {
        // `count` is left out for one file: what the pages of 1.0 send and understand
        Reply::Saved(n) => actor0::working::transmitter::send_file_transfer_success(FileTransfer_Success::new((n > 1).then_some(n)), conn),
        Reply::Failed(fail) => {
            let mut error = FileTransfer_Error::default();
            error.set_kind(fail.kind);
            if let Some(code) = fail.code {
                error.set_api_error_code(code);
            }
            actor0::working::transmitter::send_file_transfer_error(error, conn)
        }
    }
}

/// The answers of `inbox` that are ready go, as the queue lets. true - some are held, for company or for room: the flusher looks again.
fn flush(inbox: &mut Inbox, now: Instant) -> bool {
    let conn = inbox.conn.clone();
    inbox.answers.take(now, &mut |reply| send_reply(&conn, reply));
    inbox.answers.has_ready()
}

/// The thread that sends the answers held for company: each ready answer waits `queue::FLUSH_AFTER` at most, a lone one does not wait at
/// all. Started with the first; sleeps while nothing is held.
fn wake_flusher() {
    static THREAD: OnceLock<std::thread::Thread> = OnceLock::new();
    THREAD
        .get_or_init(|| {
            std::thread::Builder::new()
                .name("answers of files".into())
                .spawn(|| loop {
                    let now = Instant::now();
                    let mut wait: Option<Duration> = None;
                    for (_, inbox) in INBOXES.lock().unwrap().iter_mut() {
                        if inbox.answers.has_ready() && flush(inbox, now) {
                            let due = inbox.answers.deadline().map(|d| d.saturating_duration_since(now)).unwrap_or(queue::FLUSH_AFTER);
                            wait = Some(wait.map_or(due, |w| w.min(due)).max(Duration::from_millis(2)));
                        }
                    }
                    match wait {
                        Some(wait) => std::thread::park_timeout(wait),
                        None => std::thread::park(), // an answer made after this look has left its wake-up: the park returns at once
                    }
                })
                .expect("the thread of the answers")
                .thread()
                .clone()
        })
        .unpark();
}

/// The file `seq` of the viewer on `key` ( `id` ) is saved, or failed: its answer is settled, and goes if the queue lets it.
fn settle(key: usize, id: u64, seq: u64, state: State) {
    let held = {
        let mut all = INBOXES.lock().unwrap();
        match all.iter_mut().find(|(k, i)| *k == key && i.id == id) {
            Some((_, inbox)) => {
                inbox.answers.settle(seq, state);
                flush(inbox, Instant::now())
            }
            None => false, // the viewer left, or the group was cancelled: nobody waits for it
        }
    };
    if held {
        wake_flusher();
    }
}

/// A half written file, taken out of its inbox: removed - out of the lock - as `remove` says.
struct Half {
    file: Arc<File>,
    path: PathBuf,
    user: bool,
}

impl Half {
    fn remove(self) {
        drop(self.file);
        remove(&self.path, self.user);
    }
}

/// The file being written, if one is, left in `incoming` as `next`.
fn take_writing(incoming: &mut Incoming, next: Incoming) -> Option<Half> {
    match std::mem::replace(incoming, next) {
        Incoming::Writing { file, path, user, .. } => Some(Half { file, path, user }),
        _ => None,
    }
}

/// The inbox of the viewer on `conn`, made with its first file; `viewer` is the viewer, for the thread that sends the answers held for company.
fn inbox_or_new<'a>(all: &'a mut Vec<(usize, Inbox)>, conn: &Connection, viewer: Arc<Connection>) -> &'a mut Inbox {
    let at = match all.iter().position(|(c, _)| *c == key(conn)) {
        Some(at) => at,
        None => {
            all.push((key(conn), Inbox { id: INBOX_IDS.fetch_add(1, Ordering::Relaxed), current: Incoming::None, answers: Answers::default(), conn: viewer }));
            all.len() - 1
        }
    };
    &mut all[at].1
}

fn on_metadata(meta: &mut FileTransfer_Metadata, conn: &Connection, _actor: &Actor0) {
    let Some(viewer) = crate::session::viewer(conn) else { return };
    let who = Who::of(conn);
    let given = meta.filename.as_deref().unwrap_or_default();
    let permitted = crate::session::controls(conn) && crate::session::allowed().files;
    // the book of the answers, under the lock; the disk is touched out of it - a slow one holds up this viewer alone
    let mut half = None;
    let (seq, id) = {
        let mut all = INBOXES.lock().unwrap();
        let inbox = inbox_or_new(&mut all, conn, viewer);
        // a file that has no `Done` when the next one begins: the page broke the order - that file fails, the next goes on
        if let Incoming::Writing { path, written, seq, .. } = &inbox.current {
            filelog::event(&who, Act::Refused, "📥", Tone::Bad, format!("sent the file {} ( {written} bytes ) and no end of it before the next file: it is removed", path.display()));
            let seq = *seq;
            half = take_writing(&mut inbox.current, Incoming::None);
            inbox.answers.settle(seq, State::Failed(Fail::kind(FileTransfer_Error_Kind::PROTOCOL_ERROR)));
        }
        let seq = match inbox.answers.begin(meta.size) {
            Begin::Slot(seq) => seq,
            Begin::Rejected => {
                inbox.current = Incoming::Dropping;
                let (files, bytes) = inbox.answers.unanswered();
                filelog::refused(&who, "📥", format!("sent the file {} ( {} bytes ): refused - more than {} files or {} bytes without an answer ( {files} files, {bytes} bytes )", safe_name(given), meta.size, queue::FILES, queue::BYTES));
                if flush(inbox, Instant::now()) {
                    wake_flusher();
                }
                drop(all);
                half.map(Half::remove);
                return;
            }
            Begin::Muted => {
                inbox.current = Incoming::Dropping;
                drop(all);
                half.map(Half::remove);
                return;
            }
        };
        if permitted {
            inbox.current = Incoming::Opening;
        } else {
            let why = if !crate::session::allowed().files { "files are denied ( --deny files )" } else { "the viewer does not control the machine" };
            filelog::refused(&who, "📥", format!("sent the file {given} ( {} bytes ): refused - {why}", meta.size));
            inbox.current = Incoming::Dropping;
            inbox.answers.settle(seq, State::Failed(Fail::kind(FileTransfer_Error_Kind::PERMISSION_DENIED)));
            if flush(inbox, Instant::now()) {
                wake_flusher();
            }
        }
        (seq, inbox.id)
    };
    if let Some(half) = half {
        half.remove();
    }
    if !permitted {
        return;
    }
    // the page says that this is the last file of its group: a real drop on a program does not wait for more
    if meta.following_hasValue() && meta.following() == 0 {
        with_landing(conn, |d| {
            if let Some(plan) = &mut d.plan {
                plan.ends = true;
            }
        });
    }
    let made = if meta.clipboard() {
        with_landing(conn, |d| d.begin(meta.size, false)).and_then(|_| paste_folder()).and_then(|folder| create_under(&folder, given)).map(|(file, path)| (file, path, false))
    } else {
        open_dropped(conn, given, meta.size)
    };
    let made = made.map_err(|e| {
        filelog::refused(&who, "📥", format!("sent the file {} ( {} bytes ): cannot create it: {e}", safe_name(given), meta.size));
        Fail::of(&e)
    });
    let mut all = INBOXES.lock().unwrap();
    let inbox = all.iter_mut().find(|(k, i)| *k == key(conn) && i.id == id).map(|(_, i)| i);
    match (made, inbox) {
        (Ok((file, path, user)), Some(inbox)) => {
            filelog::event(&who, Act::Other, "📥", Tone::News, format!("sends {} ( {} bytes ): receiving", path.display(), meta.size));
            inbox.current = Incoming::Writing { file: Arc::new(file), path, written: 0, size: meta.size, user, seq };
        }
        (Err(fail), Some(inbox)) => {
            inbox.current = Incoming::Dropping;
            inbox.answers.settle(seq, State::Failed(fail));
            if flush(inbox, Instant::now()) {
                wake_flusher();
            }
        }
        // the viewer left while its file was made: nobody waits for it
        (Ok((file, path, user)), None) => {
            drop(all);
            Half { file: Arc::new(file), path, user }.remove();
        }
        (Err(_), None) => {}
    }
}

fn on_data(data: &mut FileTransfer_Data, conn: &Connection, _actor: &Actor0) {
    let bytes = data.data.as_deref().unwrap_or_default();
    // under the lock: which file it is, and that it takes this many bytes more; the write is out of it
    let (file, seq) = {
        let mut all = INBOXES.lock().unwrap();
        let Some(inbox) = inbox_of(&mut all, conn) else { return };
        match &mut inbox.current {
            Incoming::Writing { file, written, size, seq, .. } => {
                // more than the page said it would send: the caps of a drop count the size said
                if *written + bytes.len() as u64 > *size {
                    let seq = *seq;
                    drop(all);
                    return failed(conn, seq, &std::io::Error::new(std::io::ErrorKind::InvalidData, "more bytes than the file said"));
                }
                *written += bytes.len() as u64; // the connection receives one pack at a time: nothing is written between this and the write
                (file.clone(), *seq)
            }
            Incoming::None | Incoming::Opening => {
                // no file begun, or one that is done: not the answer of any file, so none is sent; the rest is dropped
                inbox.current = Incoming::Dropping;
                return filelog::refused(&Who::of(conn), "📥", "sent file data and no file: dropped".into());
            }
            Incoming::Dropping => return,
        }
    };
    if let Err(e) = (&*file).write_all(bytes) {
        drop(file);
        failed(conn, seq, &e);
    }
}

/// The file `seq` of the viewer on `conn` failed as `error` says - the disk, or the page that sent more than it said: it is removed, its
/// answer is the failure.
fn failed(conn: &Connection, seq: u64, error: &std::io::Error) {
    let half = {
        let mut all = INBOXES.lock().unwrap();
        let Some(inbox) = inbox_of(&mut all, conn) else { return };
        let Incoming::Writing { path, written, seq: now, .. } = &inbox.current else { return };
        if *now != seq {
            return;
        }
        filelog::event(&Who::of(conn), Act::Refused, "📥", Tone::Bad, format!("could not write {} after {written} bytes: {error}", path.display()));
        let half = take_writing(&mut inbox.current, Incoming::Dropping);
        inbox.answers.settle(seq, State::Failed(Fail::of(error)));
        if flush(inbox, Instant::now()) {
            wake_flusher();
        }
        half
    };
    if let Some(half) = half {
        half.remove();
    }
}

fn on_done(_done: &mut FileTransfer_Done, conn: &Connection, _actor: &Actor0) {
    let mut all = INBOXES.lock().unwrap();
    let Some(inbox) = inbox_of(&mut all, conn) else { return };
    match std::mem::replace(&mut inbox.current, Incoming::None) {
        // a file that ends before all its bytes came is no file: it is removed and answered with an error - not saved as it is
        Incoming::Writing { file, path, written, size, user, seq } if written < size => {
            filelog::event(&Who::of(conn), Act::Refused, "📥", Tone::Bad, format!("sent {} ( {written} of {size} bytes ) and said it is done: it is removed", path.display()));
            inbox.answers.settle(seq, State::Failed(Fail::kind(FileTransfer_Error_Kind::PROTOCOL_ERROR)));
            if flush(inbox, Instant::now()) {
                wake_flusher();
            }
            drop(all);
            Half { file, path, user }.remove();
        }
        // the file goes to the disk on a thread of its own: the receiving of the connection does not wait for the disk, and the next file
        // is received while this one is saved
        Incoming::Writing { file, path, written, user, seq, .. } => {
            with_landing(conn, |d| {
                d.last = Instant::now();
                if let Some(plan) = &mut d.plan {
                    plan.pending += 1;
                    plan.last = d.last;
                }
            });
            let who = Who::of(conn);
            let (id, viewer) = (inbox.id, inbox.conn.clone());
            drop(all);
            spawn_or_run("save a file", move || {
                let saved = file.sync_all();
                let key = key(&viewer);
                with_landing_if(key, |d| {
                    if let Some(plan) = &mut d.plan {
                        plan.pending = plan.pending.saturating_sub(1);
                        plan.last = Instant::now();
                        plan.successes += saved.is_ok() as u32;
                    }
                });
                match saved {
                    Ok(()) => {
                        filelog::event(&who, Act::Received(written), "📥", Tone::Good, format!("received {} ( {written} bytes ): done", path.display()));
                        settle(key, id, seq, State::Saved);
                    }
                    Err(e) => {
                        filelog::event(&who, Act::Refused, "📥", Tone::Bad, format!("could not save {} ( {written} bytes ): {e}", path.display()));
                        drop(file);
                        remove(&path, user);
                        settle(key, id, seq, State::Failed(Fail::of(&e)));
                    }
                }
                // the last file of a real drop is saved: the drop goes on without the quiet that is waited for when the page did not say it
                end_real_drop_if_last(key);
            });
        }
        // a file that failed, or a stray `Done`: no answer - the file was answered when it failed
        Incoming::Dropping => inbox.current = Incoming::Dropping,
        // a `Done` of a file that is still being made cannot come: the connection receives one pack at a time
        Incoming::Opening => inbox.current = Incoming::Opening,
        Incoming::None => {}
    }
}

/// `work` on a thread of its own; when the system gives none, on this one: what it settles is not lost.
fn spawn_or_run(name: &str, work: impl FnOnce() + Send + 'static) {
    let slot = Arc::new(Mutex::new(Some(work)));
    let given = slot.clone();
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        let work = given.lock().unwrap().take();
        if let Some(work) = work {
            work();
        }
    });
    if spawned.is_err() {
        let work = slot.lock().unwrap().take();
        if let Some(work) = work {
            work();
        }
    }
}

/// The page stopped the transfer, or failed to save the file of the machine.
fn on_error(error: FileTransfer_Error, conn: &Connection, _actor: &Actor0) {
    let kind = error.kind();
    let cancelled = kind == FileTransfer_Error_Kind::CANCELED;
    // an `Error` that is no `CANCELED` answers the oldest file the machine sent: that file failed, the others go on
    if !cancelled {
        let failed = with_window(key(conn), |w| w.answer_err()).flatten();
        if let Some(file) = failed {
            filelog::event(&Who::of(conn), Act::Refused, "📤", Tone::Warn, format!("did not save {} ( {} ): the files after it go on", file.name, why(kind)));
            wake_sender(key(conn));
            return;
        }
    }
    let mut half = None;
    {
        let mut all = INBOXES.lock().unwrap();
        if let Some(inbox) = inbox_of(&mut all, conn) {
            if let Incoming::Writing { path, written, seq, .. } = &inbox.current {
                let (seq, line) = (*seq, format!("stopped the transfer of {} after {written} bytes ( {} ): the half file is removed", path.display(), why(kind)));
                filelog::event(&Who::of(conn), Act::Refused, "📁", Tone::Warn, line);
                // the page gave this file up itself: no answer is owed for it
                if !cancelled {
                    inbox.answers.forget(seq);
                }
            }
            if cancelled || matches!(inbox.current, Incoming::Writing { .. }) {
                half = take_writing(&mut inbox.current, Incoming::Dropping);
            }
            if cancelled {
                inbox.answers.clear();
            }
        }
    }
    if let Some(half) = half {
        half.remove();
    }
    if cancelled {
        // the group ends: the sender stops first, then no answer is awaited for the files it sent
        if cancel_outgoing(conn, false) {
            filelog::event(&Who::of(conn), Act::Refused, "📁", Tone::Warn, format!("did not take the file that was sent to it ( {} )", why(kind)));
        }
        with_window(key(conn), |w| w.clear());
    }
}

/// A file of ours removed - as the user of the console when it was made so.
fn remove(path: &Path, user: bool) {
    let _ = if user { crate::os::files::as_user(|| std::fs::remove_file(path)) } else { std::fs::remove_file(path) };
}

/// The longest name of a file: 255 UTF-16 units on Windows, 255 bytes elsewhere.
fn name_len(name: &str) -> usize { if cfg!(windows) { name.encode_utf16().count() } else { name.len() } }

/// `stem (n)ext`, the stem cut so that the name is no longer than the file system takes - a name of the longest the page may give
/// is no more than `MAX_PART` ( 250 bytes ), and ` (999)` and the extension come after it.
fn numbered(stem: &str, n: u32, ext: &str) -> String {
    let tail = format!(" ({n}){ext}");
    let mut stem = stem.to_string();
    while name_len(&stem) + name_len(&tail) > 255 && stem.pop().is_some() {}
    format!("{stem}{tail}")
}

/// `name`, or `name (2)`, `name (3)`… - the first no file in `folder` has.
fn create_new(folder: &Path, name: &str) -> std::io::Result<(File, PathBuf)> {
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    };
    for n in 1..1000 {
        let path = if n == 1 { folder.join(name) } else { folder.join(numbered(stem, n, ext)) };
        match File::options().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((file, path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
}

// ── a paste of files from the page ──

/// The folder of the paste the files of the page go to now; None - the next file of a paste begins a new one.
static PASTE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Where pastes are kept: of the user that runs the program, else - the worker of the service, run by the system - a folder every user
/// reads, so the Explorer of the user copies from it. Where users share the temporary folder ( Linux ) the folder is the user's own, by its
/// number: no name another user can guess and make first, with a link or as its own.
fn pastes() -> PathBuf {
    #[cfg(windows)]
    if crate::session::autostart() {
        if let Some(data) = std::env::var_os("ProgramData") {
            return PathBuf::from(data).join("AdHoc RemoteDesk").join("pasted");
        }
    }
    #[cfg(unix)]
    {
        // SAFETY: `geteuid` takes nothing and cannot fail.
        let user = unsafe { libc::geteuid() };
        return std::env::temp_dir().join(format!("AdHoc RemoteDesk pasted {user}"));
    }
    #[cfg(not(unix))]
    std::env::temp_dir().join("AdHoc RemoteDesk pasted")
}

/// `folder` made - for its owner alone, 0700, where the system has modes - or, if it is there, checked: a folder, no link, of the user that
/// runs the program, that no other user reaches. Err - it is not: another user made it first.
fn private_folder(folder: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
        match std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        let meta = std::fs::symlink_metadata(folder)?;
        // SAFETY: `geteuid` takes nothing and cannot fail.
        if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the folder of the pastes is not the user's own"));
        }
        if meta.permissions().mode() & 0o077 != 0 {
            std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        // the folder of the service in ProgramData: the system and the administrators write it, the users read it - what the Explorer of
        // a user copies is there -, and no user puts a link in it
        if crate::session::autostart() {
            if let Some(base) = folder.parent() {
                std::fs::create_dir_all(base)?;
                #[cfg(windows)]
                crate::os::service::protect_folder(base)?;
            }
        }
        std::fs::create_dir_all(folder)
    }
}

/// The folder of the paste now, made with its first file. The pastes before the last two are removed: what was pasted from them is
/// copied where the user pasted it.
fn paste_folder() -> std::io::Result<PathBuf> {
    let mut paste = PASTE.lock().unwrap();
    if let Some(folder) = &*paste {
        return Ok(folder.clone());
    }
    let all = pastes();
    private_folder(&all)?;
    let mut before: Vec<PathBuf> = std::fs::read_dir(&all)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    before.sort(); // named by the time: the oldest first
    for old in before.iter().rev().skip(2) {
        let _ = std::fs::remove_dir_all(old);
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let folder = all.join(format!("{stamp:015}"));
    std::fs::create_dir_all(&folder)?;
    *paste = Some(folder.clone());
    Ok(folder)
}

/// A file of a paste under `folder`, at the path the page gave - its folders made, none of them a link; no part of it leads out of
/// `folder`: a path with `..`, an absolute one, a drive, an empty part, or too deep is refused.
fn create_under(folder: &Path, given: &str) -> std::io::Result<(File, PathBuf)> {
    let parts = parts(given).map_err(invalid)?;
    let (last, dirs) = parts.split_last().expect("a path has a part");
    let mut dir = folder.to_path_buf();
    for part in dirs {
        dir.push(part);
        ensure_dir(&dir)?;
    }
    create_new(&dir, last)
}

fn invalid(why: &'static str) -> std::io::Error { std::io::Error::new(std::io::ErrorKind::InvalidInput, why) }

/// The page sent the files of its paste: what its user copied - `names`, one a line - goes on the clipboard of the machine, and the
/// paste of the page that follows puts them where the user of the machine works.
pub fn pasted(who: &Who, names: &str) {
    let Some(folder) = PASTE.lock().unwrap().take() else {
        return filelog::refused(who, "📋", "pasted files, and none came".into());
    };
    let paths: Vec<PathBuf> = names.lines().map(|n| folder.join(safe_name(n))).filter(|p| p.exists()).collect();
    if paths.is_empty() {
        return filelog::refused(who, "📋", "pasted files, and none came".into());
    }
    let list = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
    if crate::os::clip::set_files(&paths) {
        filelog::event(who, Act::Other, "📋", Tone::News, format!("pasted {} file(s) on the clipboard of this machine: {list}", paths.len()));
    } else {
        filelog::event(who, Act::Refused, "📋", Tone::Bad, format!("pasted files, and they did not go on the clipboard: they are in {}: {list}", folder.display()));
    }
}

/// The most characters of a part of a path, and parts in a path.
const MAX_PART: usize = 240;
const MAX_DEPTH: usize = 32;
/// The most files of what a viewer drops in one go: it ends with the next drop of the viewer, or when its transfers are idle for `IDLE`;
/// the most bytes of the files of one drop but the first - a file alone is of any size, the disk says when it is full.
const MAX_FILES: u32 = 100_000;
const MAX_BYTES: u64 = 1 << 40;
const IDLE: Duration = Duration::from_secs(30);

/// What hides a name from the eye of the user: the controls of ASCII, and the marks of the direction of the text, as in
/// `photo\u{202e}gpj.exe`, that show it as `photoexe.jpg`.
pub(crate) fn hidden(c: char) -> bool { c.is_ascii_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}') }

/// The last part of what the page named, made safe: see `segment`.
fn safe_name(name: &str) -> String { segment(name.rsplit(['/', '\\']).next().unwrap_or_default()) }

/// One part of a path, with what Windows does not take in a name replaced, what hides a name left out, no more than `MAX_PART`
/// characters ( and 250 bytes where the file systems count bytes ), its extension kept.
fn segment(part: &str) -> String {
    let mut safe: String = part.chars().filter(|c| !hidden(*c)).map(|c| if "<>:\"|?*".contains(c) { '_' } else { c }).collect();
    let fits = |s: &str| s.chars().count() <= MAX_PART && (cfg!(windows) || s.len() <= 250);
    if !fits(&safe) {
        let (stem, ext) = match safe.rfind('.') {
            Some(dot) if dot > 0 && safe[dot..].chars().count() <= 16 => (safe[..dot].to_string(), safe[dot..].to_string()),
            _ => (safe.clone(), String::new()),
        };
        let mut stem = stem;
        while !fits(&format!("{stem}{ext}")) && stem.pop().is_some() {}
        safe = format!("{stem}{ext}");
    }
    while safe.ends_with(['.', ' ']) {
        safe.pop();
    }
    if safe.is_empty() {
        return String::from("file");
    }
    if reserved(&safe) {
        safe.insert(0, '_');
    }
    safe
}

/// A name Windows takes for a device ( `CON`, `NUL.txt`, `COM1`, `COM\u{b9}`, `CONOUT$` ), whatever follows the first dot.
pub(crate) fn reserved(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") {
        return true;
    }
    // a port: COM or LPT and one digit - the superscript ones too
    let port = base.strip_prefix("COM").or_else(|| base.strip_prefix("LPT"));
    port.is_some_and(|n| {
        let mut chars = n.chars();
        matches!((chars.next(), chars.next()), (Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}'), None))
    })
}

/// The parts of a path the page gave, each made safe. Err - why it is no path of files: absolute, a drive, a part `.` or `..`,
/// an empty part, more than `MAX_DEPTH` parts.
fn parts(given: &str) -> Result<Vec<String>, &'static str> {
    let cleaned: String = given.chars().filter(|c| !hidden(*c)).collect();
    if cleaned.starts_with(['/', '\\']) {
        return Err("an absolute path");
    }
    let mut parts = Vec::new();
    for part in cleaned.split(['/', '\\']) {
        match part.trim_matches(' ') {
            "" => return Err("an empty part in the path"),
            "." | ".." => return Err("a . or .. in the path"),
            _ => {}
        }
        if parts.is_empty() && part.as_bytes().get(1) == Some(&b':') && part.as_bytes()[0].is_ascii_alphabetic() {
            return Err("a drive in the path");
        }
        parts.push(segment(part));
    }
    if parts.len() > MAX_DEPTH {
        return Err("a path too deep");
    }
    Ok(parts)
}

/// A link of the file system - a symlink, on Windows any reparse point ( a junction, a mount point ).
pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    meta.file_type().is_symlink()
}

/// `path` is a folder, no link.
pub fn plain_dir(path: &Path) -> bool { std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !is_link(&m)) }

/// `path` is a folder, made now if there is none. Err - it is a link, or a file.
fn ensure_dir(path: &Path) -> std::io::Result<()> {
    for _ in 0..2 {
        match std::fs::symlink_metadata(path) {
            Ok(m) if is_link(&m) => return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "a link in the path")),
            Ok(m) if m.is_dir() => return Ok(()),
            Ok(_) => return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "a file where a folder goes")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => match std::fs::create_dir(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            },
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
}

// ── a drop on the screen ──

/// What a viewer drops: the files after one another; the counts of them, the folders they go to.
struct Landing {
    /// The last file begun or done.
    last:   Instant,
    files:  u32,
    bytes:  u64,
    /// The top folder of a dropped folder as the page named it - the one made for it: it goes by another name when a folder of that
    /// name was there, once for all its files.
    tops:   HashMap<String, String>,
    /// The folder the files go to, from the drop point; None - the Downloads folder.
    target: Option<PathBuf>,
    /// The folder `DropAt` committed, until the first file of the drop takes it: valid for `IDLE`.
    lease:  Option<(PathBuf, Instant)>,
    /// A real drop on a program is waiting for its files, or has them coming: see `Plan`.
    plan:   Option<Plan>,
}

/// A real drop - `DropAt` with `commit` and `real`, on a program that is no folder: the files that follow are staged in a folder of
/// their own, and when they are all there the engine of `win/dragdrop.rs` drops them on the program at `at`, as the user's mouse would.
struct Plan {
    /// The viewer that dropped.
    who:       Who,
    at:        FractionalCoordinate,
    /// The program, for the log.
    label:     String,
    armed:     Instant,
    /// The folder of this drop, made with its first file.
    staging:   Option<PathBuf>,
    /// What is staged, as the engine takes it: the files and folders at the top of `staging`.
    tops:      Vec<PathBuf>,
    /// Files saved on the disk; files being synced to it.
    successes: u32,
    pending:   u32,
    /// The last file begun or done.
    last:      Instant,
    /// The page said that the file it began is the last of its group ( `Metadata.following` 0 ): the quiet is not waited for.
    ends:      bool,
}

/// The quiet after the last file that ends a real drop.
const QUIET: Duration = Duration::from_millis(1500);

impl Plan {
    fn new(who: Who, at: FractionalCoordinate, label: String, now: Instant) -> Self { Plan { who, at, label, armed: now, staging: None, tops: Vec::new(), successes: 0, pending: 0, last: now, ends: false } }

    /// The files are all there: one saved at least, none on its way - being written ( `writing` ) or synced - and, when the page sent
    /// nothing for `QUIET` or something else came first ( `next` ), the drop is over.
    fn complete(&self, now: Instant, writing: bool, next: bool) -> bool {
        self.successes >= 1 && self.pending == 0 && !writing && (next || self.ends || now.saturating_duration_since(self.last) >= QUIET)
    }

    /// Nothing came of it: no file within `IDLE` of the point, or none saved for `IDLE` since.
    fn stale(&self, now: Instant) -> bool {
        self.successes == 0 && now.saturating_duration_since(if self.staging.is_none() { self.armed } else { self.last }) > IDLE
    }
}

static LANDINGS: Mutex<Vec<(usize, Landing)>> = Mutex::new(Vec::new());

/// What the viewers drag files over now, by the address of the connection: a line of the log for each change.
static OVER: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());

impl Landing {
    fn new() -> Self { Landing { last: Instant::now(), files: 0, bytes: 0, tops: HashMap::new(), target: None, lease: None, plan: None } }

    /// The folder the next file of a real drop is staged in, `make`d with the first; None - no real drop is planned ( or the plan is
    /// stale: it is gone ).
    fn staging(&mut self, now: Instant, make: impl FnOnce() -> std::io::Result<PathBuf>) -> std::io::Result<Option<PathBuf>> {
        if self.plan.as_ref().is_some_and(|p| p.stale(now)) {
            self.plan = None;
        }
        let Some(plan) = &mut self.plan else { return Ok(None) };
        if plan.staging.is_none() {
            plan.staging = Some(make()?);
        }
        plan.last = now;
        Ok(plan.staging.clone())
    }

    /// `path`, a file staged now, is part of the real drop: its top file or folder is what the engine drops.
    fn staged(&mut self, path: &Path) {
        let Some(plan) = &mut self.plan else { return };
        let Some(staging) = &plan.staging else { return };
        let Some(top) = path.strip_prefix(staging).ok().and_then(|rest| rest.components().next()) else { return };
        let top = staging.join(top);
        if !plan.tops.contains(&top) {
            plan.tops.push(top);
        }
    }

    /// The real drop, taken out if it is complete.
    fn take_complete(&mut self, now: Instant, writing: bool, next: bool) -> Option<Plan> {
        if self.plan.as_ref().is_some_and(|p| p.complete(now, writing, next)) {
            return self.plan.take();
        }
        if self.plan.as_ref().is_some_and(|p| p.stale(now)) {
            self.plan = None;
        }
        None
    }

    /// A file of `size` bytes begins: the caps, the idle time that ends a drop; `leased` - a file of a drop on the screen, that takes the
    /// folder a committed drop point chose.
    fn begin(&mut self, size: u64, leased: bool) -> std::io::Result<()> {
        if self.last.elapsed() > IDLE {
            self.files = 0;
            self.bytes = 0;
            self.tops.clear();
            self.target = None;
        }
        self.last = Instant::now();
        if let Some((path, at)) = leased.then(|| self.lease.take()).flatten() {
            if at.elapsed() <= IDLE {
                self.target = Some(path);
            }
        }
        if self.files >= MAX_FILES {
            return Err(invalid("more than 100000 files in one drop"));
        }
        if self.files > 0 && self.bytes.saturating_add(size) > MAX_BYTES {
            return Err(std::io::Error::new(std::io::ErrorKind::StorageFull, "more than 1 TiB in one drop"));
        }
        self.files += 1;
        self.bytes += size;
        Ok(())
    }
}

/// The drop of the viewer on `conn`.
fn with_landing<R>(conn: &Connection, f: impl FnOnce(&mut Landing) -> R) -> R { with_landing_of(key(conn), f) }

/// The drop of the viewer at `key`, if it is still there: a thread that goes on after the viewer left makes none.
fn with_landing_if(key: usize, f: impl FnOnce(&mut Landing)) {
    if let Some((_, landing)) = LANDINGS.lock().unwrap().iter_mut().find(|(c, _)| *c == key) {
        f(landing);
    }
}

/// The drop of the viewer whose connection is at `key`.
fn with_landing_of<R>(key: usize, f: impl FnOnce(&mut Landing) -> R) -> R {
    let mut drops = LANDINGS.lock().unwrap();
    let at = match drops.iter().position(|(c, _)| *c == key) {
        Some(at) => at,
        None => {
            drops.push((key, Landing::new()));
            drops.len() - 1
        }
    };
    f(&mut drops[at].1)
}

/// A file dropped on the screen, of `size` bytes: in the folder the drop point chose, else in Downloads. Named with a `/`, it is a file
/// of a folder dropped: its folders are made under the target, and the top one goes by another name if one of that name is there.
/// Returns the file, its path, and whether it was made as the user of the console. The state of the drop is read and written under its
/// lock; the disk - the folders, the file - is touched out of it.
fn open_dropped(conn: &Connection, given: &str, size: u64) -> std::io::Result<(File, PathBuf, bool)> {
    let (target, staged, mut tops) = with_landing(conn, |landing| -> std::io::Result<_> {
        landing.begin(size, true)?;
        // a real drop on a program: the files are staged, in a folder of their own
        let staged = landing.staging(Instant::now(), new_staging)?;
        Ok((landing.target.clone(), staged, std::mem::take(&mut landing.tops)))
    })?;
    let made = (|| -> std::io::Result<(File, PathBuf, bool)> {
        let (folder, user) = match (&staged, target) {
            (Some(staged), _) => (staged.clone(), false),
            (None, Some(path)) if plain_dir(&path) => (path, true),
            (None, Some(path)) => {
                filelog::event(&Who::of(conn), Act::Other, "📥", Tone::Warn, format!("chose {} for the files, and it is no folder any more: the files go to Downloads", path.display()));
                with_landing(conn, |landing| landing.target = None);
                (crate::os::files::downloads()?, crate::os::files::user_present())
            }
            // the Downloads folder of the user, written as the user: what it is - a redirection, a link - is for that user to make of it, not for
            // the system the worker of the service runs as
            (None, None) => (crate::os::files::downloads()?, crate::os::files::user_present()),
        };
        let mut make = || -> std::io::Result<(File, PathBuf)> {
            if given.contains(['/', '\\']) {
                let parts = parts(given).map_err(invalid)?;
                create_in_folder(&folder, &parts, &mut tops)
            } else {
                create_new(&folder, &safe_name(given))
            }
        };
        let (file, path) = if user { crate::os::files::as_user(make)? } else { make()? };
        Ok((file, path, user))
    })();
    with_landing(conn, |landing| {
        landing.tops = tops;
        if let (Ok((_, path, _)), true) = (&made, staged.is_some()) {
            landing.staged(path);
        }
    });
    made
}

/// Where the staged files of real drops are kept: beside the pastes, one folder of its own for each drop.
fn staging_root() -> PathBuf {
    let pastes = pastes();
    let name = pastes.file_name().map(|n| n.to_string_lossy().replace("pasted", "dropped")).unwrap_or_else(|| "dropped".into());
    pastes.with_file_name(name)
}

/// A new folder for the files of a real drop. The ones of more than a day ago, that no drop took, are removed.
fn new_staging() -> std::io::Result<PathBuf> {
    let root = staging_root();
    private_folder(&root)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    if let Ok(entries) = std::fs::read_dir(&root) {
        for entry in entries.filter_map(|e| e.ok()) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let made = name.strip_prefix("drop-").and_then(|n| n.split('-').next()).and_then(|n| n.parse::<u128>().ok());
            if made.is_some_and(|m| m + 24 * 3600 * 1000 < stamp) && !is_link_path(&entry.path()) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
    for n in 0..1000 {
        let folder = root.join(if n == 0 { format!("drop-{stamp}") } else { format!("drop-{stamp}-{n}") });
        match std::fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
}

fn is_link_path(path: &Path) -> bool { std::fs::symlink_metadata(path).map(|m| is_link(&m)).unwrap_or(true) }

/// A real drop is complete: the engine drops its staged files on the program, at once - it works on a thread of its own, and says how
/// it went. Windows only; elsewhere no drop is ever planned.
fn finish(plan: Plan) {
    let Some(staging) = plan.staging else { return };
    filelog::event(&plan.who, Act::Other, "🖱", Tone::News, format!("dropped files: the files for {} are all here: {} item(s) staged in {}", plan.label, plan.tops.len(), staging.display()));
    #[cfg(windows)]
    crate::os::dragdrop::drop_files(plan.who, plan.at, plan.label, staging, plan.tops);
    #[cfg(not(windows))]
    {
        let _ = (plan.at, plan.tops);
        filelog::event(&plan.who, Act::Other, "🖱", Tone::Warn, "dropped files: no real drop on this system: the files stay in the staging folder".into());
    }
}

/// Is a file of the viewer on `key` being written now?
fn writing(key: usize) -> bool { INBOXES.lock().unwrap().iter().any(|(c, i)| *c == key && matches!(i.current, Incoming::Opening | Incoming::Writing { .. })) }

/// The thread that ends the real drops: while a viewer has a plan it looks at the plans every quarter of a second, else it sleeps until
/// the next plan wakes it. Started with the first.
fn watch() {
    static THREAD: OnceLock<std::thread::Thread> = OnceLock::new();
    THREAD
        .get_or_init(|| {
            std::thread::Builder::new()
                .name("real drops".into())
                .spawn(|| loop {
                    let keys: Vec<usize> = LANDINGS.lock().unwrap().iter().filter(|(_, l)| l.plan.is_some()).map(|(k, _)| *k).collect();
                    if keys.is_empty() {
                        std::thread::park(); // a plan made after this look has left its wake-up: the park returns at once
                        continue;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                    for key in keys {
                        let writing = writing(key);
                        let done = LANDINGS.lock().unwrap().iter_mut().find(|(k, _)| *k == key).and_then(|(_, l)| l.take_complete(Instant::now(), writing, false));
                        if let Some(plan) = done {
                            finish(plan);
                        }
                    }
                })
                .expect("the thread of the real drops")
                .thread()
                .clone()
        })
        .unpark();
}

/// A file of a dropped folder: `parts` is its path in it - the top folder first. The top folder is made under `target`, named as the
/// page named it, else `name (2)`, `name (3)`…, the first no one has; all the files of it go to the one made ( `tops` ). The folders
/// below it are made as they come, none of them a link.
fn create_in_folder(target: &Path, parts: &[String], tops: &mut HashMap<String, String>) -> std::io::Result<(File, PathBuf)> {
    let (last, dirs) = parts.split_last().expect("a path has a part");
    let top = &dirs[0];
    let chosen = match tops.get(top) {
        Some(chosen) => chosen.clone(),
        None => {
            let mut made = None;
            for n in 1..1000 {
                let name = if n == 1 { top.clone() } else { numbered(top, n, "") };
                match std::fs::create_dir(target.join(&name)) {
                    Ok(()) => {
                        made = Some(name);
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => return Err(e),
                }
            }
            let chosen = made.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::AlreadyExists))?;
            tops.insert(top.clone(), chosen.clone());
            chosen
        }
    };
    let mut dir = target.join(chosen);
    ensure_dir(&dir)?;
    for part in &dirs[1..] {
        dir.push(part);
        ensure_dir(&dir)?;
    }
    create_new(&dir, last)
}

// ── the target of a drop ──

/// What is under a point of the screen, for the files dropped there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Downloads,
    /// The folder of a window of the file manager.
    #[cfg_attr(not(windows), allow(dead_code))] // only the probe of Windows tells it
    Folder,
    #[cfg_attr(not(windows), allow(dead_code))]
    Desktop,
    /// A program: the files go to Downloads.
    App,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub kind:  Kind,
    /// The folder the files go to: Folder and Desktop have one.
    pub path:  Option<PathBuf>,
    /// The name of the folder or the program, for the page to show.
    pub label: Option<String>,
}

impl Target {
    pub fn downloads() -> Self { Target { kind: Kind::Downloads, path: None, label: None } }
}

/// A name for the page to show: no controls and no marks of direction, at most 64 characters; None - nothing is left.
pub fn label_of(name: &str) -> Option<String> {
    let label: String = name.chars().filter(|c| !hidden(*c) && !c.is_control()).take(64).collect();
    let label = label.trim().to_string();
    (!label.is_empty()).then_some(label)
}

/// What is under `at` on the screen of the machine. Where the system can tell only the Downloads folder is answered.
fn probe(at: FractionalCoordinate) -> Target {
    #[cfg(windows)]
    return crate::os::droptarget::probe(at);
    #[cfg(not(windows))]
    {
        let _ = at;
        Target::downloads()
    }
}

/// A file of a real drop is saved: if it was the last the page said, and none is on its way, the drop goes on at once.
fn end_real_drop_if_last(key: usize) {
    if !LANDINGS.lock().unwrap().iter().any(|(k, l)| *k == key && l.plan.as_ref().is_some_and(|p| p.ends)) {
        return;
    }
    let writing = writing(key);
    let finished = LANDINGS.lock().unwrap().iter_mut().find(|(k, _)| *k == key).and_then(|(_, l)| l.take_complete(Instant::now(), writing, false));
    if let Some(plan) = finished {
        finish(plan);
    }
}

/// A point or a folder chosen after the files of a real drop: that drop is over - if its files are all there, it goes on.
fn end_real_drop(key: usize) {
    let finished = {
        let writing = writing(key);
        with_landing_of(key, |d| d.take_complete(Instant::now(), writing, true))
    };
    if let Some(plan) = finished {
        finish(plan);
    }
}

/// A new drop of the viewer at `key` is decided: its files go to `path` ( the lease of 30 seconds, from `now`, that the first file of
/// the drop takes ), else to Downloads; `plan` - a real drop on a program. Made by `DropAt` with `commit`, and by `DropInto`.
fn commit(key: usize, path: Option<PathBuf>, plan: Option<Plan>, now: Instant) {
    with_landing_of(key, |d| {
        d.files = 0; // a new drop: its files and bytes are counted anew
        d.bytes = 0;
        d.tops.clear(); // a folder of the name of one dropped before is a new one
        d.target = None;
        d.lease = path.map(|p| (p, now));
        d.plan = plan;
    });
}

/// The viewer on `conn` chose a folder of the machine for the files that follow ( `Viewer.DropInto` ): the same as a committed `DropAt`
/// on a folder - the files of the drop go there, the lease holds for the viewer alone. The caller has seen that it is a folder, no link.
pub fn drop_into(conn: &Connection, folder: PathBuf) {
    end_real_drop(key(conn));
    commit(key(conn), Some(folder), None, Instant::now());
}

/// A viewer drags files over the screen: what is under the point is told; with `commit` - the drop is at that point: its files go there.
fn on_drop_at(drop_at: Viewer_DropAt, conn: &Connection, _actor: &Actor0) {
    let who = Who::of(conn);
    if !crate::session::controls(conn) || !crate::session::allowed().files {
        return filelog::event(&who, Act::Other, "📥", Tone::Quiet, "a drop point is ignored: the viewer does not control, or files are not let".into());
    }
    end_real_drop(key(conn));
    let target = probe(drop_at.at());
    let mut told = Machine_DropTarget::default();
    told.set_kind(match target.kind {
        Kind::Downloads => Machine_DropTarget_Kind::DOWNLOADS,
        Kind::Folder => Machine_DropTarget_Kind::FOLDER,
        Kind::Desktop => Machine_DropTarget_Kind::DESKTOP,
        Kind::App => Machine_DropTarget_Kind::APP,
    });
    told.label = target.label.clone();
    if drop_at.commit() {
        let path = target.path.clone().filter(|_| matches!(target.kind, Kind::Folder | Kind::Desktop));
        // a real drop: on a program, when the viewer asks for it and the system can do it
        let real = drop_at.real() && cfg!(windows) && target.kind == Kind::App;
        let label = target.label.as_deref().map(|l| format!(" ( {l} )")).unwrap_or_default();
        if real {
            filelog::event(&who, Act::Other, "🖱", Tone::News, format!("dropped at {:?}{label}: the files that follow are staged, then dropped on the program as by the mouse", target.kind));
        } else {
            filelog::event(&who, Act::Other, "📥", Tone::News, format!("dropped at {:?}{label}: the files go to {}", target.kind, path.as_deref().map(|p| p.display().to_string()).unwrap_or_else(|| "Downloads".into())));
        }
        OVER.lock().unwrap().retain(|(k, _)| *k != key(conn));
        let plan = real.then(|| Plan::new(who.clone(), drop_at.at(), target.label.clone().unwrap_or_else(|| "the program".into()), Instant::now()));
        commit(key(conn), path, plan, Instant::now());
        if real {
            watch();
        }
    } else {
        // the point moves with the mouse: a line when what is under it changes, not for each step
        let over = format!("{:?}{}", target.kind, target.label.as_deref().map(|l| format!(" ( {l} )")).unwrap_or_default());
        let mut seen = OVER.lock().unwrap();
        if seen.iter().find(|(k, _)| *k == key(conn)).is_none_or(|(_, last)| *last != over) {
            seen.retain(|(k, _)| *k != key(conn));
            seen.push((key(conn), over.clone()));
            drop(seen);
            filelog::event(&who, Act::Other, "📥", Tone::Quiet, format!("drags files over {over}"));
        }
    }
    actor0::working::transmitter::send_machine_drop_target(told, conn);
}

pub(crate) fn send_kind(conn: &Connection, kind: FileTransfer_Error_Kind) { send_reply(conn, Reply::Failed(Fail::kind(kind))); }

/// The request failed as `e` says, before any file: the page is told by the kind of `e`.
fn send_kind_of(conn: &Connection, e: &std::io::Error) { send_reply(conn, Reply::Failed(Fail::of(e))); }

// ── from the machine ──

/// The page saved the files it was sent - the oldest ones: `count` of them, 1 where it says none ( the pages of 1.0 ).
fn on_success(success: FileTransfer_Success, conn: &Connection, _actor: &Actor0) {
    let saved = with_window(key(conn), |w| w.answer_ok(success.count.unwrap_or(1))).unwrap_or_default();
    if saved.is_empty() {
        return; // an answer for no file that was sent: nothing to count
    }
    let line = if saved.len() == 1 { "saved the file that was sent to it".to_string() } else { format!("saved the {} files that were sent to it", saved.len()) };
    filelog::event(&Who::of(conn), Act::Other, "📤", Tone::Good, line);
    wake_sender(key(conn));
}

fn on_chunk_sent(_data: &mut FileTransfer_Data, conn: &Connection, _actor: &Actor0) {
    let key = key(conn);
    if let Some(o) = OUTGOING.lock().unwrap().iter().find(|o| o.conn == key) {
        o.sent.fetch_add(1, Ordering::AcqRel);
        if let Some(sender) = o.sender.get() {
            sender.unpark();
        }
    }
}

/// A transfer to the page on `conn` begins, on a thread of its own that runs `send`. false - one is on its way there already, or the
/// system gives no thread: the page is told, it does not wait for what does not come.
fn outgoing(conn: Arc<Connection>, send: impl FnOnce(&Arc<Connection>, &Outgoing) + Send + 'static) -> bool {
    let transfer = {
        let mut outgoing = OUTGOING.lock().unwrap();
        let key = key(&conn);
        if outgoing.iter().any(|o| o.conn == key) {
            drop(outgoing);
            filelog::refused(&Who::of(&conn), "📤", "asked for a file: refused - a file is on its way to it already".into());
            send_kind(&conn, FileTransfer_Error_Kind::PROTOCOL_ERROR);
            return false;
        }
        let transfer = Arc::new(Outgoing { conn: key, cancel: AtomicBool::new(false), sent: AtomicU64::new(0), queued: AtomicU64::new(0), sender: OnceLock::new() });
        outgoing.push(transfer.clone());
        transfer
    };
    open_window(key(&conn));
    let (viewer, mine) = (conn.clone(), transfer.clone());
    let spawned = std::thread::Builder::new().name("files to the page".into()).spawn(move || {
        let _ = mine.sender.set(std::thread::current());
        send(&viewer, &mine);
        OUTGOING.lock().unwrap().retain(|o| !Arc::ptr_eq(o, &mine));
    });
    if let Err(e) = spawned {
        OUTGOING.lock().unwrap().retain(|o| !Arc::ptr_eq(o, &transfer));
        filelog::refused(&Who::of(&conn), "📤", format!("asked for a file: refused - no thread for it: {e}"));
        send_kind(&conn, FileTransfer_Error_Kind::IO_ERROR);
        return false;
    }
    true
}

/// The dialogs of the machine open for the viewers now, at the most `MAX_DIALOGS`: each waits for the user of the machine.
static DIALOGS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const MAX_DIALOGS: usize = 2;

/// A dialog open: given back when it is dropped.
struct Dialog;

impl Dialog {
    fn open() -> Option<Dialog> {
        (DIALOGS.fetch_add(1, Ordering::AcqRel) < MAX_DIALOGS).then_some(Dialog).or_else(|| {
            DIALOGS.fetch_sub(1, Ordering::AcqRel);
            None
        })
    }
}

impl Drop for Dialog {
    fn drop(&mut self) { DIALOGS.fetch_sub(1, Ordering::AcqRel); }
}

/// A page asks for a file: the user of the machine picks it - on a thread of its own, the dialog waits for the user. Only the viewer that
/// controls the machine asks: a dialog is on the screen of the machine, and a viewer that only watches does not put one there.
fn on_request(_request: &mut FileTransfer_RequestTransfer, conn: &Connection, _actor: &Actor0) {
    if !crate::session::allowed().files {
        filelog::refused(&Who::of(conn), "📤", "asked for a file of this machine: refused - files are denied ( --deny files )".into());
        return send_kind(conn, FileTransfer_Error_Kind::PERMISSION_DENIED);
    }
    if !crate::session::controls(conn) {
        filelog::refused(&Who::of(conn), "📤", "asked for a file of this machine: refused - the viewer does not control the machine".into());
        return send_kind(conn, FileTransfer_Error_Kind::PERMISSION_DENIED);
    }
    let Some(conn) = crate::session::viewer(conn) else { return };
    outgoing(conn, |conn, transfer| {
        let Some(_dialog) = Dialog::open() else {
            filelog::refused(&Who::of(conn), "📤", "asked for a file of this machine: refused - the dialogs of the machine are open already".into());
            return send_kind(conn, FileTransfer_Error_Kind::PROTOCOL_ERROR);
        };
        let picked = crate::os::files::pick();
        if transfer.cancel.load(Ordering::Acquire) {
            return; // the page gave it up while the user chose: it has its answer
        }
        match picked {
            Some(path) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                send_group(conn, transfer, vec![(path, name, 0)], false, false);
            }
            None => {
                filelog::event(&Who::of(conn), Act::Other, "📤", Tone::Quiet, "asked for a file of this machine: none was picked".into());
                send_kind(conn, FileTransfer_Error_Kind::CANCELED);
            }
        }
    });
}

/// The most files `walk` lists: one more than a group takes - `FETCH_FILES` -, so that a folder that has more is seen to have more.
const WALKED: usize = FETCH_FILES + 1;

/// The files of `paths` and of the folders among them: each with its path under the folder of `paths`, `/` between the parts,
/// and its size. A folder that cannot be read is left out; at most `WALKED` files.
pub fn walk(paths: &[PathBuf]) -> Vec<(PathBuf, String, u64)> {
    let mut files = Vec::new();
    let mut todo: Vec<(PathBuf, String)> = paths.iter().filter_map(|p| Some((p.clone(), p.file_name()?.to_string_lossy().into_owned()))).collect();
    todo.reverse();
    while let Some((path, name)) = todo.pop() {
        if files.len() >= WALKED {
            break;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
        if meta.is_dir() {
            let Ok(entries) = std::fs::read_dir(&path) else { continue };
            let mut inside: Vec<(PathBuf, String)> = entries.filter_map(|e| e.ok()).map(|e| (e.path(), format!("{name}/{}", e.file_name().to_string_lossy()))).collect();
            inside.sort();
            todo.extend(inside.into_iter().rev());
        } else if meta.is_file() {
            files.push((path, name, meta.len()));
        }
    }
    files
}

/// The page pastes the files copied on the machine: every file, of the folders too, one after another, each with its path.
pub fn send_clipboard(conn: Arc<Connection>, paths: Vec<PathBuf>) {
    outgoing(conn, move |conn, transfer| {
        // what the page sets on the clipboard of its session is the paths of any file: they are walked, opened and read as the user of the console
        // - the worker of the service, run by the system, can read what that user cannot
        let mut files = crate::os::files::as_user(|| Ok(walk(&paths))).unwrap_or_default();
        if files.len() > FETCH_FILES {
            filelog::refused(&Who::of(conn), "📋", format!("pastes the files copied here: more than {FETCH_FILES} files - the first {FETCH_FILES} go"));
            files.truncate(FETCH_FILES);
        }
        let bytes: u64 = files.iter().map(|(_, _, size)| size).sum();
        filelog::event(&Who::of(conn), Act::Other, "📋", Tone::News, format!("pastes the files copied here: {} file(s), {bytes} bytes", files.len()));
        send_group(conn, transfer, files, true, true);
    });
}

/// The most files one `Viewer.FetchRequest` takes, and one paste: as the files of a drop.
const FETCH_FILES: usize = 100_000;

/// The viewer asks for a file or a folder of the machine by its path ( `Viewer.FetchRequest` ): `resolve` finds it - on the thread of the
/// transfer, as the user of the console, none of its parts a link - and every file of it goes to the page, one after another, as the files of
/// a paste do but with `clipboard` false: a folder as `top/sub/file`, a file by its name. All is read as the user of the console.
/// false - a file is on its way to the page already.
pub fn send_fetch(conn: Arc<Connection>, resolve: impl FnOnce() -> std::io::Result<PathBuf> + Send + 'static) -> bool {
    outgoing(conn, move |conn, transfer| {
        let walked = resolve().and_then(|path| crate::os::files::as_user(|| Ok(walk(&[path]))));
        let files = match walked {
            Ok(files) => files,
            Err(e) => {
                filelog::refused(&Who::of(conn), "📂", format!("could not fetch: {e}"));
                return send_kind_of(conn, &e);
            }
        };
        let bytes: u64 = files.iter().map(|(_, _, size)| size).sum();
        if files.is_empty() {
            filelog::refused(&Who::of(conn), "📂", "could not fetch: no file there".into());
            return send_kind(conn, FileTransfer_Error_Kind::IO_ERROR);
        }
        // no cap of bytes: the page that takes the files says when its disk is full
        if files.len() > FETCH_FILES {
            filelog::refused(&Who::of(conn), "📂", format!("could not fetch: too many files - more than {FETCH_FILES}"));
            return send_kind(conn, FileTransfer_Error_Kind::PROTOCOL_ERROR);
        }
        filelog::event(&Who::of(conn), Act::Other, "📂", Tone::News, format!("fetches {} file(s), {bytes} bytes", files.len()));
        send_group(conn, transfer, files, false, true);
    })
}

/// How a file went to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sent {
    /// All of it, `Done` included.
    Done,
    /// This file failed: the Error is told, the group goes on.
    Failed,
    /// The group ends here.
    Stop,
}

/// The page that answers nothing for this long is gone: the group ends.
const ANSWER_WAIT: Duration = Duration::from_secs(60);

/// `Metadata.following` of the file `at` ( from 0 ) of a group of `total`: the files that come after it.
fn following(total: usize, at: usize) -> u32 { u32::try_from(total.saturating_sub(at + 1)).unwrap_or(u32::MAX) }

/// The files of a group to the page, one after another, each with the number of the files after it. The next goes without the answer
/// for the one before - until 64 files or 64 MiB wait for theirs. `files` is what was walked: its length is what `Metadata.following`
/// says, so a file that cannot be opened or read is still told, with an `Error` after its `Metadata`, and counted.
fn send_group(conn: &Arc<Connection>, transfer: &Outgoing, files: Vec<(PathBuf, String, u64)>, clipboard: bool, user: bool) {
    let total = files.len();
    for (at, (path, name, listed)) in files.into_iter().enumerate() {
        let following = following(total, at);
        if send_file(conn, &path, name, listed, following, clipboard, user, transfer) == Sent::Stop {
            // `following` said more: say so, and the page that waits for them is told by the end of the group
            if following > 0 {
                filelog::event(&Who::of(conn), Act::Other, "📤", Tone::Quiet, format!("the group ends before its last file: {following} file(s) that `following` counted are not sent"));
            }
            break;
        }
    }
}

/// Sends with `send` until the transport takes it. false - the transfer stopped, or the connection is gone, first.
fn send_waiting(conn: &Connection, cancel: &AtomicBool, mut send: impl FnMut() -> bool) -> bool {
    while !send() {
        if cancel.load(Ordering::Acquire) || conn.ext_connection().is_none() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

/// One file to the page, named `name` ( `listed` bytes when it was walked ), with `following` files after it in its group; `clipboard` -
/// of a paste; `user` - opened as the user of the console, a file the viewer named.
fn send_file(conn: &Arc<Connection>, path: &Path, name: String, listed: u64, following: u32, clipboard: bool, user: bool, transfer: &Outgoing) -> Sent {
    let cancel = &transfer.cancel;
    let who = Who::of(conn);
    let open = || conn.ext_connection().is_some();
    let meta = |size: u64| {
        let mut meta = FileTransfer_Metadata::default();
        meta.filename = Some(name.clone());
        meta.size = size;
        meta.set_clipboard(clipboard);
        meta.set_following(following);
        meta
    };
    let opened = if user { crate::os::files::as_user(|| File::open(path)) } else { File::open(path) };
    let file = match opened {
        Ok(f) => f,
        Err(e) => {
            // the page is told in order: the file, then why it comes no further; `following` counted it
            filelog::event(&who, Act::Refused, "📤", Tone::Bad, format!("could not open {} to send it: {e}", path.display()));
            let told = send_waiting(conn, cancel, || actor0::working::transmitter::send_file_transfer_metadata(meta(listed), conn))
                && send_waiting(conn, cancel, || send_reply(conn, Reply::Failed(Fail::of(&e))));
            return if told { Sent::Failed } else { Sent::Stop };
        }
    };
    let size = file.metadata().map(|m| m.len()).unwrap_or(listed);

    // the window: not more than 64 files or 64 MiB without an answer of the page
    // the window is the page's: gone with it - a viewer that left ends the group
    let key = key(conn);
    let Some(answered) = with_window(key, |w| w.answered()) else { return Sent::Stop };
    let (mut seen, mut since) = (answered, Instant::now());
    while with_window(key, |w| !w.fits(size)) == Some(true) {
        if cancel.load(Ordering::Acquire) || !open() {
            filelog::event(&who, Act::Refused, "📤", Tone::Warn, format!("no longer waits for {}", path.display()));
            return Sent::Stop;
        }
        std::thread::park_timeout(Duration::from_millis(100)); // an answer wakes it, and the cancel
        let now = with_window(key, |w| w.answered()).unwrap_or(seen);
        if now != seen {
            (seen, since) = (now, Instant::now());
        } else if since.elapsed() >= ANSWER_WAIT {
            filelog::event(&who, Act::Refused, "📤", Tone::Bad, format!("was not sent {}: the page answers no file for {} s - the group ends", path.display(), ANSWER_WAIT.as_secs()));
            with_window(key, |w| w.clear());
            send_kind(conn, FileTransfer_Error_Kind::CANCELED);
            return Sent::Stop;
        }
    }
    filelog::event(&who, Act::Other, "📤", Tone::News, format!("is sent {} ( {size} bytes ): sending", path.display()));

    if cancel.load(Ordering::Acquire) || !open() {
        filelog::event(&who, Act::Refused, "📤", Tone::Warn, format!("no longer waits for {}", path.display()));
        return Sent::Stop;
    }
    let Some(serial) = with_window(key, |w| w.push(name.clone(), size)) else { return Sent::Stop };
    if !send_waiting(conn, cancel, || actor0::working::transmitter::send_file_transfer_metadata(meta(size), conn)) {
        filelog::event(&who, Act::Refused, "📤", Tone::Bad, format!("was not sent {}: the connection takes no more", path.display()));
        return Sent::Stop;
    }

    // no more than `size` bytes: a file that grows while it goes is cut where it was, and one that shrinks ends where it ends
    let mut offset = 0u64;
    while offset < size {
        if cancel.load(Ordering::Acquire) || !open() {
            filelog::event(&who, Act::Refused, "📤", Tone::Warn, format!("was not sent all of {}: stopped at {offset} of {size} bytes", path.display()));
            return Sent::Stop;
        }
        if with_window(key, |w| w.has(serial)) != Some(true) {
            // the page failed this file before its end ( its disk is full ): its `Error` is its answer; no more data for it
            filelog::event(&who, Act::Refused, "📤", Tone::Warn, format!("was not sent all of {}: the page failed it at {offset} of {size} bytes", path.display()));
            return Sent::Failed;
        }
        if transfer.queued.load(Ordering::Relaxed).saturating_sub(transfer.sent.load(Ordering::Acquire)) >= AHEAD {
            std::thread::park_timeout(Duration::from_millis(100)); // a chunk sent wakes it, and the cancel; the time - for a link that closed
            continue;
        }
        let want = (CHUNK as u64).min(size - offset) as usize;
        let mut chunk = vec![0u8; want];
        let mut filled = 0;
        while filled < want {
            match read_at(&file, &mut chunk[filled..], offset + filled as u64) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => {
                    // the file is given up with an `Error` of ours: nobody answers it, the next file goes on
                    filelog::event(&who, Act::Refused, "📤", Tone::Bad, format!("was not sent {}: cannot read it at {offset} bytes: {e}", path.display()));
                    with_window(key, |w| w.remove(serial));
                    return if send_waiting(conn, cancel, || send_reply(conn, Reply::Failed(Fail::of(&e)))) { Sent::Failed } else { Sent::Stop };
                }
            }
        }
        if filled == 0 {
            // the file is shorter than the `Metadata` said: it ends where it ends - with an `Error` of ours, no `Done` for a file that is not all
            // there. Nobody answers that `Error`, the next file goes on
            filelog::event(&who, Act::Refused, "📤", Tone::Bad, format!("was not sent all of {}: it got shorter, {offset} of {size} bytes", path.display()));
            with_window(key, |w| w.remove(serial));
            let told = send_waiting(conn, cancel, || send_reply(conn, Reply::Failed(Fail::kind(FileTransfer_Error_Kind::IO_ERROR))));
            return if told { Sent::Failed } else { Sent::Stop };
        }
        chunk.truncate(filled);
        // the queue is full for a moment: the chunk is read again - the pack refused is gone
        if actor0::working::transmitter::send_file_transfer_data(FileTransfer_Data { data: Some(chunk) }, conn) {
            transfer.queued.fetch_add(1, Ordering::Relaxed);
            offset += filled as u64;
        } else {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    // the file counts as done before `Done` goes: the answer of the page can come at once
    with_window(key, |w| w.done(serial));
    if !send_waiting(conn, cancel, || actor0::working::transmitter::send_file_transfer_done(FileTransfer_Done, conn)) {
        return Sent::Stop;
    }
    filelog::event(&who, Act::Sent(offset), "📤", Tone::Good, format!("was sent {} ( {offset} bytes ): done", path.display()));
    Sent::Done
}

/// Bytes of `file` from `offset` on, wherever its cursor is.
fn read_at(file: &File, buffer: &mut [u8], offset: u64) -> std::io::Result<usize> {
    #[cfg(windows)]
    return std::os::windows::fs::FileExt::seek_read(file, buffer, offset);
    #[cfg(unix)]
    return std::os::unix::fs::FileExt::read_at(file, buffer, offset);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own under the temp directory, empty.
    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("adhoc-remotedesk-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A file of a paste stays under the folder of the paste, whatever its path says; the folders are walked back with `/` paths.
    #[test]
    fn a_paste_stays_in_its_folder() {
        let folder = scratch("paste");
        for (given, expected) in [("Copied/inner/a.txt", "Copied/inner/a.txt"), ("Copied\\b:c.txt", "Copied/b_c.txt")] {
            let (mut file, path) = create_under(&folder, given).unwrap();
            file.write_all(given.as_bytes()).unwrap();
            assert_eq!(path, expected.split('/').fold(folder.clone(), |p, part| p.join(part)), "{given}");
        }
        for hostile in ["../../escape.txt", "Copied/../../escape.txt", "/etc/passwd", "\\\\server\\share\\x", "C:\\x", "c:x", "a//b", "a/", ""] {
            assert!(create_under(&folder, hostile).is_err(), "{hostile}");
        }
        assert!(!folder.parent().unwrap().join("escape.txt").exists());
        let walked: Vec<(String, u64)> = walk(&[folder.join("Copied")]).into_iter().map(|(_, name, size)| (name, size)).collect();
        assert_eq!(walked, [("Copied/b_c.txt".to_string(), 14), ("Copied/inner/a.txt".to_string(), 18)]);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn names_are_made_safe() {
        assert_eq!(safe_name("a/b/c.txt"), "c.txt");
        assert_eq!(safe_name("a\\b\\c.txt"), "c.txt");
        assert_eq!(safe_name("ab\u{202e}gpj.exe"), "abgpj.exe"); // no right-to-left override to show it as abexe.jpg
        assert_eq!(safe_name("a\u{2066}b\u{2069}\u{202a}c\u{202d}.txt"), "abc.txt");
        assert_eq!(safe_name("a\u{0}b\tc\nd\u{7f}.txt"), "abcd.txt");
        assert_eq!(safe_name("a<b>:c\"|?*.txt"), "a_b__c____.txt");
        assert_eq!(safe_name("trailing. . "), "trailing");
        assert_eq!(safe_name(".."), "file");
        assert_eq!(safe_name(""), "file");
        assert_eq!(safe_name("\u{202e}"), "file");
        assert_eq!(safe_name("con.txt"), "_con.txt");
        assert_eq!(safe_name("LPT1"), "_LPT1");
        for device in ["CONIN$", "conout$.txt", "COM\u{b9}", "lpt\u{b3}.log", "COM0", "nul ", "Aux.tar.gz"] {
            assert!(reserved(device), "{device}");
            assert!(safe_name(device).starts_with('_'), "{device}");
        }
        for plain in ["COM", "COM10", "COMX", "CONSOLE", "LPT1a", "XCON", "com.txt", "CON_"] {
            assert!(!reserved(plain), "{plain}");
        }
        let long = format!("{}.tar.gz", "ы".repeat(300));
        let cut = safe_name(&long);
        assert!(cut.chars().count() <= MAX_PART && cut.ends_with(".gz"), "{cut}");
        assert_eq!(safe_name(&"a".repeat(240)).len(), 240);
        assert_eq!(safe_name(&"a".repeat(241)).len(), 240);
        assert!(safe_name(&format!("{}.txt", "b".repeat(500))).ends_with("b.txt"));
    }

    #[test]
    fn paths_are_taken_or_refused() {
        assert_eq!(parts("Dir/sub/a.txt").unwrap(), ["Dir", "sub", "a.txt"]);
        assert_eq!(parts("Dir\\a.txt").unwrap(), ["Dir", "a.txt"]);
        assert_eq!(parts("Di\u{202e}r/a\u{0}.txt").unwrap(), ["Dir", "a.txt"]);
        assert_eq!(parts("ab:c/d").unwrap(), ["ab_c", "d"].map(String::from)); // a colon in a name is no drive
        for hostile in ["..\\x", "a/../../b", "a/./b", "./a", "C:\\x", "C:/x", "z:x/y", "/abs", "\\abs", "\\\\?\\C:\\x", "a//b", "a/", "a/. /b", "a/.\u{202e}./b", ""] {
            assert!(parts(hostile).is_err(), "{hostile:?} was taken");
        }
        let deep = vec!["d"; MAX_DEPTH].join("/");
        assert_eq!(parts(&deep).unwrap().len(), MAX_DEPTH);
        assert!(parts(&format!("{deep}/x")).is_err());
    }

    #[test]
    fn labels_for_the_page() {
        assert_eq!(label_of("Photos").as_deref(), Some("Photos"));
        assert_eq!(label_of("  a\u{202e}b\u{1}c\n ").as_deref(), Some("abc"));
        assert_eq!(label_of(&"x".repeat(100)).unwrap().chars().count(), 64);
        assert_eq!(label_of("\u{202e}\u{1}"), None);
        assert_eq!(label_of(""), None);
    }

    /// The files of a dropped folder land together under one top folder; one of that name that is there already makes the top folder
    /// `name (2)`, once for the whole drop; a file is never written over another.
    #[test]
    fn a_dropped_folder_lands_together() {
        let target = scratch("folder-drop");
        std::fs::create_dir_all(target.join("Photos")).unwrap();
        std::fs::write(target.join("Photos").join("old.txt"), "old").unwrap();
        let mut tops = HashMap::new();
        let put = |given: &str, tops: &mut HashMap<String, String>| {
            let (mut file, path) = create_in_folder(&target, &parts(given).unwrap(), tops).unwrap();
            file.write_all(given.as_bytes()).unwrap();
            path.strip_prefix(&target).unwrap().to_string_lossy().replace('\\', "/")
        };
        assert_eq!(put("Photos/a.txt", &mut tops), "Photos (2)/a.txt");
        assert_eq!(put("Photos/sub/b.txt", &mut tops), "Photos (2)/sub/b.txt");
        assert_eq!(put("Photos/sub/deeper/c.txt", &mut tops), "Photos (2)/sub/deeper/c.txt");
        assert_eq!(put("Photos/a.txt", &mut tops), "Photos (2)/a (2).txt"); // never over a file
        assert_eq!(std::fs::read_to_string(target.join("Photos").join("old.txt")).unwrap(), "old");
        // another drop of the same folder: a new top folder
        let mut again = HashMap::new();
        assert_eq!(put("Photos/a.txt", &mut again), "Photos (3)/a.txt");
        // another folder, no clash
        assert_eq!(put("Music/x.mp3", &mut again), "Music/x.mp3");
        let _ = std::fs::remove_dir_all(&target);
    }

    #[test]
    fn the_caps_of_a_drop() {
        let mut landing = Landing::new();
        assert!(landing.begin(10, false).is_ok());
        landing.files = MAX_FILES;
        assert_eq!(landing.begin(1, false).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
        landing.files = 1;
        landing.bytes = MAX_BYTES - 10;
        assert!(landing.begin(10, false).is_ok());
        assert_eq!(landing.begin(1, false).unwrap_err().kind(), std::io::ErrorKind::StorageFull);
        // idle for more than 30 s: a new drop - the counts, the names of the folders, the target go
        landing.tops.insert("a".into(), "a (2)".into());
        landing.target = Some(PathBuf::from("x"));
        landing.last = Instant::now().checked_sub(IDLE + Duration::from_secs(1)).unwrap();
        assert!(landing.begin(1, false).is_ok());
        assert_eq!((landing.files, landing.bytes), (1, 1));
        assert!(landing.tops.is_empty() && landing.target.is_none());
        assert_eq!(send_kind_of(&invalid("x")), FileTransfer_Error_Kind::PROTOCOL_ERROR);
    }

    /// One file has no cap of bytes of its own - a disk image of 5 TiB is one file - the cap is of the files that follow it in a drop;
    /// a new drop ( `commit` ) counts anew.
    #[test]
    fn one_big_file_and_a_new_drop() {
        let mut landing = Landing::new();
        assert!(landing.begin(5 << 40, false).is_ok());
        assert_eq!(landing.begin(1, false).unwrap_err().kind(), std::io::ErrorKind::StorageFull);
        let key = 0x5EED_0001;
        with_landing_of(key, |d| {
            assert!(d.begin(MAX_BYTES, false).is_ok());
            assert!(d.begin(1, false).is_err());
        });
        commit(key, None, None, Instant::now());
        with_landing_of(key, |d| {
            assert_eq!((d.files, d.bytes), (0, 0));
            assert!(d.begin(MAX_BYTES, false).is_ok());
        });
        LANDINGS.lock().unwrap().retain(|(k, _)| *k != key);
    }

    /// The cap of files is of the files taken: `MAX_FILES` of them, the next is refused - not the last one.
    #[test]
    fn the_last_file_of_the_cap_is_taken() {
        let mut landing = Landing::new();
        landing.files = MAX_FILES - 1;
        assert!(landing.begin(1, false).is_ok());
        assert_eq!(landing.files, MAX_FILES);
        assert!(landing.begin(1, false).is_err());
    }

    /// A name with its suffix `( 2 )`, `( 3 )` stays in 255 bytes ( UTF-16 units on Windows ): the file is made, not refused for its name.
    #[test]
    fn a_numbered_name_stays_short() {
        let stem = "я".repeat(120);
        for n in [2, 9, 10, 99, 100, 12345] {
            let name = numbered(&stem, n, ".txt");
            assert!(name_len(&name) <= 255, "{n}: {}", name_len(&name));
            assert!(name.ends_with(&format!(" ({n}).txt")));
        }
        let long = "x".repeat(251);
        let name = numbered(&long, 2, ".txt");
        assert!(name_len(&name) <= 255 && name.ends_with(" (2).txt"), "{name}");
    }

    fn send_kind_of(e: &std::io::Error) -> FileTransfer_Error_Kind {
        match e.kind() {
            std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData => FileTransfer_Error_Kind::PROTOCOL_ERROR,
            _ => FileTransfer_Error_Kind::IO_ERROR,
        }
    }

    /// A committed drop point is taken by the first file of a drop, not by a paste, and only while it is fresh.
    #[test]
    fn a_committed_folder_is_taken_once() {
        let mut landing = Landing::new();
        landing.lease = Some((PathBuf::from("folder"), Instant::now()));
        landing.begin(1, false).unwrap(); // a paste
        assert!(landing.target.is_none() && landing.lease.is_some());
        landing.begin(1, true).unwrap();
        assert_eq!(landing.target.as_deref(), Some(Path::new("folder")));
        assert!(landing.lease.is_none());
        let mut stale = Landing::new();
        stale.lease = Some((PathBuf::from("folder"), Instant::now().checked_sub(IDLE + Duration::from_secs(1)).unwrap()));
        stale.begin(1, true).unwrap();
        assert!(stale.target.is_none());
    }

    /// A folder chosen by the page ( `DropInto` ) and a drop point committed on a folder ( `DropAt` ) both go through `commit`: the same
    /// lease, taken by the first file of a drop - not by a paste - and by the viewer that chose it alone, for `IDLE` from the choice.
    #[test]
    fn a_chosen_folder_is_the_lease_of_a_drop_point() {
        let (a, b) = (0xD0D0_0001usize, 0xD0D0_0002usize);
        let t0 = Instant::now();
        commit(a, Some(PathBuf::from("folder")), None, t0);
        with_landing_of(a, |d| {
            assert_eq!(d.lease, Some((PathBuf::from("folder"), t0)));
            assert!(d.target.is_none() && d.plan.is_none() && d.tops.is_empty());
            // what a drop before left: the names of its top folders, its target, its real drop - a new choice starts a new drop
            d.tops.insert("x".into(), "x (2)".into());
            d.target = Some(PathBuf::from("old"));
            d.plan = Some(Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "p".into(), t0));
        });
        commit(a, Some(PathBuf::from("new")), None, t0);
        with_landing_of(a, |d| assert!(d.tops.is_empty() && d.target.is_none() && d.plan.is_none() && d.lease.as_ref().unwrap().0 == Path::new("new")));
        // the viewer that did not choose gets nothing of it
        with_landing_of(b, |d| {
            d.begin(1, true).unwrap();
            assert!(d.target.is_none() && d.lease.is_none());
        });
        // a paste does not take it, the first file of the drop does, once
        with_landing_of(a, |d| {
            d.begin(1, false).unwrap();
            assert!(d.target.is_none() && d.lease.is_some());
            d.begin(1, true).unwrap();
            assert_eq!(d.target.as_deref(), Some(Path::new("new")));
            assert!(d.lease.is_none());
        });
        // more than IDLE after the choice: the files go to Downloads
        commit(a, Some(PathBuf::from("late")), None, t0.checked_sub(IDLE + Duration::from_secs(1)).unwrap());
        with_landing_of(a, |d| {
            d.target = None;
            d.begin(1, true).unwrap();
            assert!(d.target.is_none());
        });
        // no folder: the drop is for Downloads
        commit(a, None, None, t0);
        with_landing_of(a, |d| assert!(d.lease.is_none()));
        LANDINGS.lock().unwrap().retain(|(k, _)| *k != a && *k != b);
    }

    /// The plan of a real drop with a clock that is given: it waits for its files, ends after the quiet that follows a saved one, not
    /// while a file is written or synced, or at once when another point comes; it goes stale when nothing comes.
    #[test]
    fn a_real_drop_is_complete_when_quiet() {
        let t0 = Instant::now();
        let at = |ms: u64| t0 + Duration::from_millis(ms);
        let mut landing = Landing::new();
        assert_eq!(landing.staging(at(0), || unreachable!()).unwrap(), None); // no plan: Downloads as before
        landing.plan = Some(Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "Notepad".into(), t0));
        let staging = PathBuf::from("stage");
        assert_eq!(landing.staging(at(100), || Ok(staging.clone())).unwrap(), Some(staging.clone()));
        assert_eq!(landing.staging(at(200), || unreachable!()).unwrap(), Some(staging.clone())); // made once
        landing.staged(&staging.join("Folder").join("a.txt"));
        landing.staged(&staging.join("Folder").join("sub").join("b.txt"));
        landing.staged(&staging.join("c.txt"));
        landing.staged(Path::new("elsewhere/d.txt"));
        assert_eq!(landing.plan.as_ref().unwrap().tops, [staging.join("Folder"), staging.join("c.txt")]);
        // a file begun and none saved: not complete, however long
        assert!(landing.take_complete(at(10_000), false, false).is_none());
        let plan = landing.plan.as_mut().unwrap();
        plan.successes = 1;
        plan.last = at(300);
        assert!(landing.take_complete(at(1_700), false, false).is_none()); // 1.4 s quiet
        assert!(landing.take_complete(at(1_900), true, false).is_none()); // a file is being written
        landing.plan.as_mut().unwrap().pending = 1;
        assert!(landing.take_complete(at(5_000), false, false).is_none()); // a file is being synced
        landing.plan.as_mut().unwrap().pending = 0;
        let done = landing.take_complete(at(1_800), false, false).expect("1.5 s of quiet after a file saved");
        assert_eq!((done.label.as_str(), done.tops.len()), ("Notepad", 2));
        assert!(landing.plan.is_none());
        // another point of the viewer ends it at once, once a file was saved
        landing.plan = Some(Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "x".into(), t0));
        assert!(landing.take_complete(at(1), false, true).is_none());
        landing.plan.as_mut().unwrap().successes = 1;
        assert!(landing.take_complete(at(1), false, true).is_some());
        // no file comes within 30 s of the point, or none is saved: the plan is gone, and the files go to Downloads
        landing.plan = Some(Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "x".into(), t0));
        assert!(landing.take_complete(at(31_000), false, false).is_none() && landing.plan.is_none());
        landing.plan = Some(Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "x".into(), t0));
        assert_eq!(landing.staging(at(31_000), || unreachable!()).unwrap(), None);
    }

    /// No folder below a target is a link: a path through one is refused, and nothing is made through it.
    #[test]
    fn links_are_refused() {
        let target = scratch("links");
        let outside = scratch("links-outside");
        let link = target.join("Link");
        #[cfg(windows)]
        let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(&outside).output().map(|o| o.status.success()).unwrap_or(false);
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(&outside, &link).is_ok();
        if !made {
            println!("no link could be made here: skipped");
        } else {
            assert!(!plain_dir(&link));
            assert!(ensure_dir(&link).is_err());
            let mut tops = HashMap::new();
            tops.insert("Link".to_string(), "Link".to_string()); // a top folder that turned into a link between two files
            assert!(create_in_folder(&target, &parts("Link/x.txt").unwrap(), &mut tops).is_err());
            assert!(create_under(&target, "Link/y.txt").is_err());
            assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
            // a link that is the last part is no folder to enter, and no file to write: made new, never through it
            let (_, path) = create_under(&target, "Plain/z.txt").unwrap();
            assert!(path.ends_with("z.txt"));
            #[cfg(windows)]
            let _ = std::process::Command::new("cmd").args(["/C", "rmdir"]).arg(&link).output();
            #[cfg(unix)]
            let _ = std::fs::remove_file(&link);
        }
        assert!(plain_dir(&target));
        let _ = std::fs::remove_dir_all(&target);
        let _ = std::fs::remove_dir_all(&outside);
    }

    /// A folder walked: every file says how many follow it, the last says 0 - what the page needs to know where the folder ends.
    #[test]
    fn a_folder_counts_its_files_down_to_the_last() {
        let folder = scratch("following");
        for (name, body) in [("top/a.txt", "a"), ("top/sub/b.txt", "bb"), ("top/sub/deeper/c.txt", "ccc"), ("top/z.txt", "")] {
            let path = name.split('/').fold(folder.clone(), |p, part| p.join(part));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        }
        let files = walk(&[folder.join("top")]);
        let total = files.len();
        let told: Vec<(String, u32)> = files.iter().enumerate().map(|(at, (_, name, _))| (name.clone(), following(total, at))).collect();
        assert_eq!(told, [("top/a.txt".to_string(), 3), ("top/sub/b.txt".to_string(), 2), ("top/sub/deeper/c.txt".to_string(), 1), ("top/z.txt".to_string(), 0)]);
        assert_eq!(following(1, 0), 0);
        assert_eq!(following(0, 0), 0);
        assert_eq!(following(usize::MAX, 0), u32::MAX);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// A real drop whose page said that the last file is begun does not wait for the quiet: it ends when that file is saved - and not
    /// before another is still being written or saved.
    #[test]
    fn a_real_drop_ends_with_the_last_file_the_page_said() {
        let t0 = Instant::now();
        let mut plan = Plan::new(Who::named(1, "t"), FractionalCoordinate::default(), "p".into(), t0);
        plan.successes = 1;
        assert!(!plan.complete(t0, false, false)); // no word of the end, no quiet yet
        plan.ends = true;
        assert!(!plan.complete(t0, true, false)); // the last file is being written
        plan.pending = 1;
        assert!(!plan.complete(t0, false, false)); // a file is being synced
        plan.pending = 0;
        assert!(plan.complete(t0, false, false));
        plan.successes = 0; // nothing was saved: no drop
        assert!(!plan.complete(t0, false, false));
    }

    /// Not run by default: what the sync of each small file costs. `cargo test --release --lib -- --ignored sync_timing --nocapture`;
    /// `BROWSE_TEST_DIR` - where the files are made.
    #[test]
    #[ignore]
    fn sync_timing() {
        let base = std::env::var_os("BROWSE_TEST_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let dir = base.join(format!("sync-timing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let n = 1000;
        let data = vec![7u8; 4096];
        let write = |name: String| -> File {
            let mut f = File::options().write(true).create_new(true).open(dir.join(name)).unwrap();
            f.write_all(&data).unwrap();
            f
        };
        let t = Instant::now();
        for i in 0..n {
            drop(write(format!("plain-{i}")));
        }
        let plain = t.elapsed();
        let t = Instant::now();
        for i in 0..n {
            write(format!("serial-{i}")).sync_all().unwrap();
        }
        let serial = t.elapsed();
        let t = Instant::now();
        let threads: Vec<_> = (0..n).map(|i| { let f = write(format!("threads-{i}")); std::thread::spawn(move || f.sync_all().unwrap()) }).collect();
        for h in threads {
            h.join().unwrap();
        }
        let threaded = t.elapsed();
        println!("{n} files of 4 KiB: written and closed {plain:?}, each synced one after another {serial:?}, each synced on a thread of its own {threaded:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
