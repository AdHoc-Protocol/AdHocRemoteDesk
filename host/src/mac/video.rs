// The video on macOS: ScreenCaptureKit gives the frames of a display already scaled and in NV12, VideoToolbox encodes them in the
// hardware of the Mac, as H.264 or H.265 - the frame is not copied on the way. The pointer is drawn into the frames.

use std::cell::RefCell;
use std::ffi::{c_char, c_void};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, SyncSender};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass};
use objc2_core_foundation::{CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::{
    kCGColorSpaceSRGB, kCGDisplayStreamYCbCrMatrix_ITU_R_709_2, CGDirectDisplayID, CGDisplayBounds, CGDisplayCopyDisplayMode, CGDisplayMode, CGGetActiveDisplayList,
    CGMainDisplayID,
};
use objc2_core_media::{
    kCMTimeInvalid, CMBlockBuffer, CMSampleBuffer, CMTime, CMVideoFormatDescriptionGetH264ParameterSetAtIndex, CMVideoFormatDescriptionGetHEVCParameterSetAtIndex,
};
use objc2_core_video::CVImageBuffer;
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::{SCContentFilter, SCDisplay, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamOutput, SCStreamOutputType};
use objc2_video_toolbox::{
    kVTCompressionPropertyKey_AllowFrameReordering, kVTCompressionPropertyKey_AverageBitRate, kVTCompressionPropertyKey_DataRateLimits,
    kVTCompressionPropertyKey_ExpectedFrameRate, kVTCompressionPropertyKey_MaxFrameDelayCount, kVTCompressionPropertyKey_MaxKeyFrameInterval,
    kVTCompressionPropertyKey_ProfileLevel, kVTCompressionPropertyKey_RealTime, kVTEncodeFrameOptionKey_ForceKeyFrame, kVTProfileLevel_H264_Baseline_AutoLevel,
    kVTProfileLevel_H264_High_AutoLevel, kVTProfileLevel_HEVC_Main_AutoLevel, kVTVideoEncoderSpecification_EnableHardwareAcceleratedVideoEncoder,
    kVTVideoEncoderSpecification_EnableLowLatencyRateControl, kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder, VTCompressionOutputCallback,
    VTCompressionSession, VTEncodeInfoFlags, VTSessionSetProperty,
};

use super::annexb;
use crate::video::{Codec, Error, Next, Pointer, Unit};

/// The largest side the H.264 encoder of the Mac takes.
const MAX_SIDE: u32 = 4096;
/// NV12, video range: '420v'.
const NV12: u32 = 0x3432_3076;
/// H.264: 'avc1'.
const H264: u32 = 0x6176_6331;
/// H.265: 'hvc1'.
const H265: u32 = 0x6876_6331;
/// The fastest the capture goes: the displays of the Mac run up to 120 Hz.
const MAX_FPS: u32 = 120;

/// A display of the machine: its place in the virtual screen.
#[derive(Clone, Debug)]
pub struct Display {
    pub screen:  u8,
    pub x:       i32,
    pub y:       i32,
    /// Pixels.
    pub width:   u32,
    pub height:  u32,
    pub name:    String,
    pub primary: bool,
    pub(super) id:     CGDirectDisplayID,
    /// Points, as the input is given.
    pub(super) bounds: CGRect,
}

// SAFETY: the rectangle is plain numbers
unsafe impl Send for Display {}

/// The displays macOS has active; 16 at most.
pub fn displays() -> Vec<Display> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    if unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) }.0 != 0 {
        return Vec::new();
    }
    let main = CGMainDisplayID();
    ids[..count as usize]
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let bounds = CGDisplayBounds(id);
            let mode = CGDisplayCopyDisplayMode(id);
            let (pw, ph) = mode.as_deref().map_or((bounds.size.width as usize, bounds.size.height as usize), |m| (CGDisplayMode::pixel_width(Some(m)), CGDisplayMode::pixel_height(Some(m))));
            let scale = if bounds.size.width > 0.0 { pw as f64 / bounds.size.width } else { 1.0 };
            Display {
                screen: i as u8,
                x: (bounds.origin.x * scale) as i32,
                y: (bounds.origin.y * scale) as i32,
                width: pw as u32,
                height: ph as u32,
                name: format!("Display {id}"),
                primary: id == main,
                id,
                bounds,
            }
        })
        .collect()
}

/// The display of the pointer: the user works there.
pub fn active(displays: &[Display]) -> Option<u8> {
    let event = objc2_core_graphics::CGEvent::new(None)?;
    let p = objc2_core_graphics::CGEvent::location(Some(&event));
    displays
        .iter()
        .find(|d| p.x >= d.bounds.origin.x && p.y >= d.bounds.origin.y && p.x < d.bounds.origin.x + d.bounds.size.width && p.y < d.bounds.origin.y + d.bounds.size.height)
        .map(|d| d.screen)
}

/// The encoder of the Mac is the only one.
pub fn software_only() {}

pub fn startup() -> Result<(), Error> { Ok(()) }

/// What fails is told as it is: the video starts again by `Restart` only.
pub fn lost(_e: &Error) -> bool { false }

