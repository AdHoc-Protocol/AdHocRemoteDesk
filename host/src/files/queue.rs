// The queue of a transfer: the files of a group go one after another without waiting for the answer of each. The rules, from the
// protocol ( `FileTransfer` ): the sender keeps at most `FILES` files and `BYTES` bytes without an answer; each file gets exactly one
// answer, in the order of the files - `Success` ( merged: `count` files ) or `Error`.
//
// Two ledgers, no I/O in them, so the rules can be tested with a clock that is given:
//   - `Window`: the files this machine sent to a page and the page has not answered ( the machine as sender );
//   - `Answers`: the files a page sent to this machine and this machine has not answered ( the machine as receiver ). A file is saved on
//     a thread of its own, so the answers are settled out of order and sent in order, the saved ones merged.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::gen::__::*;

/// The most files, and bytes, without an answer. A file alone goes whatever its size: the window only holds files beside another.
pub const FILES: usize = 64;
pub const BYTES: u64 = 64 << 20;
/// Saved files are answered together: at once when no other file is open, else after `FLUSH_FILES` of them or `FLUSH_AFTER`.
pub const FLUSH_FILES: usize = 16;
pub const FLUSH_AFTER: Duration = Duration::from_millis(20);

/// May a file of `size` bytes be sent, when `files` files of `bytes` bytes together have no answer?
pub fn fits(files: usize, bytes: u64, size: u64) -> bool { files == 0 || (files < FILES && bytes.saturating_add(size) <= BYTES) }

// ── the machine sends ──

/// A file sent to the page that the page has not answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flight {
    pub serial: u64,
    pub name:   String,
    pub size:   u64,
    /// `Done` is sent: the page may answer it. An answer before that is an answer for a file the page has not got whole.
    pub done:   bool,
}

#[derive(Debug, Default)]
pub struct Window {
    flights:  VecDeque<Flight>,
    bytes:    u64,
    serial:   u64,
    /// Answers taken so far: what the sender looks at to see that the page is still answering.
    answered: u64,
}

impl Window {
    #[cfg(test)]
    pub fn len(&self) -> usize { self.flights.len() }

    #[cfg(test)]
    pub fn bytes(&self) -> u64 { self.bytes }

    pub fn answered(&self) -> u64 { self.answered }

    /// May a file of `size` bytes begin now?
    pub fn fits(&self, size: u64) -> bool { fits(self.flights.len(), self.bytes, size) }

    /// A file of `size` bytes begins: its serial.
    pub fn push(&mut self, name: String, size: u64) -> u64 {
        self.serial += 1;
        self.bytes = self.bytes.saturating_add(size);
        self.flights.push_back(Flight { serial: self.serial, name, size, done: false });
        self.serial
    }

    /// `Done` of the file is sent.
    pub fn done(&mut self, serial: u64) {
        if let Some(f) = self.flights.iter_mut().find(|f| f.serial == serial) {
            f.done = true;
        }
    }

    /// The file is still waiting for its answer ( no answer took it, the sender did not give it up ).
    pub fn has(&self, serial: u64) -> bool { self.flights.iter().any(|f| f.serial == serial) }

    /// The sender gave the file up with an `Error` of its own: nobody answers it.
    pub fn remove(&mut self, serial: u64) -> bool {
        let Some(at) = self.flights.iter().position(|f| f.serial == serial) else { return false };
        let f = self.flights.remove(at).expect("it was found");
        self.bytes -= f.size;
        true
    }

    /// `Success` for `count` files: the oldest files that are done, no more than there are. Returns them.
    pub fn answer_ok(&mut self, count: u32) -> Vec<Flight> {
        let mut taken = Vec::new();
        while (taken.len() as u64) < count as u64 && self.flights.front().is_some_and(|f| f.done) {
            let f = self.flights.pop_front().expect("there is a front");
            self.bytes -= f.size;
            taken.push(f);
        }
        self.answered += taken.len() as u64;
        taken
    }

    /// `Error` that is no `CANCELED`: the oldest file failed. It may be the file that is still being sent: the sender sees it is gone.
    pub fn answer_err(&mut self) -> Option<Flight> {
        let f = self.flights.pop_front()?;
        self.bytes -= f.size;
        self.answered += 1;
        Some(f)
    }

