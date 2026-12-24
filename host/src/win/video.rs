// The video on Windows: Windows Graphics Capture - DXGI Desktop Duplication where that cannot be used: the worker of the service, the login
// screen, an old system - H.264 or H.265 by the encoder of the graphics card ( the frame stays on it ) or, when there is none, H.264 by
// the software encoder of Media Foundation.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

pub use super::capture::{displays, Display};
use super::capture::Duplicator;
use super::encode::{self, Encoder};
use super::gdi::{self, Gdi};
use super::gpu::GpuEncoder;
use super::wgc::Wgc;
use crate::video::{Codec, Error, Next, Pointer, Restart, Unit};

/// The hardware encoder failed once, or is not wanted: the software one from then on.
static NO_GPU: AtomicBool = AtomicBool::new(false);

/// The software encoder only.
pub fn software_only() { NO_GPU.store(true, Ordering::Relaxed); }

/// GDI captures every display ( `--gdi` ): the frames go to the software encoder.
pub fn gdi_only() { gdi::force(); }

/// `gdi_only` was asked, by the option or by the variable `RDP_GDI`.
pub fn gdi_forced() -> bool { gdi::forced() }

/// COM and Media Foundation for the thread of the video.
pub fn startup() -> Result<(), Error> { Ok(encode::startup()?) }

/// The desktop switched or the mode changed: the duplication is to be made again.
pub fn lost(e: &Error) -> bool { e.downcast_ref::<windows::core::Error>().is_some_and(super::capture::lost) }

/// The display of the window in front.
pub fn active(displays: &[Display]) -> Option<u8> {
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    unsafe {
        let monitor = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        displays.iter().find(|d| d.x == info.rcMonitor.left && d.y == info.rcMonitor.top).map(|d| d.screen)
    }
}

/// The software encoder for a desktop of `dw` × `dh`, and the sizes as they are told: larger than H.264 takes - a page decodes none
/// of it - it is halved as it is converted, as the GPU scales it.
fn cpu_coder(dw: u32, dh: u32, fps: u32, bitrate: u32) -> Result<(Coder, String), Error> {
    let half = dw > super::gpu::MAX_SIDE || dh > super::gpu::MAX_SIDE;
    let (width, height) = if half { ((dw / 2) & !1, (dh / 2) & !1) } else { (dw & !1, dh & !1) };
    let coder = Coder::Cpu { encoder: Encoder::new(width, height, half, fps, bitrate)?, ready: Vec::new() };
    Ok((coder, if half { format!("{dw}×{dh} → {width}×{height}") } else { format!("{width}×{height}") }))
}

enum Coder {
    Gpu(GpuEncoder),
    Cpu { encoder: Encoder, ready: Vec<Unit> },
}

/// The codecs this machine's encoder makes, best first: H.265 when the graphics card of the main display has a hardware encoder of
/// it - found once, the first time it is asked.
pub fn codecs() -> &'static [Codec] {
    static HEVC: OnceLock<bool> = OnceLock::new();
    let hevc = !NO_GPU.load(Ordering::Relaxed)
        && !gdi::forced()
        && *HEVC.get_or_init(|| {
            let all = displays();
            // a display GDI captures ( no output of DXGI ) has no encoder of the graphics card to give
            all.iter().find(|d| d.primary).or(all.first()).is_some_and(|d| d.output.is_some() && super::gpu::probe(&d.adapter, Codec::H265))
        });
    if hevc { &[Codec::H265, Codec::H264] } else { &[Codec::H264] }
}

/// The frames of one display, encoded.
pub struct Source {
    /// The duplication of the display; none when GDI captures it.
    dup:      Option<Duplicator>,
    /// GDI gives the frames - and the pointer - when it is here: the capture of last resort, for the software encoder.
    gdi:      Option<Gdi>,
    /// Graphics Capture gives the frames when it is here; `dup` tells the pointer then, and gives the frames when it is not.
    wgc:      Option<Wgc>,
    codec:    Codec,
    coder:    Option<Coder>,
    fps:      u32,
    bitrate:  u32,
    announce: Option<String>,
    /// A frame captured and not given to the encoder yet.
    unsent:   bool,
    /// The size of the first frame is the one the hardware encoder was made for.
    checked:  bool,
    _timer:   Timer,
}

/// While a display is captured, waits of a millisecond last a millisecond: the timeout of `AcquireNextFrame` - DXGI gives no handle
/// to wait on - sets when a frame held back for its interval goes, and how soon the encoder is looked at again. The system may stretch
/// the timers of a program it takes for one in the background: this one asks to be left as it is.
struct Timer {
    /// The priority of the thread before: the video thread runs above normal while a display is captured - a busy machine, a game or a
    /// build, would starve the capture and the encoder and make the frame times jitter.
    priority: i32,
}

impl Timer {
    fn new() -> Self {
        use windows::Win32::System::Threading::{
            GetCurrentProcess, GetCurrentThread, GetThreadPriority, ProcessPowerThrottling, SetProcessInformation, SetThreadPriority,
            PROCESS_POWER_THROTTLING_CURRENT_VERSION, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION, PROCESS_POWER_THROTTLING_STATE,
            THREAD_PRIORITY_ABOVE_NORMAL,
        };
        let priority;
        unsafe {
            windows::Win32::Media::timeBeginPeriod(1);
            let state = PROCESS_POWER_THROTTLING_STATE {
                Version:     PROCESS_POWER_THROTTLING_CURRENT_VERSION,
                ControlMask: PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
                StateMask:   0,
            };
            let _ = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &state as *const _ as _, std::mem::size_of_val(&state) as u32);
            priority = GetThreadPriority(GetCurrentThread());
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
        Timer { priority }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY};
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY(self.priority));
            windows::Win32::Media::timeEndPeriod(1);
        }
    }
}