// ── ScreenCaptureKit ──

/// A frame of ScreenCaptureKit: the pixel buffer it gave, kept until the next.
struct Image(CFRetained<CVImageBuffer>);

// SAFETY: a pixel buffer is not changed once delivered, and goes to the encoder of one thread
unsafe impl Send for Image {}

/// What the capture and the encoder give, shared with the queue of ScreenCaptureKit and the threads of VideoToolbox.
#[derive(Default)]
pub(super) struct Shared {
    latest: Mutex<Latest>,
    /// Wakes `next`: a frame came, or the encoder gave an access unit.
    wake:   Condvar,
    sound:  Mutex<Option<Sound>>,
    /// The encoder makes H.265, not H.264: what its callback needs to know.
    hevc:   AtomicBool,
}

#[derive(Default)]
struct Latest {
    image: Option<Image>,
    /// Grows with every frame.
    seq:   u64,
    /// What the encoder gave since `poll`: the access units, in the order of the frames.
    units: Vec<Unit>,
    /// The numbers of the frames that came out of the encoder with no access unit: dropped, or failed.
    lost:  Vec<u64>,
}

/// The sound - 16-bit stereo, little endian - in pieces to `sound::capture`, which gives them back to be filled again.
pub(super) struct Sound {
    full:    SyncSender<Vec<u8>>,
    empty:   Receiver<Vec<u8>>,
    /// The bytes of a block buffer of more than one piece.
    scratch: Vec<u8>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "RemoteDeskCaptureOutput"]
    #[ivars = Arc<Shared>]
    pub(super) struct Output;

    unsafe impl NSObjectProtocol for Output {}

    unsafe impl SCStreamOutput for Output {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        unsafe fn did_output(&self, _stream: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            let shared = self.ivars();
            if kind == SCStreamOutputType::Screen {
                // a frame of no change carries no image
                if let Some(image) = unsafe { sample.image_buffer() } {
                    let mut latest = shared.latest.lock().unwrap();
                    latest.image = Some(Image(image));
                    latest.seq += 1;
                    drop(latest);
                    shared.wake.notify_all();
                }
            } else if kind == SCStreamOutputType::Audio {
                if let Some(sound) = &mut *shared.sound.lock().unwrap() {
                    let mut piece = sound.empty.try_recv().unwrap_or_default();
                    if unsafe { pcm16(sample, &mut sound.scratch, &mut piece) } {
                        let _ = sound.full.try_send(piece);
                    }
                }
            }
        }
    }
);

impl Output {
    pub(super) fn new(shared: Arc<Shared>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(shared);
        unsafe { msg_send![super(this), init] }
    }
}

/// The bytes of `block`: where they are when they are of one piece, else copied into `scratch`.
unsafe fn bytes_of<'a>(block: &'a CMBlockBuffer, scratch: &'a mut Vec<u8>) -> Option<&'a [u8]> {
    let (mut here, mut total, mut data) = (0usize, 0usize, std::ptr::null_mut::<c_char>());
    if unsafe { block.data_pointer(0, &mut here, &mut total, &mut data) } == 0 && !data.is_null() && here == total {
        // valid while the block is referenced: the caller holds it
        return Some(unsafe { std::slice::from_raw_parts(data as *const u8, total) });
    }
    let length = unsafe { block.data_length() };
    scratch.clear();
    scratch.resize(length, 0);
    if length == 0 || unsafe { block.copy_data_bytes(0, length, NonNull::new(scratch.as_mut_ptr() as *mut c_void)?) } != 0 {
        return None;
    }
    Some(scratch)
}

/// The sound of ScreenCaptureKit - 32-bit float, the channels one after the other - into `out` as 16-bit stereo interleaved.
unsafe fn pcm16(sample: &CMSampleBuffer, scratch: &mut Vec<u8>, out: &mut Vec<u8>) -> bool {
    let Some(block) = (unsafe { sample.data_buffer() }) else { return false };
    let frames = unsafe { sample.num_samples() } as usize;
    let Some(raw) = (unsafe { bytes_of(&block, scratch) }) else { return false };
    if frames == 0 || raw.len() < frames * 4 {
        return false;
    }
    let left = &raw[..frames * 4];
    let right = if raw.len() >= frames * 8 { &raw[frames * 4..frames * 8] } else { left };
    out.clear();
    out.reserve(frames * 4);
    for (l, r) in left.chunks_exact(4).zip(right.chunks_exact(4)) {
        for v in [l, r] {
            let v = f32::from_le_bytes([v[0], v[1], v[2], v[3]]);
            out.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    true
}

struct Content(Retained<SCShareableContent>);

// SAFETY: the content is read only
unsafe impl Send for Content {}

/// What ScreenCaptureKit can capture: it asks for the permission Screen Recording the first time.
fn shareable() -> Result<Retained<SCShareableContent>, Error> {
    let (tx, rx) = channel::<Result<Content, String>>();
    let block = RcBlock::new(move |content: *mut SCShareableContent, error: *mut NSError| {
        let got = match unsafe { Retained::retain(content) } {
            Some(c) => Ok(Content(c)),
            None => Err(unsafe { error.as_ref() }.map(|e| e.localizedDescription().to_string()).unwrap_or_else(|| String::from("no content"))),
        };
        let _ = tx.send(got);
    });
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&block) };
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(c)) => Ok(c.0),
        Ok(Err(e)) => Err(format!("the screen cannot be captured: {e} - is Screen Recording allowed?").into()),
        Err(_) => Err("ScreenCaptureKit did not answer".into()),
    }
}

