// The video of the sessions: the layout of the displays, then the frames of the display each viewer selected as H.264 or H.265, the
// pointer beside them.
//
// One capture and one encoder a display, however many viewers show it: a display has a thread of its own while one does, and every
// frame it encodes goes to all of them - the same `Frame`, serialized by each connection. The codec of a display is the best the
// machine makes that all its viewers decode ( `Hello.codecs` ); the capture starts again when that changes. A page acknowledges every
// frame it showed; a frame is encoded only when every viewer of the display has fewer than `IN_FLIGHT` unacknowledged ( a few more
// when the round trip is long against the frame interval ), so the slowest lowers the frame rate instead of a queue filling. One that holds the others back longer than `STALLED` is passed over - it takes no frames - until
// it has acknowledged all it had, then a key frame lets it go on. How long the acknowledgements of the slowest take sets the bitrate:
// it goes down when they come late - the link is full - and back up while they come quickly ( `Congestion` ), never over what the
// pages ask ( `max_kbps` ). A viewer that is alone and shows nothing for good - its window full, no acknowledgement for two seconds,
// 8 round trips, or what the frames in flight take to deliver - is let go of those frames and begins again from a key frame
// ( `Silence` ). A picture that stopped after motion may be sent again as a key frame ( `Settle` - off: it did not sharpen the
// encoder of NVIDIA ). A page turns its video off while it is
// not seen - it takes no frames then, and holds nobody back - and sets the most frames a second: a display goes at the most any of its
// viewers asks. How a display is captured and encoded is the system's: `os::video::Source`.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use arc_swap::ArcSwapOption;
use std::time::{Duration, Instant};

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};
use crate::os::video::{self as osv, Display, Source};

/// Frames of a viewer in flight at the least: with a round trip of up to 1.6 frame intervals two are enough to send one every interval.
const IN_FLIGHT: u32 = 2;
/// ... and the most: more would only lengthen the queue of a slow link.
const MAX_IN_FLIGHT: u32 = 4;
/// A viewer that holds the others back this long is passed over until it catches up.
const STALLED: Duration = Duration::from_secs(3);
pub const DEFAULT_FPS: u32 = 60;
/// The most frames a second a page may ask: what `Viewer.VideoControl.framerate` says it takes - a byte reaches further.
const MAX_FPS: u32 = 120;
/// No display: of a viewer not given one yet; the primary display, selected.
const NONE: u8 = 255;
/// The most the bitrate goes up to, and the least it goes down to: a hardware encoder at 1440p60 needs well over 8 Mbit/s.
const MAX_BITRATE: u32 = 40_000_000;
const MIN_BITRATE: u32 = 500_000;

/// What the machine does to save power: 0 nothing, 1 saving, 2 saving hard ( a phone with a nearly empty battery ). The system module
/// sets it ( `set_saving` ); a display then goes at fewer frames a second and a lower bitrate, and its thread sleeps while nothing
/// happens. The user of the machine decides: the page cannot ask for more than the cap.
static SAVING: AtomicU8 = AtomicU8::new(0);

/// The saving level now.
pub fn saving() -> u8 { SAVING.load(Ordering::Relaxed) }

/// The most frames a second at a saving level.
fn fps_cap(level: u8) -> u32 {
    match level {
        0 => MAX_FPS,
        1 => 30,
        _ => 15,
    }
}

/// The most the bitrate goes up to at a saving level, bits a second.
fn bitrate_cap(level: u8) -> u32 {
    match level {
        0 => u32::MAX,
        1 => 6_000_000,
        _ => 3_000_000,
    }
}

/// A new saving level: the threads of the displays look at their viewers again, and make the capture again with the new numbers.
#[cfg_attr(not(target_os = "android"), allow(dead_code))] // of a phone only: a computer has no battery to spare
pub fn set_saving(level: u8) {
    let level = level.min(2);
    if SAVING.swap(level, Ordering::Relaxed) != level {
        changed();
    }
}

/// How long the thread of a display may sleep while nothing happens: only where the capture can be woken at once ( `osv::poke` ), so
/// that a viewer that comes, a key frame asked for and a new setting are not late.
#[cfg(target_os = "android")]
fn idle_wait(interval: Duration) -> Duration { interval.max(Duration::from_millis(500)) }

#[cfg(not(target_os = "android"))]
fn idle_wait(interval: Duration) -> Duration { interval }

/// The capture is woken: something changed that the thread of the display is to look at.
fn poke() {
    #[cfg(target_os = "android")]
    osv::poke();
}

/// Some viewer takes the frames, or none does: a phone does not compose the screen into its encoder while nobody takes them.
fn watched(taking: bool) {
    #[cfg(target_os = "android")]
    osv::watched(taking);
    #[cfg(not(target_os = "android"))]
    let _ = taking;
}
/// Bits for a pixel of a frame at the start of a session: H.265 needs less for the same picture.
const BITS_PER_PIXEL: f64 = 0.1;
const BITS_PER_PIXEL_H265: f64 = 0.07;

/// What the systems fail with.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The capture of the display is to be made again: the desktop switched, the mode changed, the encoder fell back to another.
#[derive(Debug)]
pub struct Restart(pub String);

impl std::fmt::Display for Restart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) }
}

impl std::error::Error for Restart {}

/// What the video is compressed with. Each system lists what its encoder makes in `os::video::codecs()`, best first; a display is
/// sent in the best one that its machine and all the viewers of it take. Annex B form for both: the parameter sets in front of a key
/// frame ( SPS and PPS for H.264, VPS, SPS and PPS for H.265 ).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Codec {
    H264,
    H265,
}

impl Codec {
    /// Its bit in `Hello.codecs`.
    fn bit(self) -> u8 {
        match self {
            Codec::H264 => 1,
            Codec::H265 => 2,
        }
    }
}

/// The best of `available` ( best first ) that every viewer decodes - `codecs` each; H.264 else, the baseline every page has.
fn pick_codec(available: &[Codec], codecs: impl Iterator<Item = u8> + Clone) -> Codec {
    available
        .iter()
        .copied()
        .find(|c| codecs.clone().all(|bits| bits & c.bit() != 0))
        .or_else(|| available.contains(&Codec::H264).then_some(Codec::H264))
        .or_else(|| available.first().copied())
        .unwrap_or(Codec::H264)
}

/// The least the bitrate goes down to for a display: a picture of this many pixels at this rate is a smear below it. About 0.02 bit a
/// pixel of a frame, and 2 Mbit/s for a display over 1280x720 whatever the rate; the viewers' `max_kbps` is under it when lower.
fn floor_bitrate(width: u32, height: u32, fps: u32) -> u32 {
    let pixels = width as u64 * height as u64;
    let by_pixels = pixels as f64 * fps as f64 * SMEAR_BITS;
    let least = if pixels > 1280 * 720 { 2_000_000.0 } else { MIN_BITRATE as f64 };
    by_pixels.max(least).min(MAX_BITRATE as f64 / 2.0) as u32
}

/// Bits a pixel of a frame, under which the picture is a smear.
const SMEAR_BITS: f64 = 0.02;
/// The fewest frames a second that a low limit of the data leaves.
const LEAST_FPS: f64 = 5.0;

/// How long the picture stays as it is - after changes that took the budget of the encoder - before it is made sharp again, and the
/// second time, milliseconds from the last change: what an encoder gave at a low bitrate while the picture moved stays blurry on the
/// screen of the viewer for as long as nothing changes, as the frames are given by the changes only.
const SETTLE_AFTER_MS: u64 = 300;
const SETTLE_AGAIN_MS: u64 = 1500;
/// Changes that took less than this many seconds of the bitrate are not worth a sharp frame: a key press, a blinking caret.
const SETTLE_BURST: f64 = 0.15;

/// Whether a picture that stopped changing is sent again as a key frame at all: off until an encoder is found that gains from it
/// ( `RDP_SETTLE=1` turns it on to measure one ). Measured on the hardware encoder of NVIDIA ( H.264 and H.265, the text of a scrolled
/// window at 2 - 8 Mbit/s, PSNR against the same picture at 40 Mbit/s ): the key frame of the still picture is about 115 KB whatever
/// the bitrate, 4 to 14 dB worse than the picture the frames of the motion left - then a second of frames of 10 - 20 KB takes it back -;
/// a key frame asked 4 times the bitrate gives 190 KB and still 3 dB less, 8 times 330 KB and 1.6 dB more. Not worth the bytes.
fn settle_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("RDP_SETTLE").is_ok_and(|v| v != "0"))
}

/// How many sharp frames follow a stretch of changes at a saving level: none while the machine saves power - a still screen costs
/// it nothing then -, two ( a key frame after 300 ms, another after 1.5 s ) else. A phone has its encoder repeat the last frame.
fn settles(level: u8) -> u8 {
    if cfg!(target_os = "android") || level > 0 { 0 } else { 2 }
}

/// When a picture that stopped changing is sent again as a key frame: the frames it was made of took their share of the bitrate -
/// motion, a scroll, an animation - so the text in it is as blurry as that share allowed, and no change comes to refine it. The
/// key frame of the still picture takes all the encoder gives it. Times are milliseconds since the start.
#[derive(Default)]
struct Settle {
    /// The last change of the picture.
    changed: Option<u64>,
    /// What the frames of the stretch of changes took, bytes, key frames not counted.
    taken:   u64,
    /// The sharp frames sent since the last change.
    done:    u8,
}

impl Settle {
    /// The picture changed at `now`: a change after a quiet moment starts a new stretch.
    fn change(&mut self, now: u64) {
        if self.changed.is_none_or(|last| now.saturating_sub(last) >= SETTLE_AFTER_MS) {
            self.taken = 0;
            self.done = 0;
        }
        self.changed = Some(now);
    }

    /// A frame of the picture went out, `bytes` long: a key frame is not what the changes took.
    fn encoded(&mut self, bytes: usize, key: bool) {
        if !key {
            self.taken += bytes as u64;
        }
    }

    /// The picture is still, the frames of the changes are out and the viewers have what they sent: is it time for a sharp frame?
    /// `bitrate` is what the encoder was asked for now.
    fn due(&self, now: u64, bitrate: u32, level: u8) -> bool {
        let Some(last) = self.changed else { return false };
        if self.done >= settles(level) {
            return false;
        }
        let after = if self.done == 0 { SETTLE_AFTER_MS } else { SETTLE_AGAIN_MS };
        now.saturating_sub(last) >= after && self.taken as f64 * 8.0 >= bitrate as f64 * SETTLE_BURST
    }

    /// A sharp frame was given to the encoder.
    fn sent(&mut self) { self.done = self.done.saturating_add(1); }
}

/// How long the acknowledgements of a viewer that is alone have stopped with frames in flight and no room for another. A viewer that
/// shows nothing for good - a decoder that hangs, a page the system put to sleep - holds the window full for ever: with others
/// `STALLED` passes it over, alone nobody does. The frames in flight are let go then, and a key frame begins again; the wait doubles
/// each time it does not help.
#[derive(Default)]
struct Silence {
    acked: u32,
    since: u64,
    fires: u32,
}

impl Silence {
    /// `active`: frames are in flight and the window is full. `limit`: the least wait, milliseconds. True - the viewer is silent.
    fn expired(&mut self, now: u64, acked: u32, active: bool, limit: u64) -> bool {
        if acked != self.acked {
            (self.acked, self.since, self.fires) = (acked, now, 0);
        }
        if !active {
            self.since = now;
            return false;
        }
        if now.saturating_sub(self.since) >= limit << self.fires.min(3) {
            self.since = now;
            self.fires += 1;
            return true;
        }
        false
    }
}

