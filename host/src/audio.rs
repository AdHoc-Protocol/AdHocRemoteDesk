// The sound of the session, in Opus: one packet is 20 ms.
//
// The machine to the pages: what the machine plays, 48 kHz stereo, `BITRATE` - one capture and one encoding, the packet to every
// viewer with the sound on. Silence is not sent: a system that plays nothing gives nothing. The page that controls the machine to it:
// its microphone, 48 kHz mono, decoded and played on the output of the machine. A small queue smooths the arrival; what is late by
// more than `MIC_MAX_MS` is dropped. How the sound is taken and played is the system's: `os::sound`, 16-bit samples, little endian,
// the channels interleaved.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use arc_swap::ArcSwapOption;

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

pub const RATE: u32 = 48_000;
/// Samples of a packet to the page: 20 ms of stereo.
const FRAME: usize = RATE as usize / 50 * 2;
/// Bits a second of the machine's sound: music clear, about a tenth of the raw 1.5 Mbit/s.
const BITRATE: i32 = 128_000;
/// The microphone starts to play once this much is queued.
const MIC_START_MS: usize = 60;
const MIC_MAX_MS: usize = 300;
/// Samples of a packet from the microphone: 20 ms of mono.
const MIC_FRAME: usize = RATE as usize / 50;

/// The sound of the machine being captured now: set to stop it. Its lock also orders the changes of `LISTENERS`.
static CAPTURE: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
/// The microphone of the page playing on the machine now.
static MIC: Mutex<Option<Arc<Mic>>> = Mutex::new(None);

/// A viewer with the sound on.
struct Listener {
    conn:   Arc<Connection>,
    /// Packets given to its transport and not taken by it yet. A slow link holds them up: past `AHEAD` the sound is dropped for this
    /// viewer - it would come late, and hold back the video behind it.
    queued: AtomicU32,
}

/// The viewers with the sound on: read by every packet, without a lock.
static LISTENERS: ArcSwapOption<Vec<Arc<Listener>>> = ArcSwapOption::const_empty();

/// Buffers of packets the transport has sent: the next packets go in them - a packet costs no allocation.
static SPARE: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
const SPARE_KEPT: usize = (AHEAD as usize + 1) * 8; // as many as can wait for the most viewers

struct Mic {
    stop:  AtomicBool,
    /// The packets of the page, mono, and the samples of one: the longest Opus packet is 120 ms.
    decoder: Mutex<(crate::opus::Decoder, Box<[i16; RATE as usize / 1000 * 120]>)>,
    /// Samples, stereo, decoded.
    queue:   Mutex<VecDeque<i16>>,
    /// Notified by each packet that comes: a player with nothing to play waits for it.
    arrived: Condvar,
    rate:    u32,
}

const AHEAD: u32 = 3;

pub fn register() {
    actor0::working::on_receive_d::Viewer_AudioControl.add(on_audio_control);
    actor0::working::on_receive_d::Viewer_MicrophoneControl.add(on_microphone_control);
    actor0::working::on_receive_d::AudioPacket.add(on_audio_packet);
    actor0::working::on_serialize_d::AudioPacket.add(on_sent);
}

/// A packet is on the wire: one less waits for the transport of its viewer, and its buffer takes the next packet.
fn on_sent(packet: &mut AudioPacket, conn: &Connection, _: &Actor0) {
    if let Some(listener) = LISTENERS.load().as_deref().and_then(|all| all.iter().find(|l| std::ptr::eq(Arc::as_ptr(&l.conn), conn))) {
        let _ = listener.queued.try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1)); // one of a listener before: none
    }
    if let Some(mut data) = packet.data.take() {
        data.clear();
        let mut spare = SPARE.lock().unwrap();
        if spare.len() < SPARE_KEPT {
            spare.push(data);
        }
    }
}

/// All zeros: silence, not sent.
fn silent(bytes: &[u8]) -> bool {
    bytes.chunks(64).all(|c| c.iter().fold(0u8, |a, &b| a | b) == 0)
}

/// The viewer on `conn` hears the sound of the machine: the capture starts with the first one.
pub fn start(conn: Arc<Connection>) {
    let mut capture = CAPTURE.lock().unwrap();
    let mut all = LISTENERS.load_full().map(|a| (*a).clone()).unwrap_or_default();
    if all.iter().any(|l| Arc::ptr_eq(&l.conn, &conn)) {
        return;
    }
    all.push(Arc::new(Listener { conn, queued: AtomicU32::new(0) }));
    LISTENERS.store(Some(Arc::new(all)));
    if capture.is_none() {
        let flag = Arc::new(AtomicBool::new(false));
        *capture = Some(flag.clone());
        std::thread::Builder::new().name("sound".into()).spawn(move || capture_sound(&flag)).expect("the thread of the sound");
    }
}