/// A stream of ScreenCaptureKit, stopped when dropped.
pub(super) struct Capture {
    stream:  Retained<SCStream>,
    _output: Retained<Output>,
    _queue:  DispatchRetained<DispatchQueue>,
}

impl Drop for Capture {
    fn drop(&mut self) { unsafe { self.stream.stopCaptureWithCompletionHandler(None) }; }
}

impl Capture {
    /// The display `id`: `width` × `height` pixels of NV12 at `fps` - or its sound only, when `sound`.
    pub(super) fn start(id: CGDirectDisplayID, width: u32, height: u32, fps: u32, shared: Arc<Shared>, sound: bool) -> Result<Self, Error> {
        let content = shareable()?;
        let displays = unsafe { content.displays() };
        let display: Retained<SCDisplay> = displays.iter().find(|d| unsafe { d.displayID() } == id).ok_or("the display is gone")?;
        unsafe {
            let filter = SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), &display, &NSArray::new());
            let config = SCStreamConfiguration::new();
            config.setWidth(width as usize);
            config.setHeight(height as usize);
            config.setPixelFormat(NV12);
            // a little shorter than the interval of the frames: a frame that comes a moment early is not left for the next one; the
            // loop of the video keeps the rate
            config.setMinimumFrameInterval(CMTime::new(85, fps.clamp(1, MAX_FPS) as i32 * 100));
            // the colours as the page takes them: sRGB, the matrix of BT.709
            config.setColorSpaceName(kCGColorSpaceSRGB);
            config.setColorMatrix(kCGDisplayStreamYCbCrMatrix_ITU_R_709_2);
            config.setShowsCursor(true);
            // the frames the capture waits for at once: the last one kept here, the ones in the encoder, and some for the capture
            config.setQueueDepth(6);
            if sound {
                config.setCapturesAudio(true);
                config.setSampleRate(crate::audio::RATE as isize);
                config.setChannelCount(2);
                config.setExcludesCurrentProcessAudio(true);
            }
            let stream = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &config, None);
            let output = Output::new(shared);
            let queue = DispatchQueue::new("rdp.capture", None);
            let kind = if sound { SCStreamOutputType::Audio } else { SCStreamOutputType::Screen };
            stream.addStreamOutput_type_sampleHandlerQueue_error(ProtocolObject::from_ref(&*output), kind, Some(&queue)).map_err(|e| e.localizedDescription().to_string())?;
            let (tx, rx) = channel::<Option<String>>();
            let done = RcBlock::new(move |error: *mut NSError| {
                let _ = tx.send(error.as_ref().map(|e| e.localizedDescription().to_string()));
            });
            stream.startCaptureWithCompletionHandler(Some(&done));
            match rx.recv_timeout(Duration::from_secs(10)) {
                Ok(None) => Ok(Self { stream, _output: output, _queue: queue }),
                Ok(Some(e)) => Err(format!("the capture does not start: {e}").into()),
                Err(_) => Err("the capture did not start".into()),
            }
        }
    }
}

/// The sound of the capture, for `sound::capture`: the pieces go to `full`, come back by `empty`.
pub(super) fn sound_capture(full: SyncSender<Vec<u8>>, empty: Receiver<Vec<u8>>) -> Result<Capture, Error> {
    let display = displays().into_iter().find(|d| d.primary).ok_or("no display")?;
    let shared = Arc::new(Shared::default());
    *shared.sound.lock().unwrap() = Some(Sound { full, empty, scratch: Vec::new() });
    Capture::start(display.id, 2, 2, 1, shared, true)
}


// ── VideoToolbox ──

struct Session(CFRetained<VTCompressionSession>);

/// The callback of the encoder, on a thread of VideoToolbox: `refcon` is the `Shared` of the source.
unsafe extern "C-unwind" fn encoded(refcon: *mut c_void, frame: *mut c_void, status: i32, _flags: VTEncodeInfoFlags, sample: *mut CMSampleBuffer) {
    if refcon.is_null() {
        return;
    }
    let shared = unsafe { &*(refcon as *const Shared) };
    let codec = if shared.hevc.load(Ordering::Relaxed) { Codec::H265 } else { Codec::H264 };
    let unit = if status != 0 || sample.is_null() { None } else { unsafe { annex_b(&*sample, codec) } };
    let mut latest = shared.latest.lock().unwrap();
    match unit {
        Some(unit) => latest.units.push(unit),
        // the frame has no unit: the number it was given tells which
        None => latest.lost.push(frame as usize as u64),
    }
    drop(latest);
    shared.wake.notify_all();
}