/// The share of the frames that go, once a second. A viewer can limit the data under what a large display needs: the encoder then
/// cannot hold the limit - it gives the least it can per frame, whatever it is asked -, so fewer frames go, each as clear as the
/// limit allows, never fewer than `LEAST_FPS` a second. `thin` is the share now, `actual` what the encoder gave in the last second,
/// `target` what it was asked, both bits a second, `wanted` the frames a second asked. Within the limit, the frames come back.
fn thinning(thin: f64, actual: f64, target: f64, wanted: f64) -> f64 {
    if actual > target * 1.1 {
        (thin * target / actual).max(LEAST_FPS / wanted).min(1.0)
    } else if actual < target * 0.7 {
        (thin * 1.3).min(1.0)
    } else {
        thin
    }
}

/// The control of the bitrate is told to the log once a second: always on a phone, else when `RDP_TRACE_RATE` is set.
fn tracing() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| cfg!(target_os = "android") || std::env::var_os("RDP_TRACE_RATE").is_some())
}

/// The bitrate a session starts at: a tenth of a bit for a pixel of a frame, in the range of the encoder.
fn start_bitrate(width: u32, height: u32, fps: u32, codec: Codec) -> u32 {
    let bits = if codec == Codec::H265 { BITS_PER_PIXEL_H265 } else { BITS_PER_PIXEL };
    (width as f64 * height as f64 * fps as f64 * bits).clamp(MIN_BITRATE as f64, MAX_BITRATE as f64) as u32
}

/// One encoded access unit: Annex B, the parameter sets in front of a key frame.
pub struct Unit {
    pub data:     Vec<u8>,
    pub keyframe: bool,
}

/// What one capture gave.
pub enum Next {
    /// The desktop changed: the source has a new frame.
    Frame,
    /// Only the pointer moved or changed: of the systems that tell the pointer beside the frames.
    #[allow(dead_code)]
    Pointer,
    /// Nothing within the time.
    Nothing,
}

/// The pointer of the machine as the capture told it last.
#[derive(Default)]
pub struct Pointer {
    pub visible: bool,
    /// Pixels of the display.
    pub x:       i32,
    pub y:       i32,
    /// A new shape: width, height, hotspot, BGRA. None from a system that draws the pointer into the frames.
    pub shape:   Option<(u32, u32, u32, u32, Vec<u8>)>,
}

/// What a viewer asks of the video: set by its packs, read by the thread of the display it shows.
pub struct Watch {
    conn:         Arc<Connection>,
    name:         String,
    acked:        AtomicU32, // the last frame the page showed
    keyframe:     AtomicBool,
    enabled:      AtomicBool,
    fps:          AtomicU32,
    /// The codecs the page decodes: the bits of `Codec::bit`.
    codecs:       u8,
    /// The most the page wants the video to take, kilobits a second; 0 - no limit.
    max_kbps:     AtomicU32,
    select:       AtomicU8,  // NONE - the primary display
    showing:      AtomicU8,  // the display it is given, NONE - not yet: set by the thread of the layout
    told_layout:  AtomicBool,
    active:       AtomicU8,  // the display the user of the machine works on, as the page was told; NONE - not yet
    latest_event: AtomicU32,
    event_seen:   AtomicBool,
}

/// The viewers of the video: read by every acknowledgement and by the threads of the displays, without a lock.
static WATCHES: ArcSwapOption<Vec<Arc<Watch>>> = ArcSwapOption::const_empty();
/// Changes when a viewer comes or leaves, is given another display, turns its video on or off or asks another frame rate: the threads
/// of the displays look at their viewers again.
static CHANGED: AtomicU32 = AtomicU32::new(0);
/// The number of the last frame, of all displays: a viewer that goes to another display tells the frames of the one before apart.
static FRAME_ID: AtomicU32 = AtomicU32::new(0);
/// The displays with a thread now.
static STREAMS: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// The thread of the layout, and whether it has something to do.
static LAYOUT: OnceLock<std::thread::Thread> = OnceLock::new();
static WAKE: AtomicBool = AtomicBool::new(false);

pub fn register() {
    actor0::working::on_receive_d::Viewer_VideoAck.add(on_ack);
    actor0::working::on_receive_d::Viewer_KeyframeRequest.add(on_keyframe);
    actor0::working::on_receive_d::Viewer_SelectDisplay.add(on_select);
    actor0::working::on_receive_d::Viewer_VideoControl.add(on_control);
    actor0::working::on_receive_d::Viewer_EventTime.add(on_event_time);
}

/// The viewer on `conn`, named `name`, which decodes `codecs` ( H.264 only, from a page that says none ), takes the video: the layout,
/// then the frames of the primary display.
pub fn start(conn: Arc<Connection>, name: String, codecs: u8) {
    let watch = Arc::new(Watch {
        conn,
        name,
        acked: AtomicU32::new(0),
        keyframe: AtomicBool::new(false),
        enabled: AtomicBool::new(true),
        fps: AtomicU32::new(DEFAULT_FPS),
        codecs: codecs | Codec::H264.bit(),
        max_kbps: AtomicU32::new(0),
        select: AtomicU8::new(NONE),
        showing: AtomicU8::new(NONE),
        told_layout: AtomicBool::new(false),
        active: AtomicU8::new(NONE),
        latest_event: AtomicU32::new(0),
        event_seen: AtomicBool::new(false),
    });
    WATCHES.rcu(|all| {
        let mut all = all.as_deref().cloned().unwrap_or_default();
        all.push(watch.clone());
        Some(Arc::new(all))
    });
    changed();
    wake();
}

/// The viewer on `conn` left: its display stops with the last viewer of it.
pub fn stop(conn: &Connection) {
    WATCHES.rcu(|all| {
        let mut all = all.as_deref().cloned().unwrap_or_default();
        all.retain(|w| !std::ptr::eq(Arc::as_ptr(&w.conn), conn));
        (!all.is_empty()).then(|| Arc::new(all))
    });
    changed();
}

fn changed() {
    CHANGED.fetch_add(1, Ordering::Release);
    poke();
}

/// The thread of the layout looks at the displays and the viewers again: started by the first viewer.
fn wake() {
    WAKE.store(true, Ordering::Release);
    LAYOUT.get_or_init(|| std::thread::Builder::new().name("video".into()).spawn(layout).expect("the thread of the video").thread().clone()).unpark();
}

/// `f` with the video of the viewer on `conn`.
fn with_watch(conn: &Connection, f: impl FnOnce(&Watch)) {
    if let Some(w) = WATCHES.load().as_deref().and_then(|all| all.iter().find(|w| std::ptr::eq(Arc::as_ptr(&w.conn), conn))) {
        f(w);
    }
}

fn on_ack(ack: Viewer_VideoAck, conn: &Connection, _: &Actor0) {
    with_watch(conn, |w| {
        w.acked.fetch_max(ack.frame_id, Ordering::Relaxed);
    });
}

fn on_keyframe(_: &mut Viewer_KeyframeRequest, conn: &Connection, _: &Actor0) {
    with_watch(conn, |w| w.keyframe.store(true, Ordering::Relaxed));
    poke();
}

fn on_select(select: Viewer_SelectDisplay, conn: &Connection, _: &Actor0) {
    with_watch(conn, |w| w.select.store(select.screen, Ordering::Relaxed));
    wake();
}

/// Off: the viewer takes no frames until on again - its page is not seen; a display no viewer takes is captured, not encoded. The frame
/// rate: the capture of the display starts again with the most its viewers ask. The most the video may take: the bitrate goes no
/// higher at once.
fn on_control(control: Viewer_VideoControl, conn: &Connection, _: &Actor0) {
    with_watch(conn, |w| {
        if control.enable_hasValue() {
            w.enabled.store(control.enable(), Ordering::Relaxed);
        }
        if control.framerate_hasValue() {
            w.fps.store((control.framerate() as u32).clamp(1, MAX_FPS), Ordering::Relaxed);
        }
        if control.max_kbps_hasValue() {
            w.max_kbps.store(control.max_kbps(), Ordering::Relaxed);
        }
    });
    changed();
}

fn on_event_time(time: Viewer_EventTime, conn: &Connection, _: &Actor0) {
    with_watch(conn, |w| {
        w.latest_event.store(time.ms, Ordering::Relaxed);
        w.event_seen.store(true, Ordering::Relaxed);
    });
}

// ── the threads ──

/// The thread of the layout, woken when there is something to do: tells the pages the displays - one that came, or all when they
/// changed -, gives each viewer the display it selected, the primary one when that is gone, and starts the thread of a display a
/// viewer shows.
fn layout() {
    if let Err(e) = osv::startup() {
        tsay!("🖥️", Bad, VideoNoStart, e);
        return;
    }
    let mut told: Vec<(u8, u32, u32, String)> = Vec::new();
    loop {
        if !WAKE.swap(false, Ordering::AcqRel) {
            std::thread::park();
            continue;
        }
        let Some(watches) = WATCHES.load_full() else { continue };
        let displays = osv::displays();
        if displays.is_empty() {
            tsay!("🖥️", Bad, NoDisplay);
            std::thread::sleep(Duration::from_secs(1));
            WAKE.store(true, Ordering::Release);
            continue;
        }
        crate::os::input::set_displays(&displays);
        let now: Vec<_> = displays.iter().map(|d| (d.screen, d.width, d.height, d.name.clone())).collect();
        let changed_layout = now != told;
        told = now;
        let layout = layout_of(&displays);
        let primary = displays.iter().find(|d| d.primary).unwrap_or(&displays[0]).screen;
        let mut moved = false;
        for w in watches.iter() {
            if !w.told_layout.swap(true, Ordering::Relaxed) || changed_layout {
                actor0::working::transmitter::send_machine_video_layout(layout.clone(), &w.conn);
            }
            let wanted = w.select.load(Ordering::Relaxed);
            let screen = if displays.iter().any(|d| d.screen == wanted) { wanted } else { primary };
            moved |= w.showing.swap(screen, Ordering::Relaxed) != screen;
        }
        if moved {
            changed();
        }
        let mut streams = STREAMS.lock().unwrap();
        for w in watches.iter() {
            let screen = w.showing.load(Ordering::Relaxed);
            if !streams.contains(&screen) {
                streams.push(screen);
                std::thread::Builder::new().name(format!("video {screen}")).spawn(move || run(screen)).expect("the thread of a display");
            }
        }
    }
}

/// A viewer shows `screen` now.
fn shown(screen: u8) -> bool { WATCHES.load().as_deref().is_some_and(|all| all.iter().any(|w| w.showing.load(Ordering::Relaxed) == screen)) }