/// The viewer on `conn` hears it no more: the capture stops with the last one.
pub fn stop(conn: &Connection) {
    let mut capture = CAPTURE.lock().unwrap();
    let Some(mut all) = LISTENERS.load_full().map(|a| (*a).clone()) else { return };
    let before = all.len();
    all.retain(|l| !std::ptr::eq(Arc::as_ptr(&l.conn), conn));
    if all.len() == before {
        return;
    }
    let nobody = all.is_empty();
    LISTENERS.store(if nobody { None } else { Some(Arc::new(all)) });
    if nobody {
        if let Some(flag) = capture.take() {
            flag.store(true, Ordering::Release);
            tsay!("🔇", Quiet, SoundOff);
        }
    }
}

/// The microphone stops: the control passed, or the viewer that controls left.
pub fn mic_off() {
    if let Some(mic) = MIC.lock().unwrap().take() {
        mic.stop.store(true, Ordering::Release);
        tsay!("🎙️", Quiet, MicOff);
    }
}

fn on_audio_control(control: Viewer_AudioControl, conn: &Connection, _actor: &Actor0) {
    if !control.enable {
        return stop(conn);
    }
    if !crate::session::allowed().sound {
        return; // the user of the machine does not let the viewers hear it
    }
    if let Some(conn) = crate::session::viewer(conn) {
        start(conn);
    }
}

/// Only the microphone of the viewer that controls the machine plays.
fn on_microphone_control(control: Viewer_MicrophoneControl, conn: &Connection, _actor: &Actor0) {
    if !control.enable && crate::session::controls(conn) {
        mic_off();
    }
    // on: it starts with the first packet - the packet tells the rate
}

fn on_audio_packet(packet: &mut AudioPacket, conn: &Connection, _actor: &Actor0) {
    if let Some(data) = packet.data.as_deref() {
        microphone(conn, data, 0);
    }
}

/// A packet of the microphone of the page, from the stream or from a datagram ( src/lossy.rs ); `lost` - how many packets went
/// missing just before it: the decoder makes up their sound, so the sound goes on without a click.
pub fn microphone(conn: &Connection, data: &[u8], lost: u32) {
    if !crate::session::controls(conn) || !crate::session::allowed().microphone {
        return;
    }
    let rate = RATE; // the microphone of the page: 48 kHz mono

    let mic = {
        let mut slot = MIC.lock().unwrap();
        match &*slot {
            Some(mic) if mic.rate == rate && !mic.stop.load(Ordering::Acquire) => mic.clone(),
            _ => {
                if let Some(old) = slot.take() {
                    old.stop.store(true, Ordering::Release);
                }
                let Some(decoder) = crate::opus::Decoder::new(1) else { return };
                let mic = Arc::new(Mic {
                    stop: AtomicBool::new(false),
                    decoder: Mutex::new((decoder, Box::new([0; RATE as usize / 1000 * 120]))),
                    queue: Mutex::new(VecDeque::with_capacity(rate as usize)),
                    arrived: Condvar::new(),
                    rate,
                });
                *slot = Some(mic.clone());
                let (player, conn) = (mic.clone(), crate::session::viewer(conn));
                std::thread::Builder::new()
                    .name("microphone".into())
                    .spawn(move || {
                        if let Err(e) = play(&player) {
                            tsay!("🎙️", Bad, MicCannotPlay, e);
                            if let Some(conn) = conn {
                                actor0::working::transmitter::send_machine_microphone_error(Machine_MicrophoneError, &conn);
                            }
                            player.stop.store(true, Ordering::Release);
                        }
                    })
                    .expect("the thread of the microphone");
                tsay!("🎙️", News, MicOn);
                mic
            }
        }
    };

    let mut decoding = mic.decoder.lock().unwrap();
    let (decoder, pcm) = &mut *decoding;
    // the packets lost before this one, as the decoder guesses them: 20 ms each
    let mut made_up = 0;
    for _ in 0..lost.min(3) {
        match decoder.conceal(&mut pcm[made_up..made_up + MIC_FRAME], MIC_FRAME) {
            Some(n) => made_up += n,
            None => break,
        }
    }
    let concealed: Vec<i16> = pcm[..made_up].iter().flat_map(|&v| [v, v]).collect();
    let Some(n) = decoder.decode(data, &mut pcm[..]) else { return };
    let mut queue = mic.queue.lock().unwrap();
    // mono to both channels of the output
    queue.extend(concealed);
    queue.extend(pcm[..n].iter().flat_map(|&v| [v, v]));
    drop(decoding);
    let max = rate as usize * MIC_MAX_MS / 1000 * 2;
    if queue.len() > max {
        let late = queue.len() - max;
        queue.drain(..late);
    }
    drop(queue);
    mic.arrived.notify_one();
}