thread_local! {
    /// The bytes of an access unit of more than one piece, on a thread of VideoToolbox.
    static SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// An access unit of VideoToolbox - NAL units after their 4-byte lengths - in Annex B: start codes, the parameter sets in front
/// of a key frame. The units are copied once, into the buffer of the frame: a length and a start code are of the same size.
unsafe fn annex_b(sample: &CMSampleBuffer, codec: Codec) -> Option<Unit> {
    let block = unsafe { sample.data_buffer() }?;
    SCRATCH.with_borrow_mut(|scratch| {
        let avcc = unsafe { bytes_of(&block, scratch) }?;
        let (data, keyframe) = annexb::convert(codec, avcc, crate::video::buffer(), |data| unsafe { parameter_sets(sample, codec, data) })?;
        Some(Unit { data, keyframe })
    })
}

/// The parameter sets of the stream of `sample`, each after a start code: SPS and PPS, and VPS before them for H.265.
unsafe fn parameter_sets(sample: &CMSampleBuffer, codec: Codec, data: &mut Vec<u8>) {
    let Some(format) = (unsafe { sample.format_description() }) else { return };
    let get = |index: usize, set: *mut *const u8, size: *mut usize, count: *mut usize| unsafe {
        match codec {
            Codec::H264 => CMVideoFormatDescriptionGetH264ParameterSetAtIndex(&format, index, set, size, count, std::ptr::null_mut()),
            Codec::H265 => CMVideoFormatDescriptionGetHEVCParameterSetAtIndex(&format, index, set, size, count, std::ptr::null_mut()),
        }
    };
    let mut count = 0usize;
    let _ = get(0, std::ptr::null_mut(), std::ptr::null_mut(), &mut count);
    for i in 0..count {
        let (mut set, mut size) = (std::ptr::null::<u8>(), 0usize);
        if get(i, &mut set, &mut size, std::ptr::null_mut()) == 0 && !set.is_null() {
            annexb::push_parameter_set(codec, unsafe { std::slice::from_raw_parts(set, size) }, data);
        }
    }
}

fn set(session: &VTCompressionSession, key: &CFString, value: &CFType) { unsafe { VTSessionSetProperty(session, key, Some(value)) }; }

/// The size of the video for a display of `width` × `height`: as it is when it fits `MAX_SIDE`, else scaled down; even.
fn fitted(width: u32, height: u32) -> (u32, u32) {
    let scale = (MAX_SIDE as f64 / width as f64).min(MAX_SIDE as f64 / height as f64).min(1.0);
    (((width as f64 * scale) as u32) & !1, ((height as f64 * scale) as u32) & !1)
}

/// The average bitrate, and the limit of what the encoder may give in a second: a key frame does not burst, the connection sees no jitter.
fn rate(session: &VTCompressionSession, bitrate: u32) {
    set(session, unsafe { kVTCompressionPropertyKey_AverageBitRate }, &CFNumber::new_i32(bitrate.min(i32::MAX as u32) as i32));
    // bytes, then seconds: one and a half times the average in any second
    let limits = CFArray::<CFNumber>::from_retained_objects(&[CFNumber::new_i64(bitrate as i64 / 8 * 3 / 2), CFNumber::new_i32(1)]);
    set(session, unsafe { kVTCompressionPropertyKey_DataRateLimits }, &limits);
}

/// A session of the encoder of `codec`; the status of VideoToolbox when there is none. `low` asks for its low-latency rate control, `hardware`
/// for the hardware encoder only ( else it is the one preferred ). `callback` is called with `refcon` for every access unit.
unsafe fn open(codec: Codec, width: u32, height: u32, low: bool, hardware: bool, callback: VTCompressionOutputCallback, refcon: *mut c_void) -> Result<Session, i32> {
    let yes: &CFType = CFBoolean::new(true).as_ref();
    let (mut keys, mut values): (Vec<&CFString>, Vec<&CFType>) = (vec![unsafe { kVTVideoEncoderSpecification_EnableHardwareAcceleratedVideoEncoder }], vec![yes]);
    if hardware {
        keys.push(unsafe { kVTVideoEncoderSpecification_RequireHardwareAcceleratedVideoEncoder });
        values.push(yes);
    }
    if low {
        keys.push(unsafe { kVTVideoEncoderSpecification_EnableLowLatencyRateControl });
        values.push(yes);
    }
    let spec = CFDictionary::<CFString, CFType>::from_slices(&keys, &values);
    let mut raw: *mut VTCompressionSession = std::ptr::null_mut();
    let kind = if codec == Codec::H265 { H265 } else { H264 };
    let status = unsafe { VTCompressionSession::create(None, width as i32, height as i32, kind, Some(spec.as_opaque()), None, None, callback, refcon, NonNull::from(&mut raw)) };
    match NonNull::new(raw).filter(|_| status == 0) {
        Some(raw) => Ok(Session(unsafe { CFRetained::from_raw(raw) })),
        None => Err(status),
    }
}

/// Whether the Mac has a hardware encoder of H.265: a session of it is made once, and let go.
fn hevc_hardware() -> bool {
    match unsafe { open(Codec::H265, 1280, 720, false, true, None, std::ptr::null_mut()) } {
        Ok(session) => {
            unsafe { session.0.invalidate() };
            true
        }
        Err(_) => false,
    }
}

/// The codecs this machine's encoder makes, best first: H.265 where the hardware has it - the same picture in fewer bits.
pub fn codecs() -> &'static [Codec] {
    static LIST: OnceLock<&'static [Codec]> = OnceLock::new();
    LIST.get_or_init(|| {
        let list: &'static [Codec] = if hevc_hardware() { &[Codec::H265, Codec::H264] } else { &[Codec::H264] };
        list
    })
}