/// The thread of a display: its frames, to the viewers that show it, until none does.
fn run(screen: u8) {
    let mut watchers = Watchers { list: Vec::with_capacity(8), shape: None, position: None };
    if let Err(e) = osv::startup() {
        tsay!("🖥️", Bad, VideoNoStart, e);
        STREAMS.lock().unwrap().retain(|&s| s != screen);
        return;
    }
    tsay!("🖥️", Quiet, DisplayShown, screen);
    loop {
        // none shows it: the thread ends - with the display let go, so a thread started for it again may capture it
        if !shown(screen) {
            let mut streams = STREAMS.lock().unwrap();
            if !shown(screen) {
                streams.retain(|&s| s != screen);
                return tsay!("🖥️", Quiet, DisplayNotShown, screen);
            }
        }
        let displays = osv::displays();
        let Some(display) = displays.iter().find(|d| d.screen == screen) else {
            wake(); // the display is gone: its viewers are given another one
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        if let Err(e) = stream(screen, &displays, display, &mut watchers) {
            if let Some(why) = e.downcast_ref::<Restart>() {
                say!("🖥️", Warn, "{why}");
            } else if !osv::lost(&e) {
                say!("🖥️", Bad, "{e}");
                std::thread::sleep(Duration::from_millis(500));
            }
            wake(); // the mode may have changed: the layout is told again
        }
    }
}

/// A viewer of a display, as the thread of the display keeps it.
struct Subscriber {
    watch:      Arc<Watch>,
    /// Frames given to its transport and not acknowledged yet, the oldest first.
    sent:       VecDeque<u32>,
    /// Frames its transport had no room for: they go first, in order, once it has - a frame lost would break the ones after it.
    waiting:    VecDeque<Arc<Frame>>,
    /// Its video is on, as the thread looked last.
    enabled:    bool,
    /// It takes no frame before a key frame: it came, was passed over, turned its video on again, or the encoder is new.
    need_key:   bool,
    /// Passed over: it held the others back too long, and takes no frames until it has acknowledged all it had.
    skipped:    bool,
    /// Since when it has no room for another frame.
    full_since: Option<Instant>,
    /// The frame before its first key frame: its acknowledgements count for the bitrate from there.
    floor:      u32,
    /// Not told the pointer yet.
    fresh:      bool,
    /// How long it has shown nothing with the window full.
    silence:    Silence,
}

impl Subscriber {
    fn new(watch: Arc<Watch>) -> Self {
        let sent = VecDeque::with_capacity(8);
        Self { watch, sent, waiting: VecDeque::with_capacity(4), enabled: false, need_key: true, skipped: false, full_since: None, floor: 0, fresh: true, silence: Silence::default() }
    }

    /// Takes the frames, and holds the others back while it has no room.
    fn taking(&self) -> bool { self.enabled && !self.skipped }

    fn in_flight(&self) -> u32 { (self.sent.len() + self.waiting.len()) as u32 }

    /// The frames the page showed are let go.
    fn acknowledged(&mut self) {
        let acked = self.watch.acked.load(Ordering::Relaxed);
        while self.sent.front().is_some_and(|&id| !newer(id, acked)) {
            self.sent.pop_front();
        }
    }

    /// The frames waiting for room in its transport, while it has room.
    fn flush(&mut self) {
        while let Some(frame) = self.waiting.front() {
            if !actor0::working::transmitter::send_machine_video_packet(frame.clone(), &self.watch.conn) {
                return;
            }
            self.sent.push_back(frame.frame_id);
            self.waiting.pop_front();
        }
    }
}

/// `a` is after `b`, the numbers going round.
fn newer(a: u32, b: u32) -> bool { (a.wrapping_sub(b) as i32) > 0 }

/// What the thread of a display keeps over the captures it makes again.
struct Watchers {
    list:     Vec<Subscriber>,
    /// The shape of the pointer and where it is, as the viewers were told last: a viewer that comes is told them too.
    shape:    Option<Machine_CursorShape>,
    position: Option<Machine_HostCursorPosition>,
}

/// The viewers of `screen` as they are now: those gone are let go; one that came, or turned its video on again, waits for a key frame -
/// true then. The frame rate: the most a viewer with the video on asks; of all of them while none has it on.
fn reconcile(screen: u8, list: &mut Vec<Subscriber>) -> (u32, bool) {
    let all = WATCHES.load();
    let all = all.as_deref().map(Vec::as_slice).unwrap_or_default();
    list.retain(|v| v.watch.showing.load(Ordering::Relaxed) == screen && all.iter().any(|w| Arc::ptr_eq(w, &v.watch)));
    for w in all.iter().filter(|w| w.showing.load(Ordering::Relaxed) == screen) {
        if !list.iter().any(|v| Arc::ptr_eq(&v.watch, w)) {
            list.push(Subscriber::new(w.clone()));
        }
    }
    let (mut key, mut on, mut any) = (false, 0, 0);
    for v in list.iter_mut() {
        let enabled = v.watch.enabled.load(Ordering::Relaxed);
        if enabled && !v.enabled {
            v.need_key = true;
            key = true;
        }
        if !enabled {
            v.waiting.clear();
            v.full_since = None;
        }
        v.enabled = enabled;
        let fps = v.watch.fps.load(Ordering::Relaxed);
        any = any.max(fps);
        if enabled {
            on = on.max(fps);
        }
    }
    // a saving machine goes at fewer frames a second whatever the pages ask
    ((if on > 0 { on } else { any.max(1) }).min(fps_cap(saving())).max(1), key)
}

/// The frames of one display, until no viewer shows it, the frame rate asked changes or the display is lost.
fn stream(screen: u8, displays: &[Display], display: &Display, w: &mut Watchers) -> Result<(), Error> {
    let mut seen = CHANGED.load(Ordering::Acquire);
    let level = saving();
    let (fps, _) = reconcile(screen, &mut w.list);
    if w.list.is_empty() {
        return Ok(());
    }
    // a new encoder: every viewer starts from its first key frame
    for v in w.list.iter_mut() {
        v.need_key = true;
        v.waiting.clear();
        v.silence = Silence::default();
    }
    let codec = display_codec(&w.list);
    let epoch = Instant::now();
    let (least, most) = encoder_range();
    let least = floor_bitrate(display.width, display.height, fps).max(least).min(most);
    let mut rate = Congestion::new(start_bitrate(display.width, display.height, fps, codec), least, most, 0);
    rate.set_fps(fps);
    rate.set_max(limit(&w.list, level));
    let mut source = match Source::new(display, fps, rate.bitrate(), codec) {
        Ok(source) => source,
        Err(e) if codec == Codec::H265 => {
            // the machine has no encoder for it after all: H.264 for this display from now on
            NO_H265.store(true, Ordering::Relaxed);
            return Err(Box::new(Restart(tr!(NoH265, screen, e))));
        }
        Err(e) => return Err(e),
    };
    let interval = Duration::from_micros(1_000_000 / source_fps(&source, fps).max(1) as u64);
    if level > 0 {
        tsay!("🔋", Quiet, SavingPower, screen, fps, bitrate_cap(level) / 1_000_000);
    }
    let mut format_sent = false;
    let mut active_checked = Instant::now() - Duration::from_secs(1);
    let mut units: Vec<Unit> = Vec::new();
    // the frames in the encoder: when each was captured and given to it, and whether it is a sharp frame of a picture that stood still
    let mut encoding: VecDeque<(Instant, Instant, bool)> = VecDeque::with_capacity(4);
    let mut settle = Settle::default();
    let settle_on = settle_enabled();
    let mut settle_pending = false;
    let mut have_frame = false;
    let mut dirty = false;
    let mut want_key = true;
    let mut last_frame = Instant::now() - Duration::from_secs(1);
    let mut last_pointer = (false, i32::MIN, i32::MIN);
    // what the encoder gave in the current second, and the share of the frames that go because of it
    let (mut given_at, mut given_bytes, mut thin) = (Instant::now(), 0u64, 1.0f64);

    loop {
        let now_changed = CHANGED.load(Ordering::Acquire);
        if now_changed != seen {
            seen = now_changed;
            let (wanted, key) = reconcile(screen, &mut w.list);
            want_key |= key;
            // the viewers changed so that another codec is better, or the only one they all decode
            if w.list.is_empty() || wanted != fps || display_codec(&w.list) != codec || saving() != level {
                return Ok(());
            }
        }
        // the gap between frames: the interval of the rate asked, or longer when the encoder gives more than a limit of the data allows
        if given_at.elapsed() >= Duration::from_secs(1) {
            let seconds = given_at.elapsed().as_secs_f64();
            let wanted = 1_000_000.0 / interval.as_micros().max(1) as f64;
            thin = thinning(thin, given_bytes as f64 * 8.0 / seconds, rate.bitrate() as f64, wanted);
            (given_at, given_bytes) = (Instant::now(), 0);
        }
        let gap = if thin < 1.0 { interval.div_f64(thin) } else { interval };
        // while the encoder works, what it gives is taken soon; a changed frame that came too early goes when its gap is
        // over, not a whole gap later; one held back by the page's acknowledgements looks again in a moment
        let wait = if !encoding.is_empty() {
            Duration::from_millis(2)
        } else if dirty {
            gap.saturating_sub(last_frame.elapsed()).max(Duration::from_millis(4))
        } else {
            // nothing is to be done: the thread sleeps long where the capture can be woken at once
            let idle = !want_key && w.list.iter().all(|v| v.in_flight() == 0);
            if idle { idle_wait(interval) } else { interval }
        };
        let next = source.next(wait)?;
        let captured_at = Instant::now();
        if let Next::Frame = next {
            have_frame = true;
            dirty = true;
            settle.change(epoch.elapsed().as_millis() as u64);
            settle_pending = false; // the picture moved again: what was to be made sharp is old
        }
        send_pointer(&mut source, display, &mut last_pointer, w);
        if active_checked.elapsed() >= Duration::from_millis(500) {
            active_checked = Instant::now();
            if let Some(screen) = osv::active(displays) {
                for v in &w.list {
                    if v.watch.active.swap(screen, Ordering::Relaxed) != screen {
                        actor0::working::transmitter::send_machine_active_display(Machine_ActiveDisplay { screen }, &v.watch.conn);
                    }
                }
            }
        }

        let now_ms = epoch.elapsed().as_millis() as u64;
        // the bitrate by the slowest of the viewers that take every frame, and by what the viewers ask it not to go over
        let mut slowest: Option<u32> = None;
        for v in w.list.iter_mut() {
            v.acknowledged();
            if v.taking() && !v.need_key {
                let acked = v.watch.acked.load(Ordering::Relaxed);
                let acked = if newer(acked, v.floor) { acked } else { v.floor };
                slowest = Some(slowest.filter(|&s| !newer(s, acked)).unwrap_or(acked));
            }
            v.flush();
        }
        let limited = rate.set_max(limit(&w.list, level));
        if slowest.is_some_and(|acked| rate.acked(acked, now_ms)) || limited {
            source.set_bitrate(rate.bitrate());
        }
        if tracing() {
            if let Some(line) = rate.trace(now_ms) {
                say!("📈", Quiet, "Display {screen}: {line}");
            }
        }
        let in_flight = rate.window(interval);
        units.clear();
        source.poll(&mut units)?;
        if !units.is_empty() {
            let (width, height) = source.size();
            for unit in units.drain(..) {
                let (captured, given, sharp) = encoding.pop_front().unwrap_or((captured_at, captured_at, false));
                let (bytes, keyframe) = (unit.data.len(), unit.keyframe);
                if !sharp {
                    given_bytes += bytes as u64; // what the encoder gives of the changes: a sharp frame is no measure of it
                }
                settle.encoded(bytes, keyframe || sharp);
                let id = send(screen, w, &mut format_sent, codec, unit, width, height, (given - captured).as_millis() as u16, given.elapsed().as_millis() as u16);
                rate.sent_as(id, bytes, keyframe, sharp, epoch.elapsed().as_millis() as u64);
            }
        }

        // a frame the encoder dropped gave no unit: its entry does not wait for ever, it would hold the next frames back
        let stale = interval * 2 + Duration::from_millis(250);
        while encoding.front().is_some_and(|&(_, given, _)| given.elapsed() > stale) {
            encoding.pop_front();
        }

        // a frame is encoded when every viewer that takes the frames has room for it; one that has had none for `STALLED` holds the
        // others back no longer, while another goes on - and one passed over that acknowledged all it had goes on from a key frame
        let ahead = source.ahead();
        let now = Instant::now();
        let (mut room, mut taking) = (true, false);
        for v in w.list.iter_mut() {
            if v.watch.keyframe.load(Ordering::Relaxed) && v.watch.keyframe.swap(false, Ordering::Relaxed) {
                want_key = true; // its decoder lost its state
            }
            if v.skipped && v.sent.is_empty() {
                v.skipped = false;
                v.need_key = true;
                want_key |= v.enabled; // one turned off gets its key frame when it is on again
            }
            if !v.taking() {
                continue;
            }
            taking = true;
            if v.in_flight() + (encoding.len() as u32) < in_flight + ahead as u32 {
                v.full_since = None;
            } else {
                v.full_since.get_or_insert(now);
                room = false;
            }
        }
        watched(taking);
        let stalled = |v: &Subscriber| v.taking() && v.full_since.is_some_and(|since| now - since >= STALLED);
        if !room && w.list.iter().any(|v| v.taking() && !stalled(v)) {
            for v in w.list.iter_mut().filter(|v| stalled(v)) {
                tsay!("🐢", Quiet, PassedOver, screen, v.watch.name);
                v.skipped = true;
                v.waiting.clear();
                v.full_since = None;
            }
            room = w.list.iter().all(|v| !v.taking() || v.full_since.is_none());
        }
        // alone, a viewer that shows nothing any more holds the window full for ever - nobody passes it over: what is in flight is let
        // go and a key frame begins again, after a wait that no slow link reaches ( `Congestion::silence_ms` )
        if w.list.iter().filter(|v| v.taking()).count() == 1 {
            for v in w.list.iter_mut().filter(|v| v.taking()) {
                let acked = v.watch.acked.load(Ordering::Relaxed);
                let active = !v.need_key && !v.sent.is_empty() && v.full_since.is_some();
                if v.silence.expired(now_ms, acked, active, rate.silence_ms(rate.unacked_bytes(acked))) {
                    tsay!("🐢", Quiet, VideoSilent, screen, v.watch.name);
                    v.sent.clear();
                    v.waiting.clear();
                    v.need_key = true;
                    v.full_since = None;
                    want_key = true;
                    room = true;
                }
            }
        }
        // the picture stopped changing after a stretch that took what the encoder had to give: a key frame of it, when every viewer
        // has what was sent and nothing is in the encoder
        if !settle_pending
            && !dirty
            && !want_key
            && room
            && encoding.is_empty()
            && settle_on
            && settle.due(now_ms, rate.bitrate(), level)
            && w.list.iter().all(|v| !v.taking() || v.in_flight() == 0)
        {
            settle_pending = true;
        }

        if !have_frame || !taking || !(dirty || want_key || settle_pending) {
            continue;
        }
        if last_frame.elapsed() < gap || !room || encoding.len() >= ahead {
            if !room && last_frame.elapsed() >= gap {
                rate.blocked(now_ms); // a frame is due, and the acknowledgements hold it back
            }
            continue; // the frame waits: the next change, or the next turn, takes it
        }

        // a sharp frame of a still picture, when no change and no viewer asks for a key frame of it
        let sharp = settle_pending && !dirty && !want_key;
        if want_key || sharp {
            want_key = false;
            source.key_frame();
        }
        let encode_start = Instant::now();
        if !source.submit()? {
            continue; // the encoder is busy: the frame waits
        }
        if let Some(what) = source.announce() {
            say!("🖥️", Quiet, "Display {} ( {} ) {what}", display.screen, display.name);
        }
        if sharp {
            settle.sent();
        }
        settle_pending = false;
        encoding.push_back((captured_at, encode_start, sharp));
        dirty = false;
        last_frame = captured_at; // the cadence is of the captures: the time the encoder takes is not added to it
    }
}

/// Buffers of frames: an encoder fills one, it goes out in a `Frame`, and comes back here once the transport has sent it - a frame
/// costs no allocation, however many viewers it goes to. No more than the frames that can be on their way, of two displays, are kept.
static BUFFERS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
const BUFFERS_KEPT: usize = (MAX_IN_FLIGHT as usize + 2) * 2;

/// An empty buffer for the bytes of a frame: one that came back, with its capacity, or a new one.
pub fn buffer() -> Vec<u8> {
    BUFFERS.lock().unwrap().pop().unwrap_or_default()
}

/// `Machine.VideoPacket` as the machine sends it: the bytes in a buffer of `BUFFERS`.
#[derive(Default)]
pub struct Frame {
    screen:     u8,
    frame_id:   u32,
    keyframe:   bool,
    format:     Option<Machine_VideoFormat>,
    data:       Vec<u8>,
    capture_ms: u16,
    encode_ms:  u16,
    event_ms:   Option<u32>,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let mut data = std::mem::take(&mut self.data);
        if data.capacity() == 0 {
            return;
        }
        data.clear();
        let mut kept = BUFFERS.lock().unwrap();
        if kept.len() < BUFFERS_KEPT {
            kept.push(data);
        }
    }
}

