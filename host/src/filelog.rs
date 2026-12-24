// The file activity: all that touches the file system for a viewer is printed in the window of the program, one line for each event -
// the clock time `HH:MM:SS`, the viewer, what it did, the whole path, the size where there is one, how it ended. The last `RING` lines
// are kept in memory too: the key F shows them again, oldest first, when the lines have gone off the window. For each viewer the events
// are counted, and a line of the sums is printed when it leaves or loses the control.
//
// The page is not trusted: the name of a viewer and the paths it names come into the lines. What could forge a line or move the cursor
// - a new line, ESC, any control, a mark of direction - is replaced before the line is printed or kept, so no name makes a line of its
// own or a colour. The worker of the service of Windows has no window: its lines go nowhere, and no file of them is made.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::console::{say_at, Tone};

/// The events kept.
pub const RING: usize = 5000;
/// The most characters of the name of a viewer in a line.
const NAME: usize = 64;

/// What an event is, for the sums of the viewer. The sizes are in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Not counted: a folder chosen, a target, a paste, a catcher.
    Other,
    /// A folder or the disks listed.
    Listed,
    /// A file received from the viewer, done.
    Received(u64),
    /// A file sent to the viewer, done.
    Sent(u64),
    /// A folder made.
    Made,
    Renamed,
    Moved,
    Copied,
    /// Taken to the trash.
    Deleted,
    /// A request refused, or an item that failed.
    Refused,
}

/// The sums of one viewer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub listed:         u64,
    pub received:       u64,
    pub received_bytes: u64,
    pub sent:           u64,
    pub sent_bytes:     u64,
    pub made:           u64,
    pub renamed:        u64,
    pub moved:          u64,
    pub copied:         u64,
    pub deleted:        u64,
    pub refused:        u64,
}

impl Counts {
    fn add(&mut self, act: Act) {
        match act {
            Act::Other => {}
            Act::Listed => self.listed += 1,
            Act::Received(n) => {
                self.received += 1;
                self.received_bytes = self.received_bytes.saturating_add(n);
            }
            Act::Sent(n) => {
                self.sent += 1;
                self.sent_bytes = self.sent_bytes.saturating_add(n);
            }
            Act::Made => self.made += 1,
            Act::Renamed => self.renamed += 1,
            Act::Moved => self.moved += 1,
            Act::Copied => self.copied += 1,
            Act::Deleted => self.deleted += 1,
            Act::Refused => self.refused += 1,
        }
    }

    pub fn is_empty(&self) -> bool { *self == Counts::default() }

    /// `N folders listed, N files received (N bytes), N files sent (N bytes), N made, N renamed, N moved, N copied, N deleted, N refused`
    pub fn words(&self) -> String {
        format!(
            "{} folders listed, {} files received ({} bytes), {} files sent ({} bytes), {} made, {} renamed, {} moved, {} copied, {} deleted, {} refused",
            self.listed, self.received, self.received_bytes, self.sent, self.sent_bytes, self.made, self.renamed, self.moved, self.copied, self.deleted, self.refused
        )
    }
}

/// One line of the log, as it is printed: already cleaned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub time: String,
    pub sign: String,
    pub tone: Tone,
    pub text: String,
}

/// The ring of the last `RING` lines, and the sums of the viewers by the address of their connection.
pub struct Log {
    ring:   VecDeque<Entry>,
    /// All the lines of this run, those the ring let go of too.
    events: u64,
    stats:  Vec<(usize, Counts)>,
}

impl Log {
    pub const fn new() -> Self { Log { ring: VecDeque::new(), events: 0, stats: Vec::new() } }

    /// The line is kept, and counted for the viewer at `key` as `act` says.
    pub fn add(&mut self, entry: Entry, key: Option<usize>, act: Act) {
        if self.ring.len() >= RING {
            self.ring.pop_front();
        }
        self.ring.push_back(entry);
        self.events += 1;
        if let (Some(key), true) = (key, act != Act::Other) {
            match self.stats.iter_mut().find(|(k, _)| *k == key) {
                Some((_, counts)) => counts.add(act),
                None => {
                    let mut counts = Counts::default();
                    counts.add(act);
                    self.stats.push((key, counts));
                }
            }
        }
    }

    /// The lines kept, oldest first.
    pub fn entries(&self) -> Vec<Entry> { self.ring.iter().cloned().collect() }

    pub fn events(&self) -> u64 { self.events }