/// A player of the microphone that has nothing to play waits here for the next packet of the page, `max` at most - a system whose
/// output does not ask for samples itself ( PulseAudio's simple API on Linux, the loop of the audio track on Android ).
#[cfg_attr(not(any(all(target_os = "linux", feature = "native"), target_os = "android")), allow(dead_code))] // the outputs of the other systems ask for the samples
pub fn wait_for_microphone(max: Duration) {
    let Some(mic) = MIC.lock().unwrap().clone() else { return std::thread::sleep(max) };
    let queue = mic.queue.lock().unwrap();
    let _ = mic.arrived.wait_timeout(queue, max);
}

/// The sound of the machine to the pages, until `stop`: the system gives it in pieces of its own size, encoded in packets of 20 ms -
/// once, each page gets a copy of its own, the transport of each connection takes its pack.
fn capture_sound(stop: &AtomicBool) {
    let Some(mut encoder) = crate::opus::Encoder::new(2, BITRATE) else {
        return tsay!("🔇", Bad, SoundNoEncoder);
    };
    let mut packet = [0u8; crate::opus::MAX_PACKET];
    let mut out: Vec<i16> = Vec::with_capacity(FRAME);
    let mut deliver = |bytes: &[u8]| {
        if silent(bytes) {
            return;
        }
        let mut samples = bytes.chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]));
        loop {
            out.extend(samples.by_ref().take(FRAME - out.len()));
            if out.len() < FRAME {
                break;
            }
            let encoded = encoder.encode(&out, &mut packet);
            out.clear();
            let Some(len) = encoded else { continue };
            for listener in LISTENERS.load().as_deref().into_iter().flatten() {
                // the viewer has the channel of datagrams up ( src/lossy.rs ): the packet goes there, and a late one is dropped
                // there, not held on the stream
                if crate::lossy::send_audio(&listener.conn, &packet[..len]) {
                    continue;
                }
                if listener.queued.load(Ordering::Acquire) >= AHEAD {
                    continue; // late for this one: dropped
                }
                let mut data = SPARE.lock().unwrap().pop().unwrap_or_else(|| Vec::with_capacity(crate::opus::MAX_PACKET));
                data.extend_from_slice(&packet[..len]);
                listener.queued.fetch_add(1, Ordering::AcqRel);
                if !actor0::working::transmitter::send_audio_packet(AudioPacket { data: Some(data) }, &listener.conn) {
                    listener.queued.fetch_sub(1, Ordering::AcqRel); // the queue is full: this sound is late anyway
                }
            }
        }
    };
    tsay!("🔊", News, SoundOn);
    if let Err(e) = crate::os::sound::capture(stop, &mut deliver) {
        tsay!("🔇", Bad, SoundCannotCapture, e);
    }
}

/// The microphone of the page on the output of the machine, until `mic.stop`: it starts once `MIC_START_MS` are queued, and
/// waits for as much again when the queue runs dry.
fn play(mic: &Mic) -> Result<(), crate::video::Error> {
    let start = mic.rate as usize * MIC_START_MS / 1000 * 2;
    let mut playing = false;
    let mut fill = |dst: &mut [i16]| -> usize {
        let mut queue = mic.queue.lock().unwrap();
        if !playing {
            if queue.len() < start {
                return 0;
            }
            playing = true;
        }
        let n = dst.len().min(queue.len()) & !1;
        if n == 0 {
            playing = false;
            return 0;
        }
        for (d, s) in dst[..n].iter_mut().zip(queue.drain(..n)) {
            *d = s;
        }
        n
    };
    crate::os::sound::play(mic.rate, &mic.stop, &mut fill)
}