/// The encoder: frames in as pixel buffers, access units in Annex B out, into the `Shared` it is given. It knows nothing of the screen.
struct Encoder {
    session: Session,
    shared:  Arc<Shared>,
    /// The `Shared` the callback of the encoder is given: a reference of its own, let go after the session.
    refcon:  *const Shared,
    fps:     u32,
    /// The number of the next frame.
    frame:   u64,
    key:     bool,
    /// The numbers of the lost frames already made up for.
    handled: Vec<u64>,
    /// The encoder runs its low-latency rate control.
    low:     bool,
}

impl Drop for Encoder {
    fn drop(&mut self) {
        unsafe {
            self.flush();
            self.session.0.invalidate();
            drop(Arc::from_raw(self.refcon));
        }
    }
}

impl Encoder {
    /// An encoder of `codec` for frames of `width` × `height`; the access units go to `shared`.
    fn new(codec: Codec, width: u32, height: u32, fps: u32, bitrate: u32, shared: Arc<Shared>) -> Result<Self, Error> {
        let name = if codec == Codec::H265 { "H.265" } else { "H.264" };
        shared.hevc.store(codec == Codec::H265, Ordering::Relaxed);
        let refcon = Arc::into_raw(shared.clone());
        unsafe {
            // H.265 only from the hardware; the low-latency rate control where the Mac has it
            let hardware = codec == Codec::H265;
            let opened = match open(codec, width, height, true, hardware, Some(encoded), refcon as *mut c_void) {
                Ok(session) => Ok((session, true)),
                Err(_) => open(codec, width, height, false, hardware, Some(encoded), refcon as *mut c_void).map(|session| (session, false)),
            };
            let (session, low) = match opened {
                Ok(opened) => opened,
                Err(status) => {
                    drop(Arc::from_raw(refcon));
                    return Err(format!("VideoToolbox makes no {name} encoder ( {status} )").into());
                }
            };
            let s = &*session.0;
            set(s, kVTCompressionPropertyKey_RealTime, CFBoolean::new(true));
            // the low-latency encoder takes the High profile only, and no frame reordering is the same for all
            let profile: &CFString = match (codec, low) {
                (Codec::H265, _) => kVTProfileLevel_HEVC_Main_AutoLevel,
                (Codec::H264, true) => kVTProfileLevel_H264_High_AutoLevel,
                (Codec::H264, false) => kVTProfileLevel_H264_Baseline_AutoLevel,
            };
            set(s, kVTCompressionPropertyKey_ProfileLevel, profile);
            set(s, kVTCompressionPropertyKey_AllowFrameReordering, CFBoolean::new(false));
            // a frame is given before the next one is taken: no more than one is held
            set(s, kVTCompressionPropertyKey_MaxFrameDelayCount, &CFNumber::new_i32(1));
            set(s, kVTCompressionPropertyKey_MaxKeyFrameInterval, &CFNumber::new_i32((fps * 10) as i32));
            set(s, kVTCompressionPropertyKey_ExpectedFrameRate, &CFNumber::new_i32(fps as i32));
            rate(s, bitrate);
            let _ = s.prepare_to_encode_frames();
            Ok(Self { session, shared, refcon, fps, frame: 0, key: true, handled: Vec::new(), low })
        }
    }

    /// The next frame is a key frame.
    fn key_frame(&mut self) { self.key = true; }

    fn set_bitrate(&mut self, bitrate: u32) { rate(&self.session.0, bitrate); }

    /// `image` goes to the encoder; its access unit comes to `shared` later.
    fn encode(&mut self, image: &CVImageBuffer) -> Result<(), Error> {
        let time = unsafe { CMTime::new(self.frame as i64, self.fps as i32) };
        // the number goes with the frame, to come back with the frame if it is lost; 0 is not used
        let number = self.frame + 1;
        self.frame += 1;
        let force = std::mem::take(&mut self.key).then(|| {
            let key: &CFString = unsafe { kVTEncodeFrameOptionKey_ForceKeyFrame };
            CFDictionary::<CFString, CFType>::from_slices(&[key], &[CFBoolean::new(true).as_ref()])
        });
        let mut flags = VTEncodeInfoFlags::empty();
        let status = unsafe { self.session.0.encode_frame(image, time, kCMTimeInvalid, force.as_deref().map(|d| d.as_opaque()), number as usize as *mut c_void, &mut flags) };
        if status != 0 {
            return Err(format!("VideoToolbox did not take the frame ( {status} )").into());
        }
        if flags.contains(VTEncodeInfoFlags::FrameDropped) {
            // dropped on the spot: the callback may not be called for it, and if it is, `lost` takes the number once
            self.shared.latest.lock().unwrap().lost.push(number);
        }
        Ok(())
    }