    /// The group ended: no answer is owed or awaited.
    pub fn clear(&mut self) {
        self.flights.clear();
        self.bytes = 0;
        self.answered += 1;
    }
}

// ── the machine receives ──

/// Why a file failed, as the page is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fail {
    pub kind: FileTransfer_Error_Kind,
    pub code: Option<i32>,
}

impl Fail {
    pub fn kind(kind: FileTransfer_Error_Kind) -> Self { Fail { kind, code: None } }

    pub fn of(e: &std::io::Error) -> Self {
        let kind = match e.kind() {
            std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData => FileTransfer_Error_Kind::PROTOCOL_ERROR,
            std::io::ErrorKind::StorageFull => FileTransfer_Error_Kind::OUT_OF_DISK_SPACE,
            std::io::ErrorKind::PermissionDenied => FileTransfer_Error_Kind::PERMISSION_DENIED,
            _ => FileTransfer_Error_Kind::IO_ERROR,
        };
        Fail { kind, code: e.raw_os_error() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Being received or saved.
    Open,
    Saved,
    Failed(Fail),
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    size:  u64,
    state: State,
}

/// An answer to send.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// `Success` for this many files.
    Saved(u32),
    Failed(Fail),
}

/// What `Answers::begin` says of a file the page begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begin {
    /// The file has this serial.
    Slot(u64),
    /// More files or bytes than the window lets are without an answer: the file is answered with `PROTOCOL_ERROR` and the queue is
    /// muted until all that is owed is sent.
    Rejected,
    /// The queue is muted: the page is not heard until it is answered.
    Muted,
}

#[derive(Debug, Default)]
pub struct Answers {
    /// The serial of the first slot.
    base:        u64,
    slots:       VecDeque<Slot>,
    bytes:       u64,
    /// When the oldest answer that is ready and not sent became ready.
    ready_since: Option<Instant>,
    muted:       bool,
}

impl Answers {
    /// Files without an answer sent, and their bytes.
    pub fn unanswered(&self) -> (usize, u64) { (self.slots.len(), self.bytes) }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool { self.slots.is_empty() }

    #[cfg(test)]
    pub fn is_muted(&self) -> bool { self.muted }

    /// The page begins a file of `size` bytes.
    pub fn begin(&mut self, size: u64) -> Begin {
        if self.muted {
            return Begin::Muted;
        }
        if !fits(self.slots.len(), self.bytes, size) {
            // one answer, beyond the window: the queue is bounded whatever the page sends
            self.slots.push_back(Slot { size: 0, state: State::Failed(Fail::kind(FileTransfer_Error_Kind::PROTOCOL_ERROR)) });
            self.muted = true;
            return Begin::Rejected;
        }
        let serial = self.base + self.slots.len() as u64;
        self.slots.push_back(Slot { size, state: State::Open });
        self.bytes = self.bytes.saturating_add(size);
        Begin::Slot(serial)
    }

    /// The file `serial` is saved, or failed. A serial of a group that ended, or one settled already, is ignored.
    pub fn settle(&mut self, serial: u64, state: State) {
        let Some(at) = serial.checked_sub(self.base).and_then(|a| usize::try_from(a).ok()).filter(|a| *a < self.slots.len()) else { return };
        if self.slots[at].state == State::Open {
            self.slots[at].state = state;
        }
    }

    /// The page gave the file `serial` up with an `Error` of its own: it is not answered. Only the last file can be open.
    pub fn forget(&mut self, serial: u64) -> bool {
        if serial + 1 != self.base + self.slots.len() as u64 {
            return false;
        }
        match self.slots.back() {
            Some(s) if s.state == State::Open => {
                self.bytes -= s.size;
                self.slots.pop_back();
                true
            }
            _ => false,
        }
    }

    /// The group ended ( `CANCELED` ): nothing is owed; the files still being saved settle into nothing.
    pub fn clear(&mut self) {
        self.base += self.slots.len() as u64;
        self.slots.clear();
        self.bytes = 0;
        self.ready_since = None;
        self.muted = false;
    }

    fn ready(&self) -> usize { self.slots.iter().take_while(|s| s.state != State::Open).count() }