impl Machine_VideoPacket for Frame {
    fn _screen(&self) -> u8 { self.screen }
    fn set__screen(&mut self, value: u8) { self.screen = value; }
    fn _frame_id(&self) -> u32 { self.frame_id }
    fn set__frame_id(&mut self, value: u32) { self.frame_id = value; }
    fn _keyframe(&self) -> bool { self.keyframe }
    fn set__keyframe(&mut self, value: bool) { self.keyframe = value; }
    fn _format(&self) -> Option<Machine_VideoFormat> { self.format }
    fn set__format(&mut self, value: Option<Machine_VideoFormat>) { self.format = value; }
    fn _data(&self) -> Option<&[u8]> { Some(&self.data) }
    fn _data_mut(&mut self) -> &mut [u8] { &mut self.data }
    fn _data_new(&mut self, len: usize) -> &mut [u8] {
        self.data.resize(len, 0);
        &mut self.data
    }
    fn _data_to_null(&mut self) { self.data.clear(); }
    fn _capture_ms(&self) -> u16 { self.capture_ms }
    fn set__capture_ms(&mut self, value: u16) { self.capture_ms = value; }
    fn _encode_ms(&self) -> u16 { self.encode_ms }
    fn set__encode_ms(&mut self, value: u16) { self.encode_ms = value; }
    fn _latest_event_ms(&self) -> Option<u32> { self.event_ms }
    fn set__latest_event_ms(&mut self, value: Option<u32>) { self.event_ms = value; }
}

/// A frame the encoder gave, to every viewer of the display that takes it: one `Frame`, each connection serializes it from there. Its
/// number is returned.
#[allow(clippy::too_many_arguments)]
fn send(screen: u8, w: &mut Watchers, format_sent: &mut bool, codec: Codec, unit: Unit, width: u32, height: u32, capture_ms: u16, encode_ms: u16) -> u32 {
    let frame_id = FRAME_ID.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let mut packet = Frame { screen, frame_id, keyframe: unit.keyframe, format: None, data: unit.data, capture_ms, encode_ms, event_ms: None };
    if !*format_sent || unit.keyframe {
        let mut format = Machine_VideoFormat::new(0);
        format.set_width(width as u16);
        format.set_height(height as u16);
        format.set_codec(match codec {
            Codec::H264 => Machine_VideoFormat_Codec::H264,
            Codec::H265 => Machine_VideoFormat_Codec::H265,
        });
        format.set_saving(saving() > 0);
        packet.format = Some(format);
        *format_sent = true;
    }
    // the time of the input is of the viewer that controls: the machine takes no other input
    if let Some(v) = w.list.iter().find(|v| crate::session::controls(&v.watch.conn)) {
        if v.watch.event_seen.swap(false, Ordering::Relaxed) {
            packet.event_ms = Some(v.watch.latest_event.load(Ordering::Relaxed));
        }
    }
    let packet = Arc::new(packet);
    for v in w.list.iter_mut() {
        if !v.taking() || (v.need_key && !packet.keyframe) {
            continue;
        }
        if v.need_key {
            v.need_key = false;
            v.floor = frame_id.wrapping_sub(1);
        }
        v.waiting.push_back(packet.clone());
        v.flush();
    }
    frame_id
}

/// The encoder of the machine refused H.265 when it was started: it is not offered again, the display goes on in H.264.
static NO_H265: AtomicBool = AtomicBool::new(false);

/// The codec of a display: the best its machine makes that all its viewers decode.
fn display_codec(list: &[Subscriber]) -> Codec {
    let all = osv::codecs();
    if NO_H265.load(Ordering::Relaxed) {
        let h264: Vec<Codec> = all.iter().copied().filter(|&c| c != Codec::H265).collect();
        return pick_codec(&h264, list.iter().map(|v| v.watch.codecs));
    }
    pick_codec(all, list.iter().map(|v| v.watch.codecs))
}

/// What the encoder of the system can be told: its own range on a phone, else the one of the session.
#[cfg(target_os = "android")]
fn encoder_range() -> (u32, u32) {
    let (min, max) = osv::bitrate_range();
    let least = MIN_BITRATE.max(min);
    (least, MAX_BITRATE.min(max).max(least))
}
#[cfg(not(target_os = "android"))]
fn encoder_range() -> (u32, u32) { (MIN_BITRATE, MAX_BITRATE) }

/// The frame rate the source really makes: a phone may give less than asked.
#[cfg(target_os = "android")]
fn source_fps(source: &Source, asked: u32) -> u32 { source.fps().clamp(1, asked.max(1)) }
#[cfg(not(target_os = "android"))]
fn source_fps(_: &Source, asked: u32) -> u32 { asked }

/// The bitrate the viewers want, and the saving level allows, bits a second.
fn limit(list: &[Subscriber], level: u8) -> u32 { viewers_limit(list).min(bitrate_cap(level)) }

/// The most the viewers that take every frame want the video to take, bits a second: the least of those who say.
fn viewers_limit(list: &[Subscriber]) -> u32 {
    list.iter()
        .filter(|v| v.taking())
        .map(|v| v.watch.max_kbps.load(Ordering::Relaxed))
        .filter(|&k| k > 0)
        .min()
        .map_or(u32::MAX, |k| k.saturating_mul(1000))
}

/// Frames sent, and when a frame was due and held back by the acknowledgements.
#[derive(Clone, Copy, Default)]
struct Sent {
    id:    u32,
    at:    u64,
    bytes: u32,
    key:   bool,
    /// Not for the control of the bitrate: a sharp frame of a still picture, or a frame that went out behind one - it waited for the
    /// frame in front of it, as it does behind a key frame - says nothing of the link.
    settle: bool,
    used:  bool,
}

/// What the delay of the acknowledgements does: up, steady or down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Usage {
    Normal,
    /// The queue grows: the link is full.
    Over,
    /// The queue empties.
    Under,
}

/// The trend of the round trips, as the delay-gradient filter of GCC has it: a line fitted to the last smoothed delays, its slope
/// - scaled by how many samples there were - against a threshold that follows the noise.
struct Trend {
    points:     VecDeque<(f64, f64)>,
    smoothed:   f64,
    count:      u32,
    threshold:  f64,
    prev_trend: f64,
    over_ms:    f64,
    over_count: u32,
    last_at:    f64,
}

impl Trend {
    const WINDOW: usize = 20;
    const SMOOTHING: f64 = 0.9;
    const GAIN: f64 = 4.0;
    /// The trend must be over the threshold this long, in milliseconds, to be a queue.
    const OVER_MS: f64 = 10.0;

    fn new() -> Self {
        Self { points: VecDeque::with_capacity(Self::WINDOW + 1), smoothed: 0.0, count: 0, threshold: 12.5, prev_trend: 0.0, over_ms: 0.0, over_count: 0, last_at: 0.0 }
    }