impl Source {
    /// `codec`: what the video is compressed with, one of `codecs()`. H.265 comes from the hardware encoder only: an `Err` when it cannot
    /// start - the caller makes the source again with H.264.
    pub fn new(display: &Display, fps: u32, bitrate: u32, codec: Codec) -> Result<Self, Error> {
        let gpu = !NO_GPU.load(Ordering::Relaxed);
        if gdi::wanted(display) {
            return Self::gdi(display, fps, bitrate, codec, None);
        }
        if !gpu && codec == Codec::H265 {
            return Err("H.265 needs the encoder of the graphics card".into());
        }
        let mut dup = match Duplicator::new(display, gpu) {
            Ok(dup) => dup,
            // the machine cannot duplicate this display ( no graphics card, a remote session, a driver without it ): GDI from now on
            Err(e) if gdi::fallback(&e) => {
                gdi::remember(display);
                return Self::gdi(display, fps, bitrate, codec, Some(e));
            }
            Err(e) => return Err(e.into()),
        };
        let mut wgc = None;
        let mut announce = None;
        if gpu {
            match Wgc::new(&mut dup, fps) {
                Ok(w) => {
                    dup.pointer_only = true;
                    wgc = Some(w);
                }
                Err(e) if super::wgc::allowed() => announce = Some(format!("Graphics Capture does not start ( {e} ): DXGI")),
                Err(_) => {}
            }
        }
        let mut source = Self { dup: Some(dup), gdi: None, wgc, codec, coder: None, fps, bitrate, announce, unsent: false, checked: false, _timer: Timer::new() };
        if gpu {
            // for the size the first frame is expected to have: made again if it is another
            let size = source.panel();
            if let Err(e) = source.gpu_encoder(size) {
                if codec == Codec::H265 {
                    return Err(format!("no hardware H.265 encoder ( {e} )").into());
                }
                NO_GPU.store(true, Ordering::Relaxed);
                drop(source);
                return Self::new(display, fps, bitrate, codec);
            }
        } else {
            // larger than H.264 takes - a page decodes none of it: halved as it is converted, as the GPU scales it
            let (dw, dh) = (source.dup().width, source.dup().height);
            let (coder, sizes) = cpu_coder(dw, dh, fps, bitrate)?;
            source.coder = Some(coder);
            source.announce = Some(format!("{sizes}, the software encoder"));
        }
        Ok(source)
    }

    /// The display captured by GDI, the frames to the software encoder; `why` - the error that the duplication gave.
    fn gdi(display: &Display, fps: u32, bitrate: u32, codec: Codec, why: Option<windows::core::Error>) -> Result<Self, Error> {
        if codec == Codec::H265 {
            return Err("H.265 needs the encoder of the graphics card".into());
        }
        let gdi = Gdi::new(display, fps)?;
        let (coder, sizes) = cpu_coder(gdi.width, gdi.height, fps, bitrate)?;
        let note = match why {
            Some(e) => format!(" ( the duplication does not start: {e} )"),
            None if gdi::forced() => " ( asked )".to_string(),
            None => " ( no output of DXGI )".to_string(),
        };
        Ok(Self {
            dup: None,
            gdi: Some(gdi),
            wgc: None,
            codec,
            coder: Some(coder),
            fps,
            bitrate,
            announce: Some(format!("{sizes}, GDI capture, the software encoder{note}")),
            unsent: false,
            checked: true,
            _timer: Timer::new(),
        })
    }

    /// The duplication: where GDI does not capture.
    fn dup(&self) -> &Duplicator { self.dup.as_ref().expect("the duplication of the display") }

    /// The size of the textures of the frames, as the monitor shows them - and the panel: a panel turned by 90 or 270 is the desktop on its side.
    fn panel(&self) -> (u32, u32) {
        let dup = self.dup();
        if self.wgc.is_some() {
            return (dup.width, dup.height);
        }
        use windows::Win32::Graphics::Dxgi::Common::{DXGI_MODE_ROTATION_ROTATE270, DXGI_MODE_ROTATION_ROTATE90};
        if dup.rotation == DXGI_MODE_ROTATION_ROTATE90 || dup.rotation == DXGI_MODE_ROTATION_ROTATE270 {
            (dup.height, dup.width)
        } else {
            (dup.width, dup.height)
        }
    }

    /// The texture of the frame held.
    fn texture(&self) -> Option<&windows::Win32::Graphics::Direct3D11::ID3D11Texture2D> {
        match &self.wgc {
            Some(w) => w.frame(),
            None => self.dup.as_ref()?.frame(),
        }
    }

    /// When the frame captured last was presented: QPC.
    fn time(&self) -> i64 {
        match (&self.wgc, &self.gdi, &self.dup) {
            (Some(w), ..) => w.time,
            (None, Some(g), _) => g.time,
            (None, None, Some(d)) => d.time,
            _ => 0,
        }
    }

    /// The next change of the display, `ms` at most. Graphics Capture that gives no frame hands the capture to DXGI.
    fn grab(&mut self, ms: u32) -> Result<Next, Error> {
        let Some(dup) = &mut self.dup else { return Err("no duplication of the display".into()) };
        if let Some(w) = &mut self.wgc {
            match w.next(dup, ms) {
                Ok(next) => return Ok(next),
                Err(e) if super::capture::lost(&e) => return Err(Box::new(e)),
                Err(e) => {
                    super::wgc::disable();
                    self.wgc = None;
                    dup.pointer_only = false;
                    let rotation = dup.rotation;
                    if let Some(Coder::Gpu(g)) = &mut self.coder {
                        g.rotate(rotation);
                    }
                    self.announce = Some(format!("Graphics Capture stopped ( {e} ): DXGI"));
                }
            }
        }
        Ok(dup.next(ms)?)
    }