    /// How many frames came out with no access unit since the last call, and are not made up for.
    fn lost(&mut self) -> usize {
        let mut latest = self.shared.latest.lock().unwrap();
        if latest.lost.is_empty() {
            return 0;
        }
        let mut count = 0;
        for number in latest.lost.drain(..) {
            if !self.handled.contains(&number) {
                self.handled.push(number);
                count += 1;
            }
        }
        // the numbers grow: the oldest of them are not met again
        if self.handled.len() > 32 {
            self.handled.drain(..16);
        }
        count
    }

    /// Every frame is to give one access unit, the caller counts on it: a frame that was lost is encoded again from `image`, the
    /// first of them as a key frame - it may have been the one that was.
    fn make_up(&mut self, image: &CVImageBuffer, lost: usize) -> Result<(), Error> {
        self.key = true;
        for _ in 0..lost {
            self.encode(image)?;
        }
        Ok(())
    }

    /// Waits for the frames in the encoder to come out.
    fn flush(&self) { let _ = unsafe { self.session.0.complete_frames(kCMTimeInvalid) }; }

    /// What the encoder has given since: the access units, in the order of the frames.
    fn take(&self, out: &mut Vec<Unit>) { out.append(&mut self.shared.latest.lock().unwrap().units); }
}

/// The frames of one display, encoded.
pub struct Source {
    display:  Display,
    shared:   Arc<Shared>,
    /// Before the capture: it is let go first, as the session was.
    encoder:  Encoder,
    _capture: Capture,
    seen:     u64,
    width:    u32,
    height:   u32,
    pointer:  Pointer,
    announce: Option<String>,
}

// SAFETY: the source is used by the thread of the video only; the encoder is safe to call from any thread
unsafe impl Send for Source {}

impl Source {
    pub fn new(display: &Display, fps: u32, bitrate: u32, codec: Codec) -> Result<Self, Error> {
        let name = if codec == Codec::H265 { "H.265" } else { "H.264" };
        if !codecs().contains(&codec) {
            return Err(format!("this Mac makes no {name}").into());
        }
        let fps = fps.clamp(1, MAX_FPS);
        let (width, height) = fitted(display.width, display.height);
        let shared = Arc::new(Shared::default());
        let capture = Capture::start(display.id, width, height, fps, shared.clone(), false)?;
        let encoder = Encoder::new(codec, width, height, fps, bitrate, shared.clone())?;
        let low = encoder.low;
        Ok(Self {
            display: display.clone(),
            shared,
            encoder,
            _capture: capture,
            seen: 0,
            width,
            height,
            pointer: Pointer::default(),
            announce: Some(format!("{}×{} → {width}×{height}, VideoToolbox {name}{}", display.width, display.height, if low { ", low latency" } else { "" })),
        })
    }

    /// The size of the display in pixels.
    pub fn width(&self) -> u32 { self.display.width }
    pub fn height(&self) -> u32 { self.display.height }

    /// The pointer is in the frames: none beside them.
    pub fn pointer(&mut self) -> &mut Pointer { &mut self.pointer }

    /// Waits for the next frame, `wait` at most; an access unit encoded ends the wait too, for `poll` to take it.
    pub fn next(&mut self, wait: Duration) -> Result<Next, Error> {
        let latest = self.shared.latest.lock().unwrap();
        let seen = self.seen;
        let (latest, _) = self.shared.wake.wait_timeout_while(latest, wait, |l| l.seq == seen && l.units.is_empty()).unwrap();
        if latest.seq == self.seen {
            return Ok(Next::Nothing);
        }
        self.seen = latest.seq;
        Ok(Next::Frame)
    }

    pub fn size(&self) -> (u32, u32) { (self.width, self.height) }

    /// Frames the encoder may hold at once.
    pub fn ahead(&self) -> usize { 2 }

    pub fn announce(&mut self) -> Option<String> { self.announce.take() }

    pub fn key_frame(&mut self) { self.encoder.key_frame(); }

    pub fn set_bitrate(&mut self, bitrate: u32) { self.encoder.set_bitrate(bitrate); }

    /// The frame captured last goes to the encoder.
    pub fn submit(&mut self) -> Result<bool, Error> {
        let image = {
            let latest = self.shared.latest.lock().unwrap();
            let Some(image) = &latest.image else { return Ok(false) };
            image.0.clone()
        };
        self.encoder.encode(&image)?;
        Ok(true)
    }

    /// What the encoder has given since: the access units, in the order of the frames. One access unit for every frame given: the
    /// video counts the frames in the encoder by them, so a frame the encoder dropped is encoded again from the newest picture.
    pub fn poll(&mut self, out: &mut Vec<Unit>) -> Result<(), Error> {
        let lost = self.encoder.lost();
        if lost > 0 {
            let image = self.shared.latest.lock().unwrap().image.as_ref().map(|i| i.0.clone());
            if let Some(image) = image {
                self.encoder.make_up(&image, lost)?;
            }
        }
        self.encoder.take(out);
        Ok(())
    }
}