    /// The round trip of a frame, `rtt` milliseconds, acknowledged at `at` milliseconds.
    fn update(&mut self, at: f64, rtt: f64) -> Usage {
        let dt = if self.count == 0 { 0.0 } else { at - self.last_at };
        self.last_at = at;
        self.count = self.count.saturating_add(1);
        self.smoothed = if self.count == 1 { rtt } else { Self::SMOOTHING * self.smoothed + (1.0 - Self::SMOOTHING) * rtt };
        self.points.push_back((at, self.smoothed));
        if self.points.len() > Self::WINDOW {
            self.points.pop_front();
        }
        let n = self.points.len() as f64;
        let (mean_x, mean_y) = self.points.iter().fold((0.0, 0.0), |(x, y), p| (x + p.0, y + p.1));
        let (mean_x, mean_y) = (mean_x / n, mean_y / n);
        let (num, den) = self.points.iter().fold((0.0, 0.0), |(num, den), p| (num + (p.0 - mean_x) * (p.1 - mean_y), den + (p.0 - mean_x) * (p.0 - mean_x)));
        let slope = if self.points.len() >= 2 && den > 0.0 { num / den } else { 0.0 };
        let trend = self.count.min(60) as f64 * slope * Self::GAIN;

        let usage = if self.points.len() < 2 {
            Usage::Normal
        } else if trend > self.threshold {
            self.over_ms = if self.over_count == 0 { dt / 2.0 } else { self.over_ms + dt };
            self.over_count += 1;
            if self.over_ms > Self::OVER_MS && self.over_count > 1 && trend >= self.prev_trend {
                self.over_ms = 0.0;
                self.over_count = 0;
                Usage::Over
            } else {
                Usage::Normal
            }
        } else {
            self.over_ms = 0.0;
            self.over_count = 0;
            if trend < -self.threshold { Usage::Under } else { Usage::Normal }
        };
        self.prev_trend = trend;
        // the threshold follows the trend: up slowly while it is over, down faster while it is under
        let size = trend.abs();
        if size <= self.threshold + 15.0 {
            let k = if size < self.threshold { 0.039 } else { 0.0087 };
            self.threshold = (self.threshold + k * (size - self.threshold) * dt.min(100.0)).clamp(6.0, 600.0);
        }
        usage
    }
}

/// What the bitrate does: held, up or down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rate {
    Hold,
    Increase,
    Decrease,
}

/// The bitrate fitted to the link by the time the page takes to acknowledge a frame: the round trip from the frame sent to its
/// acknowledgement is the delay, as the feedback of the packets is in GCC and TWCC. Its trend ( `Trend` ) tells a queue that grows - the
/// link is full - from a steady one; so does a round trip that stays over the least seen by more than the noise of the round trips,
/// and a link that holds back the frames the encoder fills while less is acknowledged than it was told to make. A single late
/// acknowledgement is nothing: Wi-Fi gives jitter of some milliseconds and bursts of tens. Over: down to 0.85 of what was acknowledged a
/// second, never more often than once in two round trips ( 200 ms at the least ). Steady: up, 8% a second while far from where it was
/// last full, a little over 2% of that beside it, and not over that for 25 s; never over 1.5 times what is acknowledged - it goes up only
/// while the encoder fills it. Times are milliseconds since the start, given by the caller.
struct Congestion {
    min:        u32,
    max:        u32,
    /// What the encoder was told last, bits a second.
    applied:    u32,
    /// What the control wants, before it is told to the encoder: it is told when it moved by 5%.
    target:     f64,
    sent:       [Sent; 16],
    newest:     u32,
    acked:      u32,
    have_acked: bool,
    /// The least round trip of the last 10 s, milliseconds: the link empty.
    least:      VecDeque<(u64, f64)>,
    smooth:     f64,
    trend:      Trend,
    /// Bytes acknowledged and when.
    done:       VecDeque<(u64, u32)>,
    first_ack:  u64,
    rate:       Rate,
    updated:    u64,
    decreased:  u64,
    /// The throughput at the last decrease: the link as it was found, bits a second.
    link:       Option<(f64, u64)>,
    /// When a frame was last due and held back.
    blocked_at: Option<u64>,
    /// The mean difference of a round trip from the smoothed one: the noise of the link, milliseconds.
    noise:      f64,
    /// Since when the smoothed round trip is over the least by more than the noise allows.
    high_since: Option<u64>,
    /// Bytes of the frames sent, and when: the key frames are not in it.
    out:        VecDeque<(u64, u32)>,
    /// The frame rate asked, for the size of a frame that fills the bitrate.
    fps:        u32,
    /// For the trace: when it was last made, and what the control saw last.
    traced:     u64,
    seen:       Seen,
    /// The width of the link as the last decrease found it: going up to look for more is gentler from then on, 4% a second while it is
    /// not far under that.
    found:      Option<f64>,
    /// The last decrease: when, what it was from, and the frames a second acknowledged before it.
    cut:        Option<(u64, f64, f64)>,
    /// Decreases that did not bring more frames a second in a row.
    futile:     u32,
    /// Over to this time the delay is not taken for the link: the page itself is slow, the frames are as slow whatever their size.
    page_until: u64,
    /// The last sharp frame of a still picture sent: the frames behind it are left out of the control while it is not acknowledged.
    settle_id: Option<u32>,
}

/// What the control saw at the last acknowledgement: for the trace of the bitrate.
#[derive(Clone, Copy, Default)]
struct Seen {
    fill:       f64,
    elevated:   bool,
}

impl Congestion {
    const BETA: f64 = 0.85;
    /// How far back the acknowledged bytes are counted, milliseconds.
    const THROUGHPUT_MS: u64 = 500;
    const LEAST_MS: u64 = 10_000;
    /// How long the width of the link found at a decrease holds: the bitrate does not go much over it before.
    const LINK_MS: u64 = 25_000;
    /// Below this the held back frames are not taken for a full link: a page that decodes slowly holds them back as well, and the
    /// bitrate would follow it down to nothing - what it decodes hardly depends on the bitrate.
    const FULL_FLOOR: f64 = 3_000_000.0;

    fn new(start: u32, min: u32, max: u32, now: u64) -> Self {
        let start = start.clamp(min, max);
        Self {
            min,
            max,
            applied: start,
            target: start as f64,
            sent: [Sent::default(); 16],
            newest: 0,
            acked: 0,
            have_acked: false,
            least: VecDeque::new(),
            smooth: 0.0,
            trend: Trend::new(),
            done: VecDeque::new(),
            first_ack: now,
            rate: Rate::Hold,
            updated: now,
            decreased: now,
            link: None,
            blocked_at: None,
            noise: 0.0,
            high_since: None,
            out: VecDeque::new(),
            fps: 60,
            traced: now,
            seen: Seen::default(),
            found: None,
            cut: None,
            futile: 0,
            page_until: 0,
            settle_id: None,
        }
    }

    /// The frame rate the display is asked for.
    fn set_fps(&mut self, fps: u32) { self.fps = fps.max(1); }

    /// A line for the log once a second at the most - the bitrate, what is acknowledged, the round trips, the trend, the state -
    /// to read what the control did on a link; `None` between.
    fn trace(&mut self, now: u64) -> Option<String> {
        if now < self.traced + 1000 {
            return None;
        }
        self.traced = now;
        let thr = self.throughput(now);
        Some(format!(
            "rate {:.2} Mbit/s, acked {:.2} Mbit/s, fill {:.2}, rtt {:.1} ms, least {:.1} ms, noise {:.1} ms, trend {:.1} / {:.1}, {:?}{}",
            self.applied as f64 / 1e6,
            thr / 1e6,
            self.seen.fill,
            self.smooth,
            self.least_rtt().unwrap_or(0.0),
            self.noise,
            self.trend.prev_trend,
            self.trend.threshold,
            self.rate,
            if self.seen.elevated { ", queue" } else { "" }
        ))
    }

    /// What the encoder is to make, bits a second.
    fn bitrate(&self) -> u32 { self.applied }

    /// The viewers want it no higher than `max` bits a second: true when the encoder is to be told a lower one.
    fn set_max(&mut self, max: u32) -> bool {
        let max = max.min(MAX_BITRATE).max(1);
        if max == self.max {
            return false;
        }
        self.max = max;
        self.min = self.min.min(max);
        self.target = self.target.clamp(self.min as f64, self.max as f64);
        self.tell(true)
    }

    /// The encoder is told when the target moved by 5% of it, or sits on a limit it is not at.
    fn tell(&mut self, force: bool) -> bool {
        let wanted = (self.target as u32).clamp(self.min, self.max);
        let far = wanted.abs_diff(self.applied) as f64 >= self.applied as f64 * 0.05;
        if wanted == self.applied || !(far || force || wanted == self.min || wanted == self.max) {
            return false;
        }
        self.applied = wanted;
        true
    }

    /// The least round trip seen in the last 10 s, milliseconds.
    fn least_rtt(&self) -> Option<f64> { self.least.front().map(|l| l.1) }

    /// Frames of a viewer to be in flight at once: enough that one goes every `interval` while the round trip is as long as it is.
    /// Two while it is up to 1.6 intervals - a LAN at 30 fps - and more as it gets longer, up to `MAX_IN_FLIGHT`: at 60 or 120 frames
    /// a second the interval is a few milliseconds, shorter than the decode and the draw of the page, and two would cap the rate.
    fn window(&self, interval: Duration) -> u32 {
        let Some(least) = self.least_rtt() else { return IN_FLIGHT };
        let need = (least * 1.25 / (interval.as_secs_f64() * 1000.0).max(1.0)).ceil() as u32;
        need.clamp(IN_FLIGHT, MAX_IN_FLIGHT)
    }

    #[cfg(test)]
    fn sent(&mut self, frame_id: u32, bytes: usize, keyframe: bool, now: u64) { self.sent_as(frame_id, bytes, keyframe, false, now); }

    /// A frame sent; `settle` - it is a sharp frame of a still picture: its bytes are delivered, but neither it nor the frames that
    /// go out before it is acknowledged are the load of the encoder at its bitrate, nor the delay of the link.
    fn sent_as(&mut self, frame_id: u32, bytes: usize, keyframe: bool, settle: bool, now: u64) {
        let behind = self.settle_id.is_some_and(|id| !self.have_acked || newer(id, self.acked));
        if settle {
            self.settle_id = Some(frame_id);
        }
        let aside = settle || behind;
        self.sent[(frame_id % 16) as usize] = Sent { id: frame_id, at: now, bytes: bytes.min(u32::MAX as usize) as u32, key: keyframe, settle: aside, used: false };
        self.newest = frame_id;
        if !keyframe && !aside {
            self.out.push_back((now, bytes.min(u32::MAX as usize) as u32));
        }
    }

    /// Bytes of the frames sent that a viewer that acknowledged up to `acked` has not.
    fn unacked_bytes(&self, acked: u32) -> u64 {
        self.sent.iter().filter(|s| s.id != 0 && newer(s.id, acked) && !newer(s.id, self.newest)).map(|s| s.bytes as u64).sum()
    }

    /// How long a viewer may show nothing with frames in flight and its window full before it is taken for stuck, milliseconds: two
    /// seconds, 8 round trips, and what it takes to deliver the frames in flight - at the bitrate or the link as found, at 2 Mbit/s
    /// at the most, the way back counted three times - the least that a slow link and a large key frame never reach.
    fn silence_ms(&self, in_flight: u64) -> u64 {
        let rate = self.link.map_or(self.target, |l| l.0.min(self.target)).clamp(250_000.0, 2_000_000.0);
        let drain = in_flight as f64 * 8000.0 / rate;
        (2000.0f64).max(self.least_rtt().unwrap_or(0.0) * 8.0).max(1000.0 + drain * 3.0) as u64
    }

    /// A frame was due and the acknowledgements held it back.
    fn blocked(&mut self, now: u64) { self.blocked_at = Some(now); }

    /// What was acknowledged in the last half second, bits a second.
    fn throughput(&mut self, now: u64) -> f64 {
        while self.done.front().is_some_and(|d| d.0 + Self::THROUGHPUT_MS < now) {
            self.done.pop_front();
        }
        let bytes: u64 = self.done.iter().map(|d| d.1 as u64).sum();
        let span = (now.saturating_sub(self.first_ack)).clamp(100, Self::THROUGHPUT_MS);
        bytes as f64 * 8000.0 / span as f64
    }