    /// The size of the video's source in pixels: where the pointer is told in.
    pub fn width(&self) -> u32 { self.gdi.as_ref().map_or_else(|| self.dup().width, |g| g.width) }
    pub fn height(&self) -> u32 { self.gdi.as_ref().map_or_else(|| self.dup().height, |g| g.height) }

    pub fn pointer(&mut self) -> &mut Pointer {
        match (&mut self.gdi, &mut self.dup) {
            (Some(g), _) => &mut g.pointer,
            (None, Some(d)) => &mut d.pointer,
            (None, None) => unreachable!("a capture of the display"),
        }
    }

    /// Waits for the next change of the display, `wait` at most. While the hardware encoder works, what it tells wakes the thread
    /// instead: a change of the desktop is looked for without waiting, and a frame not given yet waits for it where it is held.
    pub fn next(&mut self, wait: Duration) -> Result<Next, Error> {
        if let Some(g) = &mut self.gdi {
            return g.next(wait);
        }
        let ms = wait.as_millis().max(1) as u32;
        let busy = match &self.coder {
            Some(Coder::Gpu(g)) if g.waits() => Some(g),
            _ => None,
        };
        if let Some(g) = busy {
            if self.unsent && self.texture().is_some() {
                g.wait(ms);
                return Ok(Next::Nothing);
            }
        }
        let busy = busy.is_some();
        // the frame held is let go: one not given yet is converted for the encoder first
        if self.unsent {
            if let (Some(Coder::Gpu(g)), Some(texture)) = (&mut self.coder, match &self.wgc {
                Some(w) => w.frame(),
                None => self.dup.as_ref().and_then(|d| d.frame()),
            }) {
                g.convert(texture)?;
            }
        }
        let next = self.grab(if busy { 0 } else { ms })?;
        match next {
            Next::Frame => {
                self.unsent = true;
                if !self.checked {
                    self.checked = true;
                    self.verify()?;
                }
            }
            Next::Nothing if busy => {
                if let Some(Coder::Gpu(g)) = &self.coder {
                    g.wait(ms);
                }
            }
            _ => {}
        }
        Ok(next)
    }