    /// When the answers that are ready must go, if they are held for company.
    pub fn deadline(&self) -> Option<Instant> { (self.ready() > 0).then(|| self.ready_since.map(|t| t + FLUSH_AFTER)).flatten() }

    /// Are there answers ready that are not sent?
    pub fn has_ready(&self) -> bool { self.ready() > 0 }

    /// Sends the answers that are ready in the order of the files, by `send` ( false: it was not taken - it stays and goes later ):
    /// the saved ones in a row go as one. They go at once when no file is open after them, or `FLUSH_FILES` are ready, or the
    /// oldest has been ready for `FLUSH_AFTER`; else they wait for the files that are on their way, to go with them.
    pub fn take(&mut self, now: Instant, send: &mut dyn FnMut(Reply) -> bool) {
        let mut ready = self.ready();
        if ready == 0 {
            self.ready_since = None;
            if self.slots.is_empty() {
                self.muted = false;
            }
            return;
        }
        let since = *self.ready_since.get_or_insert(now);
        if !(ready == self.slots.len() || ready >= FLUSH_FILES || now.saturating_duration_since(since) >= FLUSH_AFTER) {
            return;
        }
        while ready > 0 {
            let (reply, n) = match self.slots[0].state {
                State::Failed(f) => (Reply::Failed(f), 1),
                _ => {
                    let n = self.slots.iter().take(ready).take_while(|s| s.state == State::Saved).count();
                    (Reply::Saved(n as u32), n)
                }
            };
            if !send(reply) {
                return; // it goes at the next look
            }
            for _ in 0..n {
                let s = self.slots.pop_front().expect("ready slots are there");
                self.bytes -= s.size;
                self.base += 1;
            }
            ready -= n;
        }
        self.ready_since = None;
        if self.slots.is_empty() {
            self.muted = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bad(kind: FileTransfer_Error_Kind) -> State { State::Failed(Fail::kind(kind)) }

    fn flush(a: &mut Answers, now: Instant) -> Vec<Reply> {
        let mut sent = Vec::new();
        a.take(now, &mut |r| {
            sent.push(r);
            true
        });
        sent
    }

    #[test]
    fn the_window_lets_a_file_alone_and_holds_the_rest() {
        assert!(fits(0, 0, u64::MAX)); // a file alone goes, whatever its size
        assert!(fits(1, 0, BYTES));
        assert!(!fits(1, 1, BYTES));
        assert!(!fits(1, BYTES, 1));
        assert!(fits(FILES - 1, 0, 0));
        assert!(!fits(FILES, 0, 0));
        assert!(!fits(1, 0, BYTES + 1));
        assert!(!fits(1, u64::MAX, 0)); // no overflow
        let mut w = Window::default();
        assert!(w.fits(5 * BYTES));
        let a = w.push("a".into(), 40 << 20);
        assert!(!w.fits(30 << 20) && w.fits(24 << 20));
        let b = w.push("b".into(), 24 << 20);
        assert_eq!((w.len(), w.bytes()), (2, BYTES));
        assert!(!w.fits(1));
        // the answer for a file that is not done does not take it
        assert!(w.answer_ok(1).is_empty());
        w.done(a);
        let got = w.answer_ok(5); // more than there are done: only a
        assert_eq!(got.iter().map(|f| f.serial).collect::<Vec<_>>(), [a]);
        assert!(w.has(b) && !w.has(a));
        assert_eq!(w.bytes(), 24 << 20);
        assert!(w.fits(40 << 20));
        // the page fails the file that is still being sent: it is gone
        assert_eq!(w.answer_err().map(|f| f.serial), Some(b));
        assert!(!w.has(b) && w.len() == 0 && w.bytes() == 0);
        assert!(w.answer_err().is_none());
    }

    #[test]
    fn a_file_the_sender_gave_up_is_not_awaited() {
        let mut w = Window::default();
        let a = w.push("a".into(), 10);
        w.done(a);
        let b = w.push("b".into(), 20);
        assert!(w.remove(b) && !w.remove(b));
        assert_eq!((w.len(), w.bytes()), (1, 10));
        // the page answers a, and nothing is owed for b
        assert_eq!(w.answer_ok(2).len(), 1);
        assert_eq!(w.len(), 0);
        let c = w.push("c".into(), 1);
        w.clear();
        assert!(!w.has(c) && w.len() == 0);
    }

    /// Files saved one after another and answered one after another when no other is open: a lone file is never held.
    #[test]
    fn a_lone_file_is_answered_at_once() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let Begin::Slot(s) = a.begin(10) else { panic!() };
        assert!(flush(&mut a, t0).is_empty()); // still open
        a.settle(s, State::Saved);
        assert_eq!(flush(&mut a, t0), [Reply::Saved(1)]);
        assert!(a.is_empty() && a.deadline().is_none());
    }

    /// Saved files in a row make one answer; the answers go in the order of the files, though the files are saved out of order.
    #[test]
    fn saved_files_are_merged_and_in_order() {
        let t0 = Instant::now();
        let at = |ms| t0 + Duration::from_millis(ms);
        let mut a = Answers::default();
        let s: Vec<u64> = (0..5).map(|_| match a.begin(1) { Begin::Slot(s) => s, other => panic!("{other:?}") }).collect();
        // the third is saved first: nothing goes - the first is open
        a.settle(s[2], State::Saved);
        assert!(flush(&mut a, at(0)).is_empty());
        a.settle(s[1], State::Saved);
        assert!(flush(&mut a, at(1)).is_empty());
        assert_eq!(a.deadline(), None); // the head is open: nothing is ready
        a.settle(s[0], State::Saved);
        // three are ready, two are open: they wait for company, at most 20 ms
        assert!(flush(&mut a, at(2)).is_empty());
        assert_eq!(a.deadline(), Some(at(2) + FLUSH_AFTER));
        assert!(flush(&mut a, at(21)).is_empty());
        assert_eq!(flush(&mut a, at(22)), [Reply::Saved(3)]);
        assert_eq!(a.unanswered().0, 2);
        a.settle(s[3], State::Saved);
        a.settle(s[4], State::Saved);
        assert_eq!(flush(&mut a, at(23)), [Reply::Saved(2)]); // none is open: at once
        assert_eq!(a.unanswered(), (0, 0));
    }

    #[test]
    fn sixteen_ready_files_go_without_the_wait() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let s: Vec<u64> = (0..20).map(|_| match a.begin(1) { Begin::Slot(s) => s, other => panic!("{other:?}") }).collect();
        for n in &s[..15] {
            a.settle(*n, State::Saved);
        }
        assert!(flush(&mut a, t0).is_empty()); // 15 ready, 5 open
        a.settle(s[15], State::Saved);
        assert_eq!(flush(&mut a, t0), [Reply::Saved(16)]);
        assert_eq!(a.unanswered().0, 4);
    }