    pub fn counts(&self, key: usize) -> Counts { self.stats.iter().find(|(k, _)| *k == key).map(|(_, c)| *c).unwrap_or_default() }

    /// The sums of the viewer at `key` are no longer kept: it left.
    pub fn forget(&mut self, key: usize) { self.stats.retain(|(k, _)| *k != key); }
}

static LOG: Mutex<Log> = Mutex::new(Log::new());

/// What hides in a text, or forges a line: every control - the new line, ESC, a mark of the C1 - and the marks of the direction of text
/// are replaced by U+FFFD. What is left is printable, and makes no second line.
pub fn clean(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() || crate::files::hidden(c) || matches!(c, '\u{2028}' | '\u{2029}' | '\u{200B}'..='\u{200D}' | '\u{2060}' | '\u{FEFF}') { '\u{FFFD}' } else { c })
        .collect()
}

/// The name of a viewer for the lines: cleaned, and no more than `NAME` characters.
pub fn clean_name(name: &str) -> String { clean(&name.chars().take(NAME).collect::<String>()) }

/// A viewer, for the lines and the sums: the address of its connection, and its name as it is when the work begins - a work that goes on
/// after the viewer left still has a name to print.
#[derive(Clone, Debug)]
pub struct Who {
    key:  usize,
    name: String,
}

impl Who {
    pub fn of(conn: &crate::gen::session::Connection) -> Who { Who { key: conn as *const crate::gen::session::Connection as usize, name: clean_name(&crate::session::name_of(conn)) } }

    pub fn named(key: usize, name: &str) -> Who { Who { key, name: clean_name(name) } }

    pub fn name(&self) -> &str { &self.name }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn key(&self) -> usize { self.key }
}

/// The line as it is printed and kept: the name of the viewer, then the words.
pub fn entry(time: &str, sign: &str, tone: Tone, viewer: &str, text: &str) -> Entry {
    let text = if viewer.is_empty() { clean(text) } else { format!("{} {}", clean_name(viewer), clean(text)) };
    Entry { time: time.to_string(), sign: clean(sign), tone, text }
}

fn print(entry: &Entry) { say_at(&entry.time, &entry.sign, entry.tone, &entry.text) }

/// The clock time now, `HH:MM:SS`, of the place of this computer.
pub fn clock() -> String {
    #[cfg(windows)]
    {
        // SAFETY: a call of the system with no arguments.
        let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
    }
    #[cfg(unix)]
    {
        // SAFETY: `time` and `localtime_r` write to what they are given, which lives through the calls.
        let (h, m, s) = unsafe {
            let now = libc::time(std::ptr::null_mut());
            let mut tm: libc::tm = std::mem::zeroed();
            libc::localtime_r(&now, &mut tm);
            (tm.tm_hour, tm.tm_min, tm.tm_sec)
        };
        format!("{h:02}:{m:02}:{s:02}")
    }
}

fn record(key: Option<usize>, act: Act, sign: &str, tone: Tone, viewer: &str, text: &str) {
    let made = entry(&clock(), sign, tone, viewer, text);
    // printed under the lock: the ring and the window keep the same order
    let mut log = LOG.lock().unwrap();
    print(&made);
    log.add(made, key, act);
}

/// One event of the file activity that no viewer's sums count: printed with the time and the viewer, kept.
pub fn note(sign: &str, tone: Tone, viewer: &str, text: String) { record(None, Act::Other, sign, tone, viewer, &text) }

/// One event of `who`: printed, kept, and counted as `act` says.
pub fn event(who: &Who, act: Act, sign: &str, tone: Tone, text: String) { record(Some(who.key), act, sign, tone, &who.name, &text) }

/// A refusal of `who`, with its reason: printed as a warning, counted as refused.
pub fn refused(who: &Who, sign: &str, text: String) { event(who, Act::Refused, sign, Tone::Warn, text) }

/// The line of the sums of `who`: when it loses the control, or - `left` - when it leaves, and its sums are forgotten.
pub fn summary(who: &Who, left: bool) {
    let counts = {
        let mut log = LOG.lock().unwrap();
        let counts = log.counts(who.key);
        if left {
            log.forget(who.key);
        }
        counts
    };
    if counts.is_empty() && !left {
        return;
    }
    let words = if counts.is_empty() { String::from("no file activity") } else { counts.words() };
    let what = if left { "left, file activity of its stay" } else { "no longer controls, file activity so far" };
    note("🧾", Tone::Quiet, who.name(), format!("{what}: {words}"));
}