// The encoder with synthetic frames: no screen, no permission - what a runner without a display can run.
#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use objc2_core_video::{
        kCVReturnSuccess, CVPixelBufferCreate, CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeightOfPlane,
        CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
    };

    const WIDTH: usize = 640;
    const HEIGHT: usize = 360;
    const FRAMES: usize = 60;

    /// An NV12 picture: a gradient that moves with `t`, and some noise on it.
    fn picture(t: usize) -> CFRetained<CVImageBuffer> {
        let mut raw: *mut CVImageBuffer = std::ptr::null_mut();
        let status = unsafe { CVPixelBufferCreate(None, WIDTH, HEIGHT, NV12, None, NonNull::from(&mut raw)) };
        assert_eq!(status, kCVReturnSuccess, "CVPixelBufferCreate");
        let image = unsafe { CFRetained::from_raw(NonNull::new(raw).expect("a pixel buffer")) };
        let mut noise = 0x2545_f491u32.wrapping_add(t as u32 * 7919);
        unsafe {
            assert_eq!(CVPixelBufferLockBaseAddress(&image, CVPixelBufferLockFlags::empty()), kCVReturnSuccess, "lock");
            for plane in 0..2 {
                let base = CVPixelBufferGetBaseAddressOfPlane(&image, plane) as *mut u8;
                assert!(!base.is_null(), "plane {plane}");
                let stride = CVPixelBufferGetBytesPerRowOfPlane(&image, plane);
                let rows = CVPixelBufferGetHeightOfPlane(&image, plane);
                let bytes = std::slice::from_raw_parts_mut(base, stride * rows);
                for (y, row) in bytes.chunks_exact_mut(stride).enumerate() {
                    for (x, b) in row.iter_mut().enumerate() {
                        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        *b = (x * 255 / WIDTH + y / 3 + t * 5).wrapping_add((noise >> 29) as usize) as u8;
                    }
                }
            }
            assert_eq!(CVPixelBufferUnlockBaseAddress(&image, CVPixelBufferLockFlags::empty()), kCVReturnSuccess, "unlock");
        }
        image
    }

    /// The NAL units of Annex B bytes - each after a 4-byte start code, and nothing else - with the header of each checked.
    /// Their types, in order.
    fn nal_types(codec: Codec, data: &[u8]) -> Vec<u8> {
        assert!(data.starts_with(&[0, 0, 0, 1]), "no start code at the front: {:02x?}", &data[..data.len().min(16)]);
        let mut types = Vec::new();
        for nal in split_at_start_codes(&data[4..]) {
            assert!(nal.len() >= 2, "a NAL unit of {} bytes", nal.len());
            // a start code or a zero run inside would be a length prefix, or a cut
            assert!(!nal.windows(3).any(|w| w == [0, 0, 1] || w == [0, 0, 0]), "a start code or zeros inside a NAL unit");
            assert_eq!(nal[0] & 0x80, 0, "forbidden_zero_bit");
            match codec {
                Codec::H264 => {
                    assert_ne!(nal[0] & 0x1f, 0, "H.264 NAL unit type 0");
                    types.push(nal[0] & 0x1f);
                }
                Codec::H265 => {
                    assert_ne!(nal[1] & 7, 0, "H.265 temporal id");
                    types.push((nal[0] >> 1) & 0x3f);
                }
            }
        }
        types
    }

    /// The pieces between the 4-byte start codes of `data`, which does not begin with one.
    fn split_at_start_codes(data: &[u8]) -> Vec<&[u8]> {
        let mut pieces = Vec::new();
        let mut from = 0;
        let mut i = 0;
        while i + 4 <= data.len() {
            if data[i..i + 4] == [0, 0, 0, 1] {
                pieces.push(&data[from..i]);
                from = i + 4;
                i += 4;
            } else {
                i += 1;
            }
        }
        pieces.push(&data[from..]);
        pieces
    }

    /// A key frame: the parameter sets of the codec in front, then the picture of a key frame. Any other: no parameter sets.
    fn check(codec: Codec, index: usize, unit: &Unit) {
        let types = nal_types(codec, &unit.data);
        let (sets, key): (&[u8], std::ops::RangeInclusive<u8>) = match codec {
            Codec::H264 => (&[7, 8], 5..=5),
            Codec::H265 => (&[32, 33, 34], 16..=21),
        };
        if unit.keyframe {
            assert!(types.starts_with(sets), "unit {index}: the parameter sets are not in front: {types:?}");
            assert!(types[sets.len()..].iter().any(|t| key.contains(t)), "unit {index}: a key frame without the picture of one: {types:?}");
        } else {
            assert!(types.iter().all(|t| !sets.contains(t)), "unit {index}: parameter sets in a delta frame: {types:?}");
            assert!(!types.iter().any(|t| key.contains(t)), "unit {index}: a key picture in a frame that is no key frame: {types:?}");
        }
    }

    /// The times a frame that came out with no access unit is made up for before the test says the encoder does not give one. An encoder
    /// with a rate limit drops frames of noise - that is what it is for -, and the made-up frame, a key frame, may be dropped too: the
    /// video asks again at its next poll, and so does the test.
    const MAKE_UP_TIMES: usize = 8;

    /// Encodes `FRAMES` pictures: a key frame asked for at 30, the bitrate lowered at 40. Every frame is waited for, so what
    /// the encoder gives is in the order of the frames; after each one the test does what `Source::poll` does until the frame has its
    /// access unit - a frame the encoder dropped is made up for, again if that one is dropped too. `None` - no encoder session could be
    /// made on this machine ( a virtual machine of a runner may have none ): nothing to test.
    fn run(codec: Codec) -> Option<Vec<Unit>> {
        let shared = Arc::new(Shared::default());
        let mut encoder = match Encoder::new(codec, WIDTH as u32, HEIGHT as u32, 30, 2_000_000, shared) {
            Ok(encoder) => encoder,
            Err(e) => {
                println!("skipped: no {codec:?} encoder session can be made here ( {e} )");
                return None;
            }
        };
        println!("{codec:?}: low latency rate control {}", encoder.low);
        let mut units = Vec::new();
        for i in 0..FRAMES {
            if i == 30 {
                encoder.key_frame();
            }
            if i == 40 {
                encoder.set_bitrate(500_000);
            }
            let image = picture(i);
            encoder.encode(&image).unwrap_or_else(|e| panic!("frame {i}: {e}"));
            let mut made_up = 0;
            loop {
                encoder.flush();
                encoder.take(&mut units);
                let lost = encoder.lost();
                // the frame has its unit ( one too many shows in the count at the end )
                if units.len() > i {
                    break;
                }
                assert!(made_up < MAKE_UP_TIMES, "frame {i}: no access unit after it was made up for {made_up} times ( {} units of {} wanted, {lost} lost )", units.len(), i + 1);
                made_up += 1;
                println!("{codec:?}: frame {i} was lost, encoded again ( {made_up} )");
                if lost > 0 {
                    encoder.make_up(&image, lost).unwrap();
                } else {
                    // nothing is told lost and the unit is not there: it may be on its way
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
        Some(units)
    }

    fn drive(codec: Codec) {
        let Some(units) = run(codec) else { return };
        assert_eq!(units.len(), FRAMES, "an access unit for every frame");
        assert!(units[0].keyframe, "the first unit is a key frame");
        assert!(units[30].keyframe, "the key frame asked for at 30 came out");
        for (i, unit) in units.iter().enumerate() {
            assert!(!unit.data.is_empty(), "unit {i} is empty");
            check(codec, i, unit);
        }
        // the stream goes on after the bitrate changed: every unit from there on is a whole one, and the pictures are not empty
        assert!(units[41..].iter().all(|u| u.data.len() > 8), "units after the bitrate change are too small");
        let bytes: usize = units.iter().map(|u| u.data.len()).sum();
        println!("{codec:?}: {} units, {bytes} bytes, {} key frames", units.len(), units.iter().filter(|u| u.keyframe).count());
    }

    #[test]
    fn h264_encodes_synthetic_frames() { drive(Codec::H264); }

    #[test]
    fn h265_encodes_synthetic_frames() {
        if !codecs().contains(&Codec::H265) {
            println!("skipped: this Mac has no hardware H.265 encoder ( a virtual machine may not )");
            return;
        }
        drive(Codec::H265);
    }

    #[test]
    fn codecs_list_is_best_first() {
        let list = codecs();
        println!("codecs: {list:?}");
        assert!(list.contains(&Codec::H264));
        assert_eq!(list.last(), Some(&Codec::H264));
        assert!(list.len() == 1 || list[0] == Codec::H265);
    }

    #[test]
    fn h265_not_made_is_an_error_not_a_panic() {
        if codecs().contains(&Codec::H265) {
            return;
        }
        let shared = Arc::new(Shared::default());
        assert!(Encoder::new(Codec::H265, WIDTH as u32, HEIGHT as u32, 30, 2_000_000, shared).is_err());
    }

    #[test]
    fn a_lost_frame_is_counted_once() {
        let shared = Arc::new(Shared::default());
        let mut encoder = Encoder::new(Codec::H264, WIDTH as u32, HEIGHT as u32, 30, 2_000_000, shared.clone()).unwrap();
        // the same frame told by the call and by the callback, and another
        shared.latest.lock().unwrap().lost.extend([5, 5, 9]);
        assert_eq!(encoder.lost(), 2);
        shared.latest.lock().unwrap().lost.push(9);
        assert_eq!(encoder.lost(), 0);
        assert_eq!(encoder.lost(), 0);
    }

    #[test]
    fn the_video_fits_the_largest_side() {
        assert_eq!(fitted(1920, 1080), (1920, 1080));
        assert_eq!(fitted(5120, 2880), (4096, 2304));
        assert_eq!(fitted(1921, 1081), (1920, 1080));
    }
}