    /// A file that failed in the middle of the group: the files before it are answered, the error is its answer, the files after
    /// it go on - each one answer, in order.
    #[test]
    fn an_error_in_the_middle_fails_only_its_file() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let s: Vec<u64> = (0..5).map(|_| match a.begin(1) { Begin::Slot(s) => s, other => panic!("{other:?}") }).collect();
        a.settle(s[0], State::Saved);
        a.settle(s[1], State::Saved);
        a.settle(s[2], State::Failed(Fail { kind: FileTransfer_Error_Kind::OUT_OF_DISK_SPACE, code: Some(112) }));
        a.settle(s[3], State::Saved);
        a.settle(s[4], bad(FileTransfer_Error_Kind::PERMISSION_DENIED));
        assert_eq!(
            flush(&mut a, t0),
            [
                Reply::Saved(2),
                Reply::Failed(Fail { kind: FileTransfer_Error_Kind::OUT_OF_DISK_SPACE, code: Some(112) }),
                Reply::Saved(1),
                Reply::Failed(Fail::kind(FileTransfer_Error_Kind::PERMISSION_DENIED)),
            ]
        );
        assert!(a.is_empty());
    }

    /// An answer the transport did not take stays, and goes at the next look: none is lost, none is sent twice.
    #[test]
    fn an_answer_not_taken_goes_later() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let s: Vec<u64> = (0..3).map(|_| match a.begin(1) { Begin::Slot(s) => s, other => panic!("{other:?}") }).collect();
        a.settle(s[0], State::Saved);
        a.settle(s[1], bad(FileTransfer_Error_Kind::IO_ERROR));
        a.settle(s[2], State::Saved);
        let mut calls = 0;
        a.take(t0, &mut |_| {
            calls += 1;
            calls != 2 // the first goes, the second is refused
        });
        assert_eq!(a.unanswered().0, 2);
        assert!(a.deadline().is_some());
        assert_eq!(flush(&mut a, t0), [Reply::Failed(Fail::kind(FileTransfer_Error_Kind::IO_ERROR)), Reply::Saved(1)]);
    }

    /// The page sends more files than the window: the file is answered `PROTOCOL_ERROR`, the page is not heard until all is answered;
    /// the memory is bounded however many files come.
    #[test]
    fn a_hostile_page_is_bounded() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let mut open = Vec::new();
        for _ in 0..FILES {
            match a.begin(1) {
                Begin::Slot(s) => open.push(s),
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(a.begin(1), Begin::Rejected);
        for _ in 0..100_000 {
            assert_eq!(a.begin(1), Begin::Muted);
        }
        assert!(a.unanswered().0 <= FILES + 1);
        assert!(a.is_muted());
        // the open ones are saved: all is answered, in order, the error last
        for s in &open {
            a.settle(*s, State::Saved);
        }
        assert_eq!(flush(&mut a, t0), [Reply::Saved(FILES as u32), Reply::Failed(Fail::kind(FileTransfer_Error_Kind::PROTOCOL_ERROR))]);
        assert!(!a.is_muted() && a.is_empty());
        assert!(matches!(a.begin(1), Begin::Slot(_))); // heard again
        // bytes: 64 MiB in all
        let mut b = Answers::default();
        assert!(matches!(b.begin(40 << 20), Begin::Slot(_)));
        assert!(matches!(b.begin(24 << 20), Begin::Slot(_)));
        assert_eq!(b.begin(1), Begin::Rejected);
        let mut c = Answers::default();
        assert!(matches!(c.begin(5 * BYTES), Begin::Slot(_))); // a big file alone is no violation
    }

    /// A rejected file alone: the open slot count stays right, and the error goes at once.
    #[test]
    fn a_rejection_with_nothing_else_open_goes_at_once() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let Begin::Slot(s) = a.begin(BYTES) else { panic!() };
        assert_eq!(a.begin(1), Begin::Rejected);
        a.settle(s, State::Saved);
        assert_eq!(flush(&mut a, t0), [Reply::Saved(1), Reply::Failed(Fail::kind(FileTransfer_Error_Kind::PROTOCOL_ERROR))]);
    }

    /// `CANCELED` ends the group: what was owed is dropped, and the files still being saved settle into nothing - not into the files of
    /// the next group.
    #[test]
    fn a_cancelled_group_owes_nothing() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let Begin::Slot(old) = a.begin(5) else { panic!() };
        let Begin::Slot(old2) = a.begin(5) else { panic!() };
        a.settle(old2, State::Saved);
        a.clear();
        assert!(a.is_empty() && a.unanswered() == (0, 0));
        let Begin::Slot(new) = a.begin(5) else { panic!() };
        assert_ne!(old, new);
        a.settle(old, State::Saved); // a thread that finishes late
        a.settle(old2, bad(FileTransfer_Error_Kind::IO_ERROR));
        assert!(flush(&mut a, t0).is_empty());
        a.settle(new, State::Saved);
        assert_eq!(flush(&mut a, t0), [Reply::Saved(1)]);
    }

    /// The page gave the file in flight up with an `Error` of its own: no answer is owed for it, the answers of the others are in order.
    #[test]
    fn a_file_the_page_gave_up_is_not_answered() {
        let t0 = Instant::now();
        let mut a = Answers::default();
        let Begin::Slot(one) = a.begin(5) else { panic!() };
        let Begin::Slot(two) = a.begin(7) else { panic!() };
        assert!(!a.forget(one)); // only the last file is open
        assert!(a.forget(two) && !a.forget(two));
        assert_eq!(a.unanswered(), (1, 5));
        let Begin::Slot(three) = a.begin(9) else { panic!() };
        a.settle(one, State::Saved);
        a.settle(three, State::Saved);
        assert_eq!(flush(&mut a, t0), [Reply::Saved(2)]);
        assert!(a.is_empty());
    }

    #[test]
    fn io_errors_are_told_by_their_kind() {
        let kind = |k: std::io::ErrorKind| Fail::of(&std::io::Error::from(k)).kind;
        assert_eq!(kind(std::io::ErrorKind::PermissionDenied), FileTransfer_Error_Kind::PERMISSION_DENIED);
        assert_eq!(kind(std::io::ErrorKind::StorageFull), FileTransfer_Error_Kind::OUT_OF_DISK_SPACE);
        assert_eq!(kind(std::io::ErrorKind::InvalidInput), FileTransfer_Error_Kind::PROTOCOL_ERROR);
        assert_eq!(kind(std::io::ErrorKind::NotFound), FileTransfer_Error_Kind::IO_ERROR);
        assert_eq!(Fail::of(&std::io::Error::from_raw_os_error(5)).code, Some(5));
    }

    /// A sender and a receiver, each with its ledger, a clock that is given: 400 files, some of them failing, saved in a random time;
    /// the sender never goes over the window, the receiver never rejects it, and every file gets one answer in the order of the files.
    #[test]
    fn a_sender_and_a_receiver_agree() {
        let t0 = Instant::now();
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut random = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        const N: usize = 400;
        let sizes: Vec<u64> = (0..N).map(|i| if i % 50 == 7 { 30 << 20 } else { random(2 << 20) }).collect();
        let fails = |i: usize| i % 37 == 5;
        let (mut window, mut answers) = (Window::default(), Answers::default());
        let mut saving: Vec<(u64, usize, Instant)> = Vec::new(); // the files being saved: serial, file, when
        let mut sent: Vec<usize> = Vec::new(); // the files in the window, by index, oldest first
        let mut next = 0;
        let mut answered = vec![0u32; N];
        let (mut answered_at, mut most_files, mut most_bytes) = (0usize, 0usize, 0u64);
        let mut messages = 0;
        for tick in 0..100_000u64 {
            let now = t0 + Duration::from_millis(tick);
            if next < N && window.fits(sizes[next]) {
                let serial = window.push(format!("f{next}"), sizes[next]);
                window.done(serial);
                sent.push(next);
                match answers.begin(sizes[next]) {
                    Begin::Slot(seq) => saving.push((seq, next, now + Duration::from_millis(random(30)))),
                    other => panic!("the receiver rejected file {next}: {other:?}"),
                }
                next += 1;
            }
            most_files = most_files.max(window.len());
            most_bytes = most_bytes.max(window.bytes());
            let mut i = 0;
            while i < saving.len() {
                if saving[i].2 <= now {
                    let (seq, file, _) = saving.swap_remove(i);
                    answers.settle(seq, if fails(file) { bad(FileTransfer_Error_Kind::IO_ERROR) } else { State::Saved });
                } else {
                    i += 1;
                }
            }
            let mut replies = Vec::new();
            answers.take(now, &mut |r| {
                replies.push(r);
                true
            });
            for reply in replies {
                messages += 1;
                match reply {
                    Reply::Saved(n) => {
                        let got = window.answer_ok(n);
                        assert_eq!(got.len(), n as usize);
                        for _ in 0..n {
                            assert!(!fails(sent[answered_at]), "file {} was saved", sent[answered_at]);
                            answered[sent[answered_at]] += 1;
                            answered_at += 1;
                        }
                    }
                    Reply::Failed(_) => {
                        assert!(fails(sent[answered_at]), "file {} failed", sent[answered_at]);
                        assert_eq!(window.answer_err().map(|f| f.name), Some(format!("f{}", sent[answered_at])));
                        answered[sent[answered_at]] += 1;
                        answered_at += 1;
                    }
                }
            }
            if answered_at == N {
                break;
            }
        }
        assert_eq!(answered, vec![1; N]);
        assert!(most_files <= FILES && most_bytes <= BYTES.max(30 << 20), "{most_files} files, {most_bytes} bytes");
        assert!(most_files > 8, "the window was used: {most_files}");
        assert!(messages < N, "the answers were merged: {messages} messages for {N} files");
        assert_eq!((window.len(), answers.unanswered()), (0, (0, 0)));
    }
}