    /// The page acknowledged up to `acked`: true when the bitrate for the encoder changed.
    fn acked(&mut self, acked: u32, now: u64) -> bool {
        if (self.have_acked && !newer(acked, self.acked)) || self.newest.wrapping_sub(acked) >= 16 {
            return false;
        }
        // the frames this one acknowledges, those before it too: their bytes were delivered
        let from = if self.have_acked { self.acked.wrapping_add(1) } else { acked };
        let mut id = if acked.wrapping_sub(from) < 16 { from } else { acked };
        loop {
            let s = &mut self.sent[(id % 16) as usize];
            if s.id == id && !s.used {
                s.used = true;
                self.done.push_back((now, s.bytes));
            }
            if id == acked {
                break;
            }
            id = id.wrapping_add(1);
        }
        if !self.have_acked {
            self.first_ack = now;
        }
        self.have_acked = true;
        self.acked = acked;
        let s = self.sent[(acked % 16) as usize];
        if s.id != acked || s.key || s.settle {
            return false; // a key frame is a burst of its own: it says nothing of the link, nor does what waited behind a sharp one
        }
        let rtt = now.saturating_sub(s.at) as f64;
        self.least.retain(|l| l.0 + Self::LEAST_MS >= now);
        while self.least.back().is_some_and(|l| l.1 >= rtt) {
            self.least.pop_back();
        }
        self.least.push_back((now, rtt));
        let least = self.least_rtt().unwrap_or(rtt);
        if self.smooth == 0.0 {
            self.smooth = rtt;
        } else {
            self.noise = self.noise * 0.9 + (rtt - self.smooth).abs() * 0.1;
            self.smooth = self.smooth * 0.8 + rtt * 0.2;
        }

        // the queue: the smoothed round trip over the least by more than the noise, for a while - not one late acknowledgement
        let margin = (25.0f64).max(self.noise * 6.0) + least * 0.5;
        let small = (8.0f64).max(self.noise * 3.0);
        let high = self.smooth > least + margin;
        match (high, self.high_since) {
            (true, None) => self.high_since = Some(now),
            (false, Some(_)) => self.high_since = None,
            _ => {}
        }
        let elevated = self.smooth > least + small;
        let enough = self.trend.count >= 8;

        let mut usage = self.trend.update(now as f64, rtt);
        if usage == Usage::Over && !elevated {
            usage = Usage::Normal; // a slope with no queue under it: noise
        }
        let throughput = self.throughput(now);
        let fill = self.fill();
        self.seen = Seen { fill, elevated };
        let queued = enough && self.high_since.is_some_and(|since| now >= since + 400);
        // frames held back while less is acknowledged than the encoder was told to make, and it makes it - a still screen does not:
        // the link is full, though no queue grows - the acknowledgements of a window of frames clock them
        let full = enough
            && elevated
            && fill >= 0.75
            && self.target > Self::FULL_FLOOR
            && self.blocked_at.is_some_and(|b| b + 300 >= now)
            && throughput < self.target * 0.9;
        if queued || full {
            usage = Usage::Over;
        }
        self.control(usage, throughput, fill, now);
        self.tell(false)
    }

    /// How much of the bitrate the frames sent fill: the size of a frame ( not a key frame ) in the last half second, at the frame rate
    /// asked, against the bitrate. A still screen gives a little: what is acknowledged then says nothing of the link.
    fn fill(&mut self) -> f64 {
        let now = self.out.back().map_or(0, |o| o.0);
        while self.out.front().is_some_and(|o| o.0 + Self::THROUGHPUT_MS < now) {
            self.out.pop_front();
        }
        if self.out.len() < 3 {
            return 0.0;
        }
        let bytes: u64 = self.out.iter().map(|o| o.1 as u64).sum();
        bytes as f64 / self.out.len() as f64 * 8.0 * self.fps as f64 / self.target.max(1.0)
    }

    fn control(&mut self, usage: Usage, throughput: f64, fill: f64, now: u64) {
        self.rate = match (usage, self.rate) {
            (Usage::Over, _) => Rate::Decrease,
            (Usage::Under, _) => Rate::Hold,
            (Usage::Normal, Rate::Hold) => Rate::Increase,
            (Usage::Normal, Rate::Decrease) => Rate::Hold,
            (Usage::Normal, Rate::Increase) => Rate::Increase,
        };
        let seconds = (now.saturating_sub(self.updated)).min(1000) as f64 / 1000.0;
        self.updated = now;
        match self.rate {
            Rate::Hold => {}
            Rate::Decrease => {
                // not again before the effect of the last has come back: two round trips, 200 ms at the least
                if now.saturating_sub(self.decreased) < (self.smooth * 2.0).max(200.0) as u64 {
                    return;
                }
                // a link that is full takes more frames a second when they are smaller: a decrease that brought none, twice, was not
                // for the link - the page decodes at its own pace, and a lower bitrate would only make it blurry
                if now < self.page_until {
                    return;
                }
                let frames = self.done.len() as f64;
                let shown = frames * 1000.0 / (now.saturating_sub(self.first_ack)).clamp(100, Self::THROUGHPUT_MS) as f64;
                if let Some((_, _, before)) = self.cut.filter(|c| now < c.0 + 5000) {
                    self.futile = if frames >= 8.0 && shown < before * 1.04 { self.futile + 1 } else { 0 };
                    if self.futile >= 2 {
                        self.futile = 0;
                        self.page_until = now + 20_000;
                        return;
                    }
                } else {
                    self.futile = 0;
                }
                self.cut = Some((now, self.target, shown));
                self.decreased = now;
                // what is acknowledged is the link only while the encoder fills the bitrate; else the bitrate itself is the basis
                let seen = if fill >= 0.75 && throughput > 0.0 { throughput.min(self.target) } else { self.target };
                self.link = Some((seen, now));
                self.found = Some(seen);
                // a deep queue - the link is far under the bitrate - goes down faster
                let deep = self.least_rtt().is_some_and(|least| self.smooth > least + 250.0);
                self.target = ((if deep { 0.7 } else { Self::BETA }) * seen).min(self.target).max(self.min as f64);
            }
            Rate::Increase => {
                if now.saturating_sub(self.decreased) < 1000 {
                    return;
                }
                if self.link.is_some_and(|l| l.1 + Self::LINK_MS < now) {
                    self.link = None; // the link may be wider again: found out by going up
                }
                let (up, cap) = match self.link {
                    Some((link, _)) if self.target > link * 0.85 => (self.target + (link * 0.02).max(50_000.0) * seconds, link * 1.05),
                    Some((link, _)) => (self.target * 1.08f64.powf(seconds), link * 1.05),
                    None => (self.target * (if self.found.is_some_and(|f| self.target > f * 0.6) { 1.04f64 } else { 1.08 }).powf(seconds), f64::MAX),
                };
                // only while the encoder fills what it was given: what a still screen takes says nothing of the link
                let ceiling = (throughput * 1.5 + 100_000.0).max(self.target);
                self.target = up.min(cap.max(self.target)).min(ceiling).min(self.max as f64);
            }
        }
    }
}

fn layout_of(displays: &[Display]) -> Machine_VideoLayout {
    let mut layout = Machine_VideoLayout::default();
    layout.displays = Some(
        displays
            .iter()
            .map(|d| {
                let mut m = Machine_Display::default();
                m.set_screen(d.screen);
                m.width = d.width as u16;
                m.height = d.height as u16;
                m.name = Some(d.name.clone());
                m
            })
            .collect(),
    );
    layout
}

/// A new shape of the pointer, and where it is now when it moved, to every viewer of the display; both to a viewer that came.
fn send_pointer(source: &mut Source, display: &Display, last: &mut (bool, i32, i32), viewers: &mut Watchers) {
    let (width, height) = (source.width(), source.height());
    let pointer = source.pointer();
    if let Some((w, h, hx, hy, bgra)) = pointer.shape.take() {
        if w >= 1 && h >= 1 && w <= 256 && h <= 256 {
            let mut shape = Machine_CursorShape::default();
            shape.set_width(w as u16);
            shape.set_height(h as u16);
            shape.hotspot_x = hx.min(255) as u8;
            shape.hotspot_y = hy.min(255) as u8;
            shape.bgra = Some(bgra);
            for v in &viewers.list {
                actor0::working::transmitter::send_machine_cursor_shape(shape.clone(), &v.watch.conn);
            }
            viewers.shape = Some(shape);
        }
    }
    let now = (pointer.visible, pointer.x, pointer.y);
    if now != *last {
        *last = now;
        let position = position_of(now, width, height, display.screen);
        for v in &viewers.list {
            // a viewer with the channel of datagrams up gets it there: the newest position, no waiting for a lost one
            if !crate::lossy::send_cursor(&v.watch.conn, position) {
                actor0::working::transmitter::send_machine_host_cursor_position(position, &v.watch.conn);
            }
        }
        viewers.position = Some(position);
    }
    for v in viewers.list.iter_mut().filter(|v| v.fresh) {
        v.fresh = false;
        if let Some(shape) = &viewers.shape {
            actor0::working::transmitter::send_machine_cursor_shape(shape.clone(), &v.watch.conn);
        }
        if let Some(position) = viewers.position {
            actor0::working::transmitter::send_machine_host_cursor_position(position, &v.watch.conn);
        }
    }
}

/// The pointer at `now` - visible, x, y in pixels of the display - as the page is told it.
fn position_of(now: (bool, i32, i32), width: u32, height: u32, screen: u8) -> Machine_HostCursorPosition {
    let mut position = Machine_HostCursorPosition::new(0);
    if now.0 {
        let mut at = FractionalCoordinate::new(0);
        at.set_x(fraction(now.1, width));
        at.set_y(fraction(now.2, height));
        at.set_screen(screen);
        position.set_at(at);
    } else {
        position.to_null();
    }
    position
}

fn fraction(v: i32, size: u32) -> u16 { ((v.clamp(0, (size as i32 - 1).max(0)) as u64 * 65535) / (size.max(2) as u64 - 1)) as u16 }

#[cfg(test)]
mod tests {
    use super::*;

    /// A link in the middle of a simulation: a queue served at `capacity` bits a second, a round trip of `base` milliseconds beside it
    /// - the decode and the draw of the page, the way back of the acknowledgement - and a little noise.
    struct Link {
        capacity: f64,
        base:     f64,
        /// When the queue is served to the end, milliseconds.
        free_at:  f64,
        noise:    u64,
        /// The page shows one frame in this many milliseconds at the most; 0 - as fast as they come.
        decode_ms: f64,
        shown_at:  f64,
        /// Wi-Fi: a jitter of 0 to 15 ms, a burst of 40 ms now and then, the acknowledgements in batches every 8 ms.
        wifi:      bool,
    }

    impl Link {
        fn new(capacity: f64, base: f64) -> Self { Self { capacity, base, free_at: 0.0, noise: 12345, decode_ms: 0.0, shown_at: 0.0, wifi: false }
        }

        fn wifi(capacity: f64) -> Self {
            Self { wifi: true, ..Self::new(capacity, 3.0) } }

        /// When a frame of `bytes` sent at `at` is acknowledged.
        fn ack_time(&mut self, at: f64, bytes: u32) -> f64 {
            self.noise = self.noise.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let mut jitter = ((self.noise >> 33) % 3000) as f64 / 1000.0 - 1.5;
            if self.wifi {
                jitter = ((self.noise >> 33) % 15000) as f64 / 1000.0;
                if (self.noise >> 20) % 100 == 0 {
                    jitter += 40.0;
                }
            }
            let start = at.max(self.free_at);
            self.free_at = start + bytes as f64 * 8000.0 / self.capacity;
            let mut shown = (self.free_at + self.base + jitter).max(self.shown_at + self.decode_ms);
            if self.wifi {
                shown = (shown / 8.0).ceil() * 8.0;
            }
            self.shown_at = shown;
            shown
        }
    }