/// The lines of the ring, oldest first, as they were printed: the key F shows them.
pub fn show() {
    let (entries, events) = {
        let log = LOG.lock().unwrap();
        (log.entries(), log.events())
    };
    println!();
    if entries.is_empty() {
        tsay!("📜", Quiet, FileLogNone);
    } else if events as usize > entries.len() {
        tsay!("📜", News, FileLogLast, entries.len(), events);
    } else {
        tsayn!("📜", News, entries.len(), FileLogAllOne, FileLogAllOther, entries.len());
    }
    for e in &entries {
        print(e);
    }
    println!();
}

/// A line when the program ends: how many events there were.
#[cfg(not(target_os = "android"))]
pub fn goodbye() {
    let events = LOG.lock().unwrap().events();
    if events > 0 {
        tsayn!("📜", Quiet, events, FileLogEndOne, FileLogEndOther, events);
    }
}

/// The program runs: the key F shows the file activity again, and a line tells how many events there were when the program ends.
/// A console only: the window of the service has none, the screen of a phone shows the lines as they come.
#[cfg(not(target_os = "android"))]
pub fn start(keys: bool) {
    crate::console::at_exit(goodbye);
    // `--direct` reads the console for its lines: no key is read there
    if keys && crate::console::watch_keys(|c| {
        if c == 'f' || c == 'F' {
            show();
        }
    }) {
        if cfg!(windows) {
            tsay!("📜", Quiet, PressFileLog);
        } else {
            tsay!("📜", Quiet, PressFileLogEnter);
        }
    }
}