    /// The hardware encoder was made for the size the first frame was expected to have: made again for the one it has.
    fn verify(&mut self) -> Result<(), Error> {
        let Some(texture) = self.texture() else { return Ok(()) };
        let mut desc = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut desc) };
        let size = (desc.Width, desc.Height);
        if matches!(&self.coder, Some(Coder::Gpu(g)) if g.source != size) {
            self.coder = None;
            if let Err(e) = self.gpu_encoder(size) {
                if self.codec == Codec::H265 {
                    return Err(format!("no hardware H.265 encoder ( {e} )").into());
                }
                NO_GPU.store(true, Ordering::Relaxed);
                return Err(Box::new(Restart(crate::tr!(NoGpuEncoder, e))));
            }
        }
        Ok(())
    }

    /// The hardware encoder, for frames of `size`.
    fn gpu_encoder(&mut self, size: (u32, u32)) -> windows::core::Result<()> {
        let dup = self.dup.as_ref().expect("the duplication of the display");
        let rotation = if self.wgc.is_some() { windows::Win32::Graphics::Dxgi::Common::DXGI_MODE_ROTATION_IDENTITY } else { dup.rotation };
        let g = GpuEncoder::new(dup, rotation, size, self.fps, self.bitrate, self.codec)?;
        let how = if self.wgc.is_some() { ", Graphics Capture" } else { "" };
        let note = self.announce.take().map(|n| format!(" ( {n} )")).unwrap_or_default();
        self.announce = Some(format!("{}×{} → {}×{}, {} {}{how}{note}", dup.width, dup.height, g.width, g.height, g.name, if self.codec == Codec::H265 { "H.265" } else { "H.264" }));
        self.coder = Some(Coder::Gpu(g));
        Ok(())
    }

    /// The size of the video.
    pub fn size(&self) -> (u32, u32) {
        match &self.coder {
            Some(Coder::Gpu(g)) => (g.width, g.height),
            Some(Coder::Cpu { encoder, .. }) => (encoder.width, encoder.height),
            None => (self.width() & !1, self.height() & !1),
        }
    }

    /// Frames the encoder may hold at once.
    pub fn ahead(&self) -> usize { 1 }

    /// What encodes, once, when it is made.
    pub fn announce(&mut self) -> Option<String> { self.announce.take() }

    pub fn key_frame(&mut self) {
        match &self.coder {
            Some(Coder::Gpu(g)) => g.key_frame(),
            Some(Coder::Cpu { encoder, .. }) => encoder.key_frame(),
            None => {} // the first frame of an encoder decodes alone
        }
    }

    pub fn set_bitrate(&mut self, bitrate: u32) {
        self.bitrate = bitrate;
        match &mut self.coder {
            Some(Coder::Gpu(g)) => g.set_bitrate(bitrate),
            Some(Coder::Cpu { encoder, .. }) => encoder.set_bitrate(bitrate),
            None => {}
        }
    }

    /// The frame captured last goes to the encoder: `false` - it is busy, the frame waits.
    pub fn submit(&mut self) -> Result<bool, Error> {
        let time = self.time();
        if let Some(g) = &self.gdi {
            let Some(Coder::Cpu { encoder, ready }) = &mut self.coder else { return Ok(false) };
            return match g.pixels(|bgra, pitch| encoder.encode(bgra, pitch, time, ready)) {
                Some(done) => done.map(|()| true).map_err(Into::into),
                None => Ok(false),
            };
        }
        let held = self.unsent;
        let sent = match (&mut self.coder, &self.wgc) {
            // the frame held is read in place; one let go was converted before
            (Some(Coder::Gpu(g)), Some(w)) => g.submit(if held { w.frame() } else { None }, time)?,
            (Some(Coder::Gpu(g)), None) => g.submit(if held { self.dup.as_ref().and_then(|d| d.frame()) } else { None }, time)?,
            // the encoder may be narrower than the capture by an odd pixel: it reads `width` of every row
            (Some(Coder::Cpu { encoder, ready }), _) => {
                match &mut self.dup {
                    Some(dup) => dup.pixels(|bgra, pitch| encoder.encode(bgra, pitch, time, ready))??,
                    None => return Ok(false),
                }
                true
            }
            (None, _) => false,
        };
        if sent {
            self.unsent = false;
        }
        Ok(sent)
    }

    /// What the encoder has given since: the access units, in the order of the frames.
    pub fn poll(&mut self, out: &mut Vec<Unit>) -> Result<(), Error> {
        match &mut self.coder {
            Some(Coder::Gpu(g)) => g.poll(out)?,
            Some(Coder::Cpu { ready, .. }) => out.append(ready),
            None => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::collections::VecDeque;
    use std::time::Instant;

    use windows::core::w;
    use windows::Win32::Foundation::{COLORREF, RECT};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, FillRect, GetDC, ReleaseDC, SetDIBitsToDevice, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS};
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// The window is filled with noise, not bars.
    static NOISE: AtomicBool = AtomicBool::new(false);

    /// A window that changes at every turn of a loop, so the compositor has a new desktop for every refresh of the display.
    fn animate(stop: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("STATIC"),
                w!(""),
                WS_POPUP | WS_VISIBLE,
                200,
                200,
                1280,
                720,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let dc = GetDC(Some(hwnd));
            // 2560 × 720, the rows of 2560 pixels: a window of 1280 of them is taken at any shift
            let mut seed = 7u32;
            let texture: Vec<u8> = (0..2560 * 720 * 4)
                .map(|n| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    if n % 4 == 3 { 0 } else { 104 + ((seed >> 24) % 48) as u8 }
                })
                .collect();
            let mut info = BITMAPINFO::default();
            info.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: 2560, biHeight: -720, biPlanes: 1, biBitCount: 32, ..Default::default() };
            let mut i = 0u32;
            while !stop.load(Ordering::Relaxed) {
                let colour = COLORREF((i * 7) & 255 | ((i * 3) & 255) << 8 | ((i * 11) & 255) << 16);
                let brush = CreateSolidBrush(colour);
                let x = (i * 13 % 1000) as i32;
                FillRect(dc, &RECT { left: x, top: 0, right: x + 200, bottom: 720 }, brush);
                let _ = DeleteObject(brush.into());
                if NOISE.load(Ordering::Relaxed) {
                    // a texture of faint noise moving across the window: every pixel changes, and the encoder spends what it is given
                    let shift = (i as usize * 7) % 1280;
                    SetDIBitsToDevice(dc, 0, 0, 1280, 720, 0, 0, 0, 720, texture.as_ptr().add(shift * 4) as _, &info, DIB_RGB_COLORS);
                }
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = DispatchMessageW(&message);
                }
                std::thread::sleep(Duration::from_millis(1));
                i = i.wrapping_add(1);
            }
            ReleaseDC(Some(hwnd), dc);
            let _ = DestroyWindow(hwnd);
        })
    }

    struct Numbers {
        units:     usize,
        keyframes: usize,
        bytes:     usize,
        /// From the frame told by the capture to its access unit, in ms.
        latency:   Vec<f64>,
        /// From the frame given to the encoder to its access unit.
        encode:    Vec<f64>,
        /// When each access unit came, in seconds, and its size.
        stamps:    Vec<(f64, usize)>,
        seconds:   f64,
        note:      String,
    }

    impl Numbers {
        fn show(&mut self, what: &str) {
            self.latency.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let at = |q: f64| self.latency.get(((self.latency.len() as f64 * q) as usize).min(self.latency.len().saturating_sub(1))).copied().unwrap_or(0.0);
            let mean = self.latency.iter().sum::<f64>() / self.latency.len().max(1) as f64;
            let encode = self.encode.iter().sum::<f64>() / self.encode.len().max(1) as f64;
            println!(
                "{what}: {:.1} fps ( {} units, {} key ), {:.2} Mbit/s, latency ms: mean {:.1}, p50 {:.1}, p95 {:.1}, max {:.1}; the encoder alone {:.1} - {}",
                self.units as f64 / self.seconds,
                self.units,
                self.keyframes,
                self.bytes as f64 * 8.0 / self.seconds / 1e6,
                mean,
                at(0.5),
                at(0.95),
                at(1.0),
                encode,
                self.note
            );
        }
    }

    /// The loop of `video::stream`, in short: a frame is given when the display changed, one at a time ( `ahead` ), `interval` apart.
    /// `synthetic`: no capture is waited for - the frame is given again as soon as the encoder takes it: what the encoder alone does.
    fn drive(display: &Display, fps: u32, codec: Codec, seconds: f64, synthetic: bool, dump: Option<&str>, tweak: &mut dyn FnMut(&mut Source, f64)) -> Result<Numbers, Error> {
        let interval = Duration::from_micros(1_000_000 / fps as u64);
        let mut source = Source::new(display, fps, std::env::var("BENCH_INIT").ok().and_then(|v| v.parse().ok()).unwrap_or(8_000_000), codec)?;
        let mut numbers = Numbers { units: 0, keyframes: 0, bytes: 0, latency: Vec::new(), encode: Vec::new(), stamps: Vec::new(), seconds, note: String::new() };
        let mut file = dump.map(|p| std::fs::File::create(p).unwrap());
        let mut units = Vec::new();
        let mut encoding: VecDeque<(Instant, Instant)> = VecDeque::new();
        let (mut have_frame, mut dirty, mut want_key) = (false, false, true);
        let mut last_frame = Instant::now() - Duration::from_secs(1);
        let begin = Instant::now();
        let mut captured_at = begin;
        let mut settings = String::new();
        while begin.elapsed().as_secs_f64() < seconds {
            tweak(&mut source, begin.elapsed().as_secs_f64());
            if settings.is_empty() {
                if let Some(Coder::Gpu(g)) = &source.coder {
                    settings = g.settings();
                }
            }
            let wait = if !encoding.is_empty() {
                Duration::from_millis(2)
            } else if dirty {
                interval.saturating_sub(last_frame.elapsed()).max(Duration::from_millis(1))
            } else {
                interval
            };
            if synthetic && have_frame {
                std::thread::sleep(Duration::from_micros(200));
            } else if let Next::Frame = source.next(wait)? {
                have_frame = true;
                dirty = true;
                captured_at = Instant::now();
            }
            units.clear();
            source.poll(&mut units)?;
            for unit in units.drain(..) {
                let (captured, given) = encoding.pop_front().unwrap_or((captured_at, captured_at));
                numbers.latency.push(captured.elapsed().as_secs_f64() * 1000.0);
                numbers.encode.push(given.elapsed().as_secs_f64() * 1000.0);
                numbers.units += 1;
                numbers.stamps.push((begin.elapsed().as_secs_f64(), unit.data.len()));
                numbers.keyframes += unit.keyframe as usize;
                numbers.bytes += unit.data.len();
                if let Some(f) = &mut file {
                    use std::io::Write;
                    f.write_all(&unit.data).unwrap();
                }
            }
            if synthetic {
                captured_at = Instant::now();
                dirty = true;
            }
            if !have_frame || !(dirty || want_key) || last_frame.elapsed() < interval || encoding.len() >= source.ahead() {
                continue;
            }
            if want_key {
                want_key = false;
                source.key_frame();
            }
            let given = Instant::now();
            if source.submit()? {
                encoding.push_back((captured_at, given));
                dirty = false;
                last_frame = captured_at;
            }
        }
        numbers.note = format!("{} [{settings}]", source.announce().unwrap_or_default());
        Ok(numbers)
    }

    fn primary() -> Display {
        let all = displays();
        all.iter().find(|d| d.primary).or(all.first()).cloned().expect("a display")
    }

    fn seconds() -> f64 { std::env::var("BENCH_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(5.0) }

    /// `cargo test --lib numbers -- --ignored --nocapture`: the frame rate and the latency of each codec at 60 and 120 fps, with the
    /// capture of the desktop ( an animated window ) and with the encoder alone.
    #[test]
    #[ignore]
    fn numbers() {
        startup().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let animator = animate(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        let display = primary();
        println!("display {}×{} {}", display.width, display.height, display.name);
        for &codec in codecs() {
            for fps in [60u32, 120] {
                for wgc in [true, false] {
                    super::super::wgc::set_off(!wgc);
                    let what = format!("{codec:?} {fps} fps {}", if wgc { "Graphics Capture" } else { "DXGI" });
                    match drive(&display, fps, codec, seconds(), false, None, &mut |_, _| {}) {
                        Ok(mut n) => n.show(&what),
                        Err(e) => println!("{what}: {e}"),
                    }
                }
                super::super::wgc::set_off(false);
                match drive(&display, fps, codec, seconds(), true, None, &mut |_, _| {}) {
                    Ok(mut n) => n.show(&format!("{codec:?} {fps} fps the encoder alone")),
                    Err(e) => println!("{codec:?} {fps}: {e}"),
                }
            }
        }
        stop.store(true, Ordering::Relaxed);
        animator.join().unwrap();
    }

    /// The H.265 stream of the hardware encoder is Annex B with the parameter sets in front of every key frame; written to a file
    /// for a decoder ( BENCH_DUMP ).
    #[test]
    #[ignore]
    fn h265_stream() {
        startup().unwrap();
        assert!(codecs().contains(&Codec::H265), "no hardware H.265 encoder here");
        let stop = Arc::new(AtomicBool::new(false));
        let animator = animate(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        let folder = super::super::TestDir::new("h265");
        let path = std::env::var("BENCH_DUMP").unwrap_or_else(|_| folder.join("stream.h265").to_string_lossy().into_owned());
        // a key frame asked at 1 s and at 2 s; the bitrate lowered at 2.5 s
        let mut asked = 0;
        let numbers = drive(&primary(), 60, Codec::H265, 4.0, false, Some(&path), &mut |source, at| {
            if at > 1.0 + asked as f64 && asked < 2 {
                asked += 1;
                source.key_frame();
            }
            if at > 2.5 {
                source.set_bitrate(1_000_000);
            }
        });
        stop.store(true, Ordering::Relaxed);
        animator.join().unwrap();
        let mut numbers = numbers.unwrap();
        numbers.show("H265 stream");
        assert!(numbers.units > 30 && numbers.keyframes >= 3, "{} key frames: the first, the two asked, and one with the lower bitrate", numbers.keyframes);
        let bytes = std::fs::read(&path).unwrap();
        let nals = super::super::encode::nal_types(&bytes, Codec::H265);
        println!("NAL types: {:?}", &nals[..nals.len().min(24)]);
        // an access unit delimiter may come first
        let first = nals.iter().position(|&t| t == 32).expect("a VPS");
        assert!(first <= 1 && nals[first..first + 4] == [32u8, 33, 34, 19], "VPS, SPS, PPS, IDR first: {nals:?}");
    }

    /// What the encoder gives follows `set_bitrate`: the rate of a noisy desktop before and after the limit is lowered and raised again.
    #[test]
    #[ignore]
    fn bitrate_follows() {
        startup().unwrap();
        NOISE.store(true, Ordering::Relaxed);
        let stop = Arc::new(AtomicBool::new(false));
        let animator = animate(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        // ( from, to ) in seconds: the limit set at 0, 4, 8 s
        // the limit set during the stream: BENCH_STEPS="4:2000000,8:8000000" - at 4 s, at 8 s
        let steps: Vec<(u32, f64)> = std::env::var("BENCH_STEPS")
            .unwrap_or_else(|_| "4:2000000,8:8000000".into())
            .split(',')
            .map(|p| {
                let (t, r) = p.split_once(':').unwrap();
                (r.parse().unwrap(), t.parse().unwrap())
            })
            .collect();
        let flags: Vec<bool> = std::env::var("BENCH_KEY").map(|_| vec![true]).unwrap_or(vec![false]);
        for &codec in codecs() {
            for &key in &flags {
                let mut next = 0;
                let numbers = drive(&primary(), 60, codec, 12.0, false, None, &mut |source, at| {
                    if next < steps.len() && at >= steps[next].1 {
                        source.set_bitrate(steps[next].0);
                        if key {
                            source.key_frame();
                        }
                        next += 1;
                    }
                })
                .unwrap();
                let rate = |a: f64, b: f64| numbers.stamps.iter().filter(|(t, _)| *t >= a && *t < b).map(|(_, n)| *n).sum::<usize>() as f64 * 8.0 / (b - a) / 1e6;
                println!(
                    "{codec:?} key frame with the change {key}: Mbit/s at limit 8 [1,4): {:.2}, at 2 [5,8): {:.2}, at 2 [6,8): {:.2}, at 8 [9,12): {:.2}",
                    rate(1.0, 4.0),
                    rate(5.0, 8.0),
                    rate(6.0, 8.0),
                    rate(9.0, 12.0)
                );
                let series: Vec<String> = (0..12).map(|t| format!("{:.1}", rate(t as f64, t as f64 + 1.0))).collect();
                println!("  per second: {}", series.join(" "));
            }
        }
        stop.store(true, Ordering::Relaxed);
        animator.join().unwrap();
    }

    /// No key frame but the ones asked: the group of pictures is as long as the stream ( 900 frames and more here, the default of the
    /// encoder is 600 ).
    #[test]
    #[ignore]
    fn no_key_frame_by_the_clock() {
        startup().unwrap();
        for &codec in codecs() {
            let mut numbers = drive(&primary(), 120, codec, 12.0, true, None, &mut |_, _| {}).unwrap();
            numbers.show(&format!("{codec:?} 12 s"));
            assert_eq!(numbers.keyframes, 1, "{codec:?}: {} units, {} key frames", numbers.units, numbers.keyframes);
        }
    }

    /// `--software`: the encoder of Windows on the CPU, H.264 only, and H.265 is refused. Run alone: it turns the hardware off for good.
    #[test]
    #[ignore]
    fn software_source() {
        startup().unwrap();
        software_only();
        assert_eq!(codecs(), &[Codec::H264]);
        let stop = Arc::new(AtomicBool::new(false));
        let animator = animate(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        let display = primary();
        assert!(Source::new(&display, 30, 4_000_000, Codec::H265).is_err());
        let mut numbers = drive(&display, 30, Codec::H264, 3.0, false, None, &mut |_, _| {}).unwrap();
        stop.store(true, Ordering::Relaxed);
        animator.join().unwrap();
        numbers.show("software H264 30 fps");
        assert!(numbers.units >= 1 && numbers.keyframes >= 1); // the converter of the CPU is slow in a debug build at this size
    }

    /// The processor time of this process so far, in seconds ( user + kernel ).
    fn cpu_seconds() -> f64 {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let (mut created, mut exited, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user).unwrap() };
        let ticks = |f: FILETIME| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7;
        ticks(kernel) + ticks(user)
    }

    /// The processor a capture costs while the desktop stays as it is ( the desktop of this machine: not always still ): the loop of the
    /// video with a frame rate asked and no change to take. `cargo test --release --lib idle_cpu -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn idle_cpu() {
        startup().unwrap();
        let display = primary();
        for fps in [30u32, 60] {
            for (name, wgc) in [("Graphics Capture", true), ("DXGI", false)] {
                super::super::wgc::set_off(!wgc);
                let mut source = Source::new(&display, fps, 8_000_000, Codec::H264).unwrap();
                let interval = Duration::from_micros(1_000_000 / fps as u64);
                let (cpu, begin) = (cpu_seconds(), Instant::now());
                let mut frames = 0;
                while begin.elapsed().as_secs_f64() < seconds() {
                    if let Next::Frame = source.next(interval).unwrap() {
                        frames += 1;
                        // what the loop of the video does with a frame: it is encoded
                        let mut out = Vec::new();
                        while !source.submit().unwrap() {
                            // the encoder asks for input once what it made is taken
                            source.poll(&mut out).unwrap();
                            std::thread::sleep(Duration::from_millis(1));
                        }
                    }
                    let mut out = Vec::new();
                    source.poll(&mut out).unwrap();
                }
                let used = cpu_seconds() - cpu;
                println!("{name} {fps} fps: {frames} frames in {:.1} s, {:.1} % of a core", begin.elapsed().as_secs_f64(), used / begin.elapsed().as_secs_f64() * 100.0);
            }
        }
        super::super::wgc::set_off(false);
    }

    /// What the hardware encoder of each codec takes of the settings: `cargo test --lib capabilities -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn capabilities() {
        startup().unwrap();
        let display = primary();
        for &codec in codecs() {
            let source = Source::new(&display, 60, 8_000_000, codec).unwrap();
            if let Some(Coder::Gpu(g)) = &source.coder {
                println!("{codec:?} {}: {}", g.name, g.capabilities());
                println!("  now: {}", g.settings());
            }
        }
    }

    /// The scroll of the window of text, pixels.
    static OFFSET: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

    /// A window of small text - 18 pixels a line, ClearType - at 200, 200 and 1280 × 720, drawn at the scroll in `OFFSET` as it changes.
    fn text_window(stop: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
        use windows::Win32::Graphics::Gdi::*;
        std::thread::spawn(move || unsafe {
            let hwnd = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("STATIC"), w!(""), WS_POPUP | WS_VISIBLE, 200, 200, 1280, 720, None, None, None, None).unwrap();
            let dc = GetDC(Some(hwnd));
            let mem = CreateCompatibleDC(Some(dc));
            let bitmap = CreateCompatibleBitmap(dc, 1280, 720);
            SelectObject(mem, bitmap.into());
            let font = CreateFontW(18, 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Consolas"));
            SelectObject(mem, font.into());
            SetBkMode(mem, TRANSPARENT);
            // 400 lines of words from a generator: nothing repeats
            let mut seed = 99u32;
            let words = ["remote", "desktop", "frame", "encoder", "bitrate", "window", "scroll", "the", "of", "and", "text", "sharp", "blurry", "picture", "settle", "key", "link", "queue", "page", "decode", "0123456789", "Version", "(1.0)", "{x: 42}", "fn main()", "let mut"];
            let lines: Vec<Vec<u16>> = (0..400)
                .map(|_| {
                    let mut line = String::new();
                    while line.len() < 100 {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        line.push_str(words[(seed >> 24) as usize % words.len()]);
                        line.push(' ');
                    }
                    line.encode_utf16().collect()
                })
                .collect();
            let brush = CreateSolidBrush(COLORREF(0x00FFFFFF));
            let mut shown = i32::MIN;
            while !stop.load(Ordering::Relaxed) {
                let offset = OFFSET.load(Ordering::Relaxed);
                if offset != shown {
                    shown = offset;
                    FillRect(mem, &RECT { left: 0, top: 0, right: 1280, bottom: 720 }, brush);
                    for (n, line) in lines.iter().enumerate() {
                        let y = n as i32 * 18 - offset;
                        if (-18..720).contains(&y) {
                            let _ = TextOutW(mem, 4, y, line);
                        }
                    }
                    let _ = BitBlt(dc, 0, 0, 1280, 720, Some(mem), 0, 0, SRCCOPY);
                }
                let mut message = MSG::default();
                while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                    let _ = DispatchMessageW(&message);
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            let _ = DeleteObject(brush.into());
            let _ = DeleteObject(font.into());
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(mem);
            ReleaseDC(Some(hwnd), dc);
            let _ = DestroyWindow(hwnd);
        })
    }

    /// One run of the text window through the encoder: still for a second, 2 s of scroll at 600 pixels a second, then still; `settles`
    /// key frames of the still picture - the first 0.3 s after the scroll stops, the second 1.5 s after. The stream goes to
    /// `<path>.h264` ( .h265 ), a line a unit ( time, bytes, key, mean encode ms ) to `<path>.tsv`.
    fn settle_case(display: &Display, codec: Codec, bitrate: u32, settles: u32, path: &std::path::Path) -> Result<(), Error> {
        use std::io::Write;
        let fps = 60u32;
        let interval = Duration::from_micros(1_000_000 / fps as u64);
        OFFSET.store(0, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(400));
        let mut source = Source::new(display, fps, bitrate, codec)?;
        let mut stream = Vec::new();
        let mut table = String::new();
        let mut units = Vec::new();
        let mut encoding: VecDeque<Instant> = VecDeque::new();
        let (mut have_frame, mut dirty, mut want_key) = (false, false, true);
        let mut last_frame = Instant::now() - Duration::from_secs(1);
        let begin = Instant::now();
        let mut done = 0u32;
        let mut boosted = false;
        while begin.elapsed().as_secs_f64() < 5.5 {
            let t = begin.elapsed().as_secs_f64();
            OFFSET.store((((t - 1.0).clamp(0.0, 2.0)) * 600.0) as i32, Ordering::Relaxed);
            let wait = if !encoding.is_empty() { Duration::from_millis(2) } else if dirty { interval.saturating_sub(last_frame.elapsed()).max(Duration::from_millis(1)) } else { Duration::from_millis(4) };
            if let Next::Frame = source.next(wait)? {
                have_frame = true;
                dirty = true;
            }
            units.clear();
            source.poll(&mut units)?;
            for unit in units.drain(..) {
                let given = encoding.pop_front().unwrap_or_else(Instant::now);
                if unit.keyframe && t > 2.0 && boosted {
                    boosted = false;
                    source.set_bitrate(bitrate); // the boost is for the one frame
                }
                table.push_str(&format!("{:.3}\t{}\t{}\t{:.2}\n", t, unit.data.len(), unit.keyframe as u8, given.elapsed().as_secs_f64() * 1000.0));
                stream.extend_from_slice(&unit.data);
            }
            // the stillness: 3 s is when the scroll stops
            if t >= 3.0 + 0.3 && done == 0 && settles >= 1 || t >= 3.0 + 1.5 && done == 1 && settles >= 2 {
                if encoding.is_empty() && !dirty {
                    done += 1;
                    want_key = true;
                    if let Some(k) = std::env::var("RDP_SETTLE_BOOST").ok().and_then(|v| v.parse::<u32>().ok()) {
                        source.set_bitrate(bitrate.saturating_mul(k).min(60_000_000));
                        boosted = true;
                    }
                }
            }
            if !have_frame || !(dirty || want_key) || last_frame.elapsed() < interval || encoding.len() >= source.ahead() {
                continue;
            }
            if want_key {
                want_key = false;
                source.key_frame();
            }
            let given = Instant::now();
            if source.submit()? {
                encoding.push_back(given);
                dirty = false;
                last_frame = Instant::now();
            }
        }
        let ext = if codec == Codec::H265 { "h265" } else { "h264" };
        std::fs::File::create(path.with_extension(ext))?.write_all(&stream)?;
        std::fs::write(path.with_extension("tsv"), table)?;
        Ok(())
    }

    /// The bitrate of a continuous scroll of the text window as the limit is lowered and raised ( BENCH_STEPS="4:2000000,8:8000000" ): what
    /// the encoder gives each second, with the key frames it was given counted. `RDP_RC`, `RDP_MAXX` for the mode.
    #[test]
    #[ignore]
    fn rate_steps() {
        startup().unwrap();
        let _ = unsafe { windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let steps: Vec<(f64, u32)> = std::env::var("BENCH_STEPS").unwrap_or_else(|_| "4:2000000,8:8000000".into()).split(',').map(|p| {
            let (t, r) = p.split_once(':').unwrap();
            (t.parse().unwrap(), r.parse().unwrap())
        }).collect();
        let stop = Arc::new(AtomicBool::new(false));
        let window = text_window(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        let display = primary();
        for &codec in codecs() {
            OFFSET.store(0, Ordering::Relaxed);
            let mut source = Source::new(&display, 60, 8_000_000, codec).unwrap();
            let interval = Duration::from_micros(16_666);
            let mut units = Vec::new();
            let mut encoding = 0usize;
            let (mut have_frame, mut dirty, mut want_key) = (false, false, true);
            let mut last_frame = Instant::now() - Duration::from_secs(1);
            let begin = Instant::now();
            let mut next = 0;
            let mut per_second = vec![(0usize, 0usize); 13];
            while begin.elapsed().as_secs_f64() < 12.0 {
                let t = begin.elapsed().as_secs_f64();
                OFFSET.store((t * 480.0) as i32, Ordering::Relaxed);
                if next < steps.len() && t >= steps[next].0 {
                    source.set_bitrate(steps[next].1);
                    next += 1;
                }
                if let Next::Frame = source.next(if encoding > 0 { Duration::from_millis(2) } else { Duration::from_millis(8) }).unwrap() {
                    have_frame = true;
                    dirty = true;
                }
                units.clear();
                source.poll(&mut units).unwrap();
                for unit in units.drain(..) {
                    encoding = encoding.saturating_sub(1);
                    let s = &mut per_second[t as usize];
                    s.0 += unit.data.len();
                    s.1 += unit.keyframe as usize;
                }
                if !have_frame || !(dirty || want_key) || last_frame.elapsed() < interval || encoding >= source.ahead() {
                    continue;
                }
                if want_key {
                    want_key = false;
                    source.key_frame();
                }
                if source.submit().unwrap() {
                    encoding += 1;
                    dirty = false;
                    last_frame = Instant::now();
                }
            }
            let line: Vec<String> = per_second[..12].iter().map(|(b, k)| format!("{:.1}{}", *b as f64 * 8.0 / 1e6, if *k > 0 { format!("k{k}") } else { String::new() })).collect();
            let live = if let Some(Coder::Gpu(g)) = &source.coder { g.live() } else { None };
            println!("{codec:?} steps {steps:?}: Mbit/s each second: {} ( k - a key frame ); takes a new rate with no key frame: {live:?}", line.join(" "));
        }
        stop.store(true, Ordering::Relaxed);
        window.join().unwrap();
    }

    /// `BENCH_DIR=<folder> BENCH_CODEC=h264|h265 cargo test --lib sharpness -- --ignored --nocapture`: a window of text that scrolls and then
    /// stands still, encoded at 2, 4 and 8 Mbit/s with no sharp frame, one and two, and at 40 Mbit/s as the reference; the streams are
    /// decoded and compared with a PSNR script of your own. The encoder settings of the run: `RDP_QVS`, `RDP_VBV`.
    #[test]
    #[ignore]
    fn sharpness() {
        startup().unwrap();
        let _ = unsafe { windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let dir = std::path::PathBuf::from(std::env::var("BENCH_DIR").expect("BENCH_DIR"));
        std::fs::create_dir_all(&dir).unwrap();
        let codec = if std::env::var("BENCH_CODEC").is_ok_and(|c| c == "h265") { Codec::H265 } else { Codec::H264 };
        let stop = Arc::new(AtomicBool::new(false));
        let window = text_window(stop.clone());
        std::thread::sleep(Duration::from_millis(500));
        let display = primary();
        println!("display {}×{} {}", display.width, display.height, display.name);
        let mut cases: Vec<(String, u32, u32)> = vec![("ref".into(), 40_000_000, 1)];
        for mbit in [2u32, 4, 8] {
            for settles in [0u32, 1, 2] {
                cases.push((format!("b{mbit}_s{settles}"), mbit * 1_000_000, settles));
            }
        }
        let only = std::env::var("BENCH_ONLY").unwrap_or_default();
        for (name, bitrate, settles) in cases {
            if !only.is_empty() && name != "ref" && !only.split(',').any(|o| o == name) {
                continue;
            }
            if let Err(e) = settle_case(&display, codec, bitrate, settles, &dir.join(&name)) {
                println!("{name}: {e}");
            }
        }
        stop.store(true, Ordering::Relaxed);
        window.join().unwrap();
    }

    /// Whatever the machine has, H.264 is made.
    #[test]
    fn codecs_has_h264() { assert!(codecs().contains(&Codec::H264)); }
}