    /// The sender of a display against a link: a frame every interval while fewer than `window` are in flight, of what the bitrate
    /// gives a frame; one acknowledgement at the time of the ack. `capacity` is of the time, in seconds. Returns the bitrate each
    /// second, and how many times it went down.
    fn run(rate: &mut Congestion, link: &mut Link, fps: u32, seconds: u32, capacity: impl Fn(u32) -> f64) -> (Vec<u32>, u32) {
        let interval = 1000.0 / fps as f64;
        let mut inflight: VecDeque<(f64, u32)> = VecDeque::new(); // ack time, id
        let (mut next_frame, mut id, mut downs, mut last) = (0.0, 0u32, 0, rate.bitrate());
        let mut each_second = Vec::new();
        let mut now = 0u64;
        rate.set_fps(fps);
        while now < seconds as u64 * 1000 {
            link.capacity = capacity((now / 1000) as u32);
            while inflight.front().is_some_and(|f| f.0 <= now as f64) {
                let (_, acked) = inflight.pop_front().unwrap();
                rate.acked(acked, now);
                let b = rate.bitrate();
                if b < last {
                    downs += 1;
                }
                last = b;
            }
            if now as f64 >= next_frame {
                if (inflight.len() as u32) < rate.window(Duration::from_secs_f64(interval / 1000.0)) {
                    id += 1;
                    let bytes = (rate.bitrate() as f64 / 8.0 / fps as f64) as u32;
                    rate.sent(id, bytes as usize, false, now);
                    inflight.push_back((link.ack_time(now as f64, bytes), id));
                    next_frame += interval;
                } else {
                    rate.blocked(now);
                }
            }
            if now % 1000 == 999 {
                each_second.push(rate.bitrate());
            }
            now += 1;
        }
        (each_second, downs)
    }

    #[test]
    fn stable_link_goes_up_and_never_down() {
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let (seconds, downs) = run(&mut rate, &mut Link::new(200e6, 20.0), 60, 60, |_| 200e6);
        assert_eq!(downs, 0, "no queue, no decrease");
        assert!(*seconds.last().unwrap() >= MAX_BITRATE * 9 / 10, "ended at {}", seconds.last().unwrap());
    }