#[cfg(target_os = "android")]
pub fn start(_keys: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(n: usize) -> Entry { entry("12:00:00", "📂", Tone::Quiet, "Anna", &format!("lists C:/x{n}: 1 entries")) }

    #[test]
    fn a_line_is_the_time_the_viewer_and_the_words() {
        let e = entry("09:05:01", "📂", Tone::News, "Anna", "lists C:/Users/anna: 12 entries");
        assert_eq!((e.time.as_str(), e.sign.as_str(), e.text.as_str()), ("09:05:01", "📂", "Anna lists C:/Users/anna: 12 entries"));
        // no viewer: the words alone
        assert_eq!(entry("09:05:01", "🪣", Tone::News, "", "2 dropped on the catcher").text, "2 dropped on the catcher");
        // the clock of this computer: HH:MM:SS
        let now = clock();
        assert!(now.len() == 8 && now.as_bytes()[2] == b':' && now.as_bytes()[5] == b':' && now.bytes().filter(u8::is_ascii_digit).count() == 6, "{now}");
    }

    /// The ring keeps the last 5000, oldest first; the events of the run are all counted.
    #[test]
    fn the_ring_keeps_the_last_5000() {
        let mut log = Log::new();
        for n in 0..RING {
            log.add(line(n), None, Act::Other);
        }
        assert_eq!(log.entries().len(), RING);
        assert_eq!(log.entries()[0], line(0));
        log.add(line(RING), None, Act::Other);
        log.add(line(RING + 1), None, Act::Other);
        let kept = log.entries();
        assert_eq!(kept.len(), RING);
        assert_eq!((kept[0].clone(), kept[RING - 1].clone()), (line(2), line(RING + 1))); // the two oldest are gone, the order is that of the events
        assert_eq!(log.events(), RING as u64 + 2);
        let numbers: Vec<usize> = kept.iter().map(|e| e.text.rsplit_once("C:/x").unwrap().1.split(':').next().unwrap().parse().unwrap()).collect();
        assert!(numbers.windows(2).all(|w| w[1] == w[0] + 1), "the order of the events");
    }

    /// A viewer cannot forge a line: a new line, ESC, a control, a mark of direction, in its name or in a path, come out as U+FFFD.
    #[test]
    fn a_hostile_name_makes_no_line_of_its_own() {
        let hostile = "evil\n 12:00:00 ✅ root lists C:/\r\u{1b}[31m\u{1b}]0;title\u{7}x\u{85}\u{9b}31m\u{202e}gpj.exe\u{2066}\u{2028}\u{2029}\u{200b}\u{0}\u{7f}";
        let e = entry("12:00:00", "📂", Tone::Warn, hostile, &format!("deleted {hostile}: refused"));
        for text in [&e.text, &e.sign] {
            assert!(!text.chars().any(|c| c.is_control() || crate::files::hidden(c) || "\u{2028}\u{2029}\u{200b}".contains(c)), "{text:?}");
            assert!(!text.contains('\n') && !text.contains('\r') && !text.contains('\u{1b}'));
        }
        assert!(e.text.contains("evil\u{FFFD} 12:00:00 ✅ root lists C:/"));
        assert!(e.text.contains("deleted evil\u{FFFD} 12:00:00 ✅ root lists C:/\u{FFFD}\u{FFFD}[31m")); // the words of a path are kept, the controls are not
        // a sign cannot carry one either
        assert_eq!(entry("12:00:00", "\u{1b}[2J", Tone::Quiet, "", "x").sign, "\u{FFFD}[2J");
        // the name of a viewer is short, and never empty text from nothing
        assert_eq!(clean_name(&"n".repeat(500)).chars().count(), NAME);
        assert_eq!(clean("plain ж 👉 text"), "plain ж 👉 text");
        // what is printed is one line
        assert_eq!(format!(" {} {} {}\n", e.time, e.sign, e.text).lines().count(), 1);
    }

    /// The sums: each event counted for its viewer as its kind says; `Other` and no viewer count nothing; viewers apart; forgotten on leave.
    #[test]
    fn the_sums_of_a_viewer() {
        let mut log = Log::new();
        let (a, b) = (1usize, 2usize);
        for act in [
            Act::Listed, Act::Listed, Act::Listed, Act::Received(100), Act::Received(23), Act::Sent(5), Act::Made, Act::Renamed, Act::Moved, Act::Moved, Act::Copied, Act::Deleted,
            Act::Deleted, Act::Deleted, Act::Refused, Act::Other,
        ] {
            log.add(line(0), Some(a), act);
        }
        log.add(line(0), Some(b), Act::Sent(7));
        log.add(line(0), None, Act::Deleted); // no viewer: not counted for anyone
        let c = log.counts(a);
        assert_eq!((c.listed, c.received, c.received_bytes, c.sent, c.sent_bytes), (3, 2, 123, 1, 5));
        assert_eq!((c.made, c.renamed, c.moved, c.copied, c.deleted, c.refused), (1, 1, 2, 1, 3, 1));
        assert_eq!(c.words(), "3 folders listed, 2 files received (123 bytes), 1 files sent (5 bytes), 1 made, 1 renamed, 2 moved, 1 copied, 3 deleted, 1 refused");
        assert_eq!((log.counts(b).sent, log.counts(b).sent_bytes, log.counts(b).listed), (1, 7, 0));
        assert!(log.counts(99).is_empty());
        log.forget(a);
        assert!(log.counts(a).is_empty() && !log.counts(b).is_empty());
        assert_eq!(log.events(), 18);
    }

    /// The same through the functions the host calls, with their own viewer, on the global log: printed and counted. The sums line says what
    /// the viewer did, then is gone when it left.
    #[test]
    fn the_functions_print_count_and_sum_up() {
        let who = Who::named(0xF11E_0001, "Test\nViewer");
        assert_eq!(who.name(), "Test\u{FFFD}Viewer");
        let before = LOG.lock().unwrap().events();
        event(&who, Act::Listed, "📂", Tone::Quiet, "lists C:/x: 3 entries".into());
        event(&who, Act::Received(42), "📥", Tone::Good, "received C:/x/a.txt (42 bytes)".into());
        refused(&who, "📂", "asked to delete C:/Windows: refused - protected".into());
        note("🪣", Tone::News, "", "1 dropped on the catcher".into());
        assert_eq!(LOG.lock().unwrap().events(), before + 4);
        let c = LOG.lock().unwrap().counts(who.key());
        assert_eq!((c.listed, c.received, c.received_bytes, c.refused), (1, 1, 42, 1));
        summary(&who, false);
        assert!(!LOG.lock().unwrap().counts(who.key()).is_empty()); // kept: still in
        summary(&who, true);
        assert!(LOG.lock().unwrap().counts(who.key()).is_empty());
        let texts: Vec<String> = LOG.lock().unwrap().entries().iter().map(|e| e.text.clone()).collect();
        let said = |what: &str| texts.iter().any(|t| t.starts_with("Test\u{FFFD}Viewer ") && t.contains(what));
        assert!(said("left, file activity of its stay: 1 folders listed, 1 files received (42 bytes)"), "{texts:?}");
        assert!(said("no longer controls, file activity so far: 1 folders listed"), "{texts:?}");
    }
}