    #[test]
    fn full_link_takes_the_bitrate_to_its_width() {
        let mut rate = Congestion::new(30_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let (seconds, _) = run(&mut rate, &mut Link::new(8e6, 20.0), 60, 40, |_| 8e6);
        for &b in &seconds[20..] {
            assert!((4_000_000..=9_000_000).contains(&b), "{b} bit/s on a link of 8 Mbit/s: {seconds:?}");
        }
    }

    #[test]
    fn growing_queue_is_a_decrease_not_a_blind_rise() {
        // the link is as wide as the bitrate at the start: it goes up from there, finds the queue growing and comes back
        let mut rate = Congestion::new(4_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let (seconds, downs) = run(&mut rate, &mut Link::new(10e6, 15.0), 60, 60, |_| 10e6);
        assert!(downs >= 1, "it went up past the link and came down: {seconds:?}");
        let end = *seconds.last().unwrap();
        assert!((5_000_000..=11_000_000).contains(&end), "ended at {end} on a link of 10 Mbit/s");
    }

    #[test]
    fn loss_of_capacity_then_recovery() {
        let mut rate = Congestion::new(20_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let width = |s: u32| if (30..60).contains(&s) { 4e6 } else { 40e6 };
        let (seconds, _) = run(&mut rate, &mut Link::new(40e6, 20.0), 60, 150, width);
        assert!(seconds[29] >= 15_000_000, "before: {}", seconds[29]);
        assert!(seconds[45] <= 4_500_000 && seconds[45] >= 1_500_000, "lost: {} on 4 Mbit/s", seconds[45]);
        assert!(seconds[59] <= 4_500_000, "still lost: {}", seconds[59]);
        assert!(seconds[149] >= 25_000_000, "recovered: {}", seconds[149]);
    }

    #[test]
    fn wifi_noise_does_not_take_the_bitrate_down() {
        // ample capacity, 3 ms and a jitter of up to 15, bursts of 40 ms, batched acknowledgements: no reason to go down
        let mut rate = Congestion::new(30_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let (seconds, downs) = run(&mut rate, &mut Link::wifi(100e6), 60, 30, |_| 100e6);
        assert!(seconds.iter().all(|&b| (28_000_000..=MAX_BITRATE).contains(&b)), "{downs} downs: {seconds:?}");
    }

    #[test]
    fn wifi_noise_at_a_real_limit_settles_at_the_link() {
        let mut rate = Congestion::new(13_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let (seconds, _) = run(&mut rate, &mut Link::wifi(8e6), 60, 60, |_| 8e6);
        let late = &seconds[25..];
        let mean = late.iter().map(|&b| b as f64).sum::<f64>() / late.len() as f64;
        assert!((6_000_000.0..=8_300_000.0).contains(&mean), "mean {mean}: {seconds:?}");
        assert!(late.iter().all(|&b| (4_500_000..=9_000_000).contains(&b)), "{seconds:?}");
    }

    #[test]
    fn floor_follows_the_pixels() {
        assert_eq!(floor_bitrate(1280, 720, 60), 1_105_920);
        assert_eq!(floor_bitrate(1920, 1080, 60), 2_488_320);
        assert_eq!(floor_bitrate(1920, 1080, 30), 2_000_000, "never under 2 Mbit/s over 720p");
        assert_eq!(floor_bitrate(320, 240, 30), MIN_BITRATE);
        assert_eq!(floor_bitrate(7680, 4320, 120), MAX_BITRATE / 2);
    }

    #[test]
    fn a_limit_of_the_data_the_encoder_cannot_hold_makes_fewer_frames() {
        // within the limit: all the frames
        assert_eq!(thinning(1.0, 7.4e6, 8e6, 60.0), 1.0);
        assert_eq!(thinning(1.0, 8.5e6, 8e6, 60.0), 1.0, "10 % over is let be");
        // over it: the share the limit allows of what was given
        let t = thinning(1.0, 3.2e6, 1.0e6, 60.0);
        assert!((t - 0.3125).abs() < 1e-9, "{t}");
        // never under the least frames a second
        assert_eq!(thinning(0.1, 3.2e6, 1.0e6, 60.0), LEAST_FPS / 60.0);
        // a limit raised or the picture still: the frames come back, step by step, not past all of them
        assert!((thinning(0.3, 0.2e6, 1.0e6, 60.0) - 0.39).abs() < 1e-9);
        assert_eq!(thinning(0.9, 0.2e6, 1.0e6, 60.0), 1.0);
        // in between: as it is
        assert_eq!(thinning(0.5, 0.9e6, 1.0e6, 60.0), 0.5);
    }

    #[test]
    fn a_slow_page_does_not_keep_the_bitrate_down() {
        // the link is wide, the page shows 40 frames a second whatever it is sent: the frames are held back and less is
        // acknowledged than the bitrate - that is not a full link
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let mut link = Link::new(200e6, 20.0);
        link.decode_ms = 25.0;
        let (seconds, _) = run(&mut rate, &mut link, 60, 60, |_| 200e6);
        // the frames queue at the page: the delay says so and the bitrate comes down, but it does not stay down
        assert!(*seconds.last().unwrap() >= 5_000_000, "{seconds:?}");
    }

    /// A stretch of motion - 60 frames a second, `ms` long, at `bitrate` - and then nothing for `quiet` ms: how many sharp frames the
    /// still picture costs, and when they came. The time goes by a millisecond.
    fn still_cost(level: u8, bitrate: u32, motion_ms: u64, quiet_ms: u64) -> Vec<u64> {
        let (mut settle, mut times) = (Settle::default(), Vec::new());
        let frame = (bitrate as f64 / 8.0 / 60.0) as usize;
        for now in 0..motion_ms + quiet_ms {
            if now < motion_ms && now % 16 == 0 {
                settle.change(now);
                settle.encoded(frame, false);
            }
            if settle.due(now, bitrate, level) {
                settle.sent();
                settle.encoded(200_000, true); // the key frame takes nothing of what the changes took
                times.push(now);
            }
        }
        times
    }

    #[test]
    fn a_still_screen_costs_two_sharp_frames_at_most() {
        // a second of motion at 4 Mbit/s, then a minute of nothing: one key frame at 300 ms, one at 1.5 s, and no more for ever
        let times = still_cost(0, 4_000_000, 1000, 60_000);
        assert_eq!(times.len(), 2, "{times:?}");
        let last = 992; // the last change of the motion
        assert!((last + SETTLE_AFTER_MS..last + SETTLE_AFTER_MS + 20).contains(&times[0]), "first at {}", times[0]);
        assert!((last + SETTLE_AGAIN_MS..last + SETTLE_AGAIN_MS + 20).contains(&times[1]), "second at {}", times[1]);
        // no change at all: nothing to make sharp
        assert!(still_cost(0, 4_000_000, 0, 60_000).is_empty());
    }

    #[test]
    fn small_changes_and_saving_power_make_no_sharp_frame() {
        // typing: a few hundred bytes now and then, 8 Mbit/s asked for: the changes took nothing of it
        let (mut settle, mut sharp) = (Settle::default(), 0);
        for now in 0..30_000u64 {
            if now % 400 == 0 {
                for k in 0..3 {
                    settle.change(now + k * 16);
                    settle.encoded(2500, false);
                }
            }
            if settle.due(now, 8_000_000, 0) {
                sharp += 1;
                settle.sent();
            }
        }
        assert_eq!(sharp, 0);
        // a machine that saves power sends nothing it has not sent before
        for level in [1, 2] {
            assert!(still_cost(level, 4_000_000, 1000, 10_000).is_empty(), "level {level}");
        }
        // a new stretch of motion has its sharp frames again, and the key frame is no part of what the changes took
        let mut settle = Settle::default();
        settle.change(0);
        settle.encoded(1_000_000, false);
        assert!(settle.due(300, 4_000_000, 0));
        settle.sent();
        settle.encoded(400_000, true);
        assert!(!settle.due(500, 4_000_000, 0), "not again before 1.5 s");
        settle.change(2000);
        assert_eq!(settle.taken, 0, "a change after a quiet moment is a new stretch");
        assert!(!settle.due(2300, 4_000_000, 0), "no motion in it");
    }

    /// The sender of a display against a link, as `run`, with sharp frames of a still picture: every `cycle` ms there is `motion` of
    /// them of frames, then the picture stands still, the sharp frame of it goes out - `sharp` bytes - and `again` ms after the picture
    /// changed again. Returns how many times the bitrate went down, where it ended, and how many sharp frames went.
    fn run_sharp(rate: &mut Congestion, link: &mut Link, seconds: u32, sharp: usize, aside: bool) -> (u32, u32, u32) {
        let (fps, interval) = (60u32, 1000.0 / 60.0);
        let (cycle, motion, again) = (1400u64, 1000u64, 1350u64);
        let mut inflight: VecDeque<(f64, u32)> = VecDeque::new();
        let (mut next_frame, mut id, mut downs, mut last, mut sharps) = (0.0, 0u32, 0, rate.bitrate(), 0);
        let mut settle = Settle::default();
        rate.set_fps(fps);
        for now in 0..seconds as u64 * 1000 {
            link.capacity = 12e6;
            while inflight.front().is_some_and(|f| f.0 <= now as f64) {
                let (_, acked) = inflight.pop_front().unwrap();
                rate.acked(acked, now);
                let b = rate.bitrate();
                downs += (b < last) as u32;
                last = b;
            }
            let phase = now % cycle;
            if phase < motion || phase >= again {
                if now as f64 >= next_frame {
                    if (inflight.len() as u32) < rate.window(Duration::from_secs_f64(interval / 1000.0)) {
                        id += 1;
                        let bytes = (rate.bitrate() as f64 / 8.0 / fps as f64) as u32;
                        rate.sent(id, bytes as usize, false, now);
                        settle.change(now);
                        settle.encoded(bytes as usize, false);
                        inflight.push_back((link.ack_time(now as f64, bytes), id));
                        next_frame += interval;
                    } else {
                        rate.blocked(now);
                    }
                }
            } else if inflight.is_empty() && settle.due(now, rate.bitrate(), 0) {
                id += 1;
                settle.sent();
                sharps += 1;
                rate.sent_as(id, sharp, true, aside, now);
                inflight.push_back((link.ack_time(now as f64, sharp as u32), id));
            }
        }
        (downs, rate.bitrate(), sharps)
    }

    #[test]
    fn sharp_frames_do_not_collapse_the_controller() {
        // 12 Mbit/s, the bitrate starts at 6 and may go to 8 ( so no queue of its own ): a second of motion, 0.35 s of stillness - a
        // sharp frame of 600 KB after 300 ms, 400 ms of the link - and the frames of the next motion go out right behind it, late by a
        // queue the link does not have. 85 times in two minutes.
        let start = |sharp_aside| {
            let mut rate = Congestion::new(6_000_000, MIN_BITRATE, 8_000_000, 0);
            run_sharp(&mut rate, &mut Link::new(12e6, 20.0), 120, 600_000, sharp_aside)
        };
        let (downs, end, sharps) = start(true);
        println!("settle aside: {downs} downs, ended at {end}, {sharps} sharp frames");
        assert!(sharps >= 60, "{sharps} sharp frames");
        assert_eq!(downs, 0, "the sharp frames and what waited behind them took the bitrate down");
        assert!(end >= 6_000_000, "ended at {end}");
        // and the flag never makes it worse ( the control is tolerant of one late frame in sixty: it is for the links where more of
        // them wait behind the sharp one )
        let (downs_plain, end_plain, _) = start(false);
        println!("settle not aside: {downs_plain} downs, ended at {end_plain}");
        assert!(downs_plain >= downs && end_plain <= end, "the flag makes it no worse");
    }

    #[test]
    fn the_silence_of_a_viewer_is_told_late_enough() {
        let mut silence = Silence::default();
        // the window is not full, or nothing is in flight: never
        for now in (0..20_000).step_by(100) {
            assert!(!silence.expired(now, 5, false, 2000));
        }
        // full with no acknowledgement: after the limit, then after twice, four times, eight times, and no sooner
        let mut fired = Vec::new();
        for now in 20_000..120_000u64 {
            if silence.expired(now, 5, true, 2000) {
                fired.push(now);
            }
        }
        assert_eq!(fired[..5], [21_900, 25_900, 33_900, 49_900, 65_900]);
        // an acknowledgement is progress: it starts the wait again, and the doubling
        let mut silence = Silence::default();
        let mut fired = 0;
        for now in 0..30_000u64 {
            if now % 1500 == 0 {
                silence.expired(now, (now / 1500) as u32 + 1, true, 2000); // a slow link: one frame in 1.5 s
            }
            fired += silence.expired(now, (now / 1500) as u32 + 1, true, 2000) as u32;
        }
        assert_eq!(fired, 0, "a slow link that still acknowledges is no silence");
    }

    #[test]
    fn the_silence_limit_follows_the_round_trip_and_the_bytes() {
        let mut rate = Congestion::new(8_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        assert_eq!(rate.silence_ms(0), 2000, "never under two seconds");
        assert_eq!(rate.silence_ms(30_000), 2000, "two frames of a desktop");
        // a key frame of 300 KB at what the link is said to take ( 2 Mbit/s at the most is counted ): 1.2 s to deliver, the way back thrice
        assert!(rate.silence_ms(300_000) >= 4500, "{}", rate.silence_ms(300_000));
        // a link that was found slow: 1 Mbit/s, 100 KB take 0.8 s
        rate.link = Some((1e6, 0));
        rate.target = 1e6;
        assert!(rate.silence_ms(100_000) >= 3400);
        // 8 round trips: a satellite
        let mut far = Congestion::new(8_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        far.sent(1, 1000, false, 0);
        far.acked(1, 600);
        assert_eq!(far.silence_ms(0), 4800);
        // what is unacknowledged is what the ring of the frames sent holds beyond the last acknowledged
        let mut rate = Congestion::new(8_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        for (id, bytes) in [(1u32, 100usize), (2, 200), (3, 400)] {
            rate.sent(id, bytes, false, id as u64);
        }
        assert_eq!(rate.unacked_bytes(0), 700);
        assert_eq!(rate.unacked_bytes(1), 600);
        assert_eq!(rate.unacked_bytes(3), 0);
    }

    #[test]
    fn a_viewer_that_never_answers_is_told_after_the_limit_on_a_simulated_link() {
        // a link that stops: frames go out while there is room, nothing comes back
        let mut rate = Congestion::new(8_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let mut link = Link::new(100e6, 20.0);
        let mut silence = Silence::default();
        let (mut inflight, mut id, mut fired_at, mut acked) = (VecDeque::<(f64, u32)>::new(), 0u32, None, 0u32);
        for now in 0..30_000u64 {
            // the link works for the first 4 seconds
            while inflight.front().is_some_and(|f| f.0 <= now as f64 && now < 4000) {
                acked = inflight.pop_front().unwrap().1;
                rate.acked(acked, now);
            }
            if now % 17 == 0 && (inflight.len() as u32) < rate.window(Duration::from_millis(17)) {
                id += 1;
                rate.sent(id, 16_000, false, now);
                inflight.push_back((link.ack_time(now as f64, 16_000), id));
            }
            let full = inflight.len() as u32 >= rate.window(Duration::from_millis(17));
            if silence.expired(now, acked, full && !inflight.is_empty(), rate.silence_ms(rate.unacked_bytes(acked))) {
                fired_at.get_or_insert(now);
            }
        }
        let at = fired_at.expect("the silence was told");
        assert!((5950..=6100).contains(&at), "told at {at} ms: 2 s after the last acknowledgement at 4 s");
    }

    #[test]
    fn viewers_limit_is_kept() {
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        assert!(rate.set_max(2_000_000));
        assert_eq!(rate.bitrate(), 2_000_000);
        let (seconds, _) = run(&mut rate, &mut Link::new(200e6, 20.0), 60, 30, |_| 200e6);
        assert!(seconds.iter().all(|&b| b <= 2_000_000), "{seconds:?}");
        assert!(!rate.set_max(u32::MAX), "the limit lifted: the encoder is told nothing until it goes up");
        assert_eq!(rate.max, MAX_BITRATE);
    }

    #[test]
    fn a_still_screen_does_not_run_the_bitrate_away() {
        // frames of a few hundred bytes: what is acknowledged is far under the bitrate, which must not follow it up
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        let mut link = Link::new(200e6, 20.0);
        let mut ack = Vec::new();
        for id in 1..=300u32 {
            let at = id as u64 * 100;
            rate.sent(id, 300, false, at);
            ack.push((link.ack_time(at as f64, 300) as u64, id));
            for &(t, a) in ack.iter().filter(|a| a.0 <= at && a.1 + 1 >= id) {
                rate.acked(a, t);
            }
        }
        assert!(rate.bitrate() <= 15_000_000, "{}", rate.bitrate());
    }

    #[test]
    fn window_follows_the_round_trip() {
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        assert_eq!(rate.window(Duration::from_micros(16_666)), IN_FLIGHT, "nothing measured yet");
        for (id, rtt) in [(1u32, 12u64), (2, 12)] {
            rate.sent(id, 1000, false, id as u64 * 20);
            rate.acked(id, id as u64 * 20 + rtt);
        }
        assert_eq!(rate.window(Duration::from_micros(16_666)), 2, "12 ms at 60 fps");
        let mut slow = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        slow.sent(1, 1000, false, 0);
        slow.acked(1, 45);
        assert_eq!(slow.window(Duration::from_micros(16_666)), 4, "45 ms at 60 fps");
        assert_eq!(slow.window(Duration::from_micros(33_333)), 2, "45 ms at 30 fps");
        assert_eq!(slow.window(Duration::from_micros(8_333)), MAX_IN_FLIGHT, "45 ms at 120 fps");
    }

    #[test]
    fn codec_is_the_best_all_viewers_decode() {
        let both = [Codec::H265, Codec::H264];
        assert_eq!(pick_codec(&both, [3u8, 3].into_iter()), Codec::H265);
        assert_eq!(pick_codec(&both, [3u8, 1].into_iter()), Codec::H264, "one of them decodes H.264 only");
        assert_eq!(pick_codec(&both, [2u8].into_iter()), Codec::H265);
        assert_eq!(pick_codec(&both, std::iter::empty()), Codec::H265, "nobody asks");
        assert_eq!(pick_codec(&[Codec::H264], [3u8].into_iter()), Codec::H264, "the machine makes H.264 only");
    }

    #[test]
    fn start_bitrate_follows_the_pixels() {
        assert_eq!(start_bitrate(2560, 1440, 60, Codec::H264), 22_118_400);
        assert!(start_bitrate(2560, 1440, 60, Codec::H265) < start_bitrate(2560, 1440, 60, Codec::H264));
        assert_eq!(start_bitrate(320, 240, 30, Codec::H264), MIN_BITRATE);
        assert_eq!(start_bitrate(7680, 4320, 120, Codec::H264), MAX_BITRATE);
    }

    /// Saving power: the frame rate and the bitrate only go down with the level, a page cannot ask for more, and the level is kept in
    /// the range the numbers are defined for.
    #[test]
    fn saving_lowers_the_caps() {
        assert_eq!(fps_cap(0), MAX_FPS);
        assert!(fps_cap(0) > fps_cap(1) && fps_cap(1) > fps_cap(2) && fps_cap(2) >= 1);
        assert!(bitrate_cap(0) > bitrate_cap(1) && bitrate_cap(1) > bitrate_cap(2) && bitrate_cap(2) >= MIN_BITRATE);
        // what a page asks of the frame rate goes through the same cap as reconcile applies
        for asked in [1, 15, 30, 60, 120] {
            assert!(asked.min(fps_cap(1)) <= 30 && asked.min(fps_cap(2)) <= 15);
        }
        // a rate under the cap is the page's
        assert_eq!(10u32.min(fps_cap(2)), 10);
        // the congestion control takes the cap as the limit of the viewers, and goes down to it at once
        let mut rate = Congestion::new(10_000_000, MIN_BITRATE, MAX_BITRATE, 0);
        assert!(rate.set_max(bitrate_cap(1)));
        assert_eq!(rate.bitrate(), bitrate_cap(1));
        assert!(!rate.set_max(bitrate_cap(1)), "the same cap again: nothing is told");
        assert!(rate.set_max(bitrate_cap(2)));
        assert_eq!(rate.bitrate(), bitrate_cap(2));
        // the level of the system is clamped, and a change makes the threads of the displays look again
        let before = CHANGED.load(Ordering::Relaxed);
        set_saving(7);
        assert_eq!(saving(), 2);
        assert_ne!(CHANGED.load(Ordering::Relaxed), before);
        set_saving(0);
        assert_eq!(saving(), 0);
    }

    /// A thread of a display that has nothing to do sleeps long on a phone only: elsewhere it keeps its frame interval.
    #[test]
    fn the_idle_wait_is_a_phones() {
        let interval = Duration::from_micros(16_666);
        if cfg!(target_os = "android") {
            assert!(idle_wait(interval) >= Duration::from_millis(500));
        } else {
            assert_eq!(idle_wait(interval), interval);
        }
    }

    /// A display of no size yet, or a pointer far outside: the fraction is a number, not a panic.
    #[test]
    fn the_pointer_fraction_never_panics() {
        assert_eq!(fraction(5, 0), 0);
        assert_eq!(fraction(-7, 1920), 0);
        assert_eq!(fraction(5000, 1920), 65535);
        assert_eq!(fraction(960, 1921), 32767);
    }
}
