// The capture of last resort: GDI. Where DXGI Desktop Duplication cannot start - a virtual machine without a graphics card, a remote
// session, a driver that does not support it - the desktop of the display is copied with BitBlt into a bitmap in memory, as often as
// the frame rate asks, and a frame is told when it differs from the one before. The pixels go to the encoder on the processor.
//
// It costs the processor what the copy of the whole display costs ( GDI knows no dirty rectangles ): on a display of 4K and more it
// makes fewer frames than the rate asked. The pointer is not in the frames - it is told beside them, as the duplication tells it.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{E_ACCESSDENIED, E_FAIL, LPARAM, RECT};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory4, DXGI_ERROR_ACCESS_LOST, DXGI_ERROR_NOT_CURRENTLY_AVAILABLE, DXGI_ERROR_SESSION_DISCONNECTED,
    DXGI_ERROR_UNSUPPORTED,
};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDCW, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors, GdiFlush, GetDC, GetMonitorInfoW, GetObjectW,
    ReleaseDC, SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CAPTUREBLT, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, HMONITOR, MONITORINFO, MONITORINFOEXW,
    ROP_CODE, SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetCursorInfo, GetIconInfo, GetSystemMetrics, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, HICON, ICONINFO, SM_CMONITORS,
};

use super::capture::Display;
use crate::video::{Error, Next, Pointer};

/// The size of the pieces the frame is compared by, bytes.
pub const BLOCK: usize = 4096;

/// How long the display is let to stay as it is before the mode is looked at again.
const MODE_LOOK: Duration = Duration::from_millis(250);

/// A display that has not changed for this long is looked at no oftener than every `IDLE_EVERY`: a copy of a whole display is most
/// of what a core can do, and nobody is told of a still screen. The first change is seen that much later, at most; the pointer is told
/// as often as before.
const IDLE_AFTER: Duration = Duration::from_secs(1);
const IDLE_EVERY: Duration = Duration::from_millis(66);

static FORCED: AtomicBool = AtomicBool::new(false);

/// The displays whose duplication did not start: GDI from then on, for the session. By name.
static FAILED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// GDI captures every display: `--gdi`.
pub fn force() { FORCED.store(true, Ordering::Relaxed); }

/// `--gdi`, or the variable `RDP_GDI` is set.
pub fn forced() -> bool {
    static ENV: OnceLock<bool> = OnceLock::new();
    FORCED.load(Ordering::Relaxed) || *ENV.get_or_init(|| std::env::var("RDP_GDI").is_ok_and(|v| !v.is_empty() && v != "0"))
}

/// This display is captured by GDI: it is wanted, the display has no output of DXGI, or its duplication did not start before.
pub fn wanted(display: &Display) -> bool { forced() || display.output.is_none() || super::locked(&FAILED).contains(&display.name) }

/// The duplication of this display did not start - GDI from now on.
pub fn remember(display: &Display) {
    let mut failed = super::locked(&FAILED);
    if !failed.contains(&display.name) {
        failed.push(display.name.clone());
    }
}

/// What the duplication says when the machine cannot do it at all - no graphics card, a remote session, a driver without it - and not
/// a thing that passes: a switch of the desktop, a changed mode.
pub fn fallback(e: &windows::core::Error) -> bool {
    let code = e.code();
    code == E_ACCESSDENIED || code == DXGI_ERROR_UNSUPPORTED || code == DXGI_ERROR_NOT_CURRENTLY_AVAILABLE || code == DXGI_ERROR_SESSION_DISCONNECTED
}

/// The bytes in a row of a bitmap of `width` pixels of `bits` bits: Windows aligns rows to 4 bytes.
pub fn stride(width: u32, bits: u32) -> usize { ((width as usize * bits as usize + 31) / 32) * 4 }

/// The index of the first piece of `BLOCK` bytes where the two differ; `None` - they are the same.
pub fn first_change(a: &[u8], b: &[u8]) -> Option<usize> {
    if a.len() != b.len() {
        return Some(0);
    }
    a.chunks(BLOCK).zip(b.chunks(BLOCK)).position(|(x, y)| x != y)
}

/// The time between captures at `fps`.
pub fn interval_of(fps: u32) -> Duration { Duration::from_micros(1_000_000 / fps.max(1) as u64) }

/// The time between captures: `interval`, longer for a display that has not changed for `still_for` ( `None` - it changed at the last look ).
pub fn pace(interval: Duration, still_for: Option<Duration>) -> Duration {
    match still_for {
        Some(still) if still >= IDLE_AFTER => interval.max(IDLE_EVERY),
        _ => interval,
    }
}

/// The next capture: how long to sleep till it is due, if that is within `left` - `None`: it is not, `left` is slept and nothing is told.
/// `since` - the time from the last capture, `None` before the first.
pub fn due_in(since: Option<Duration>, interval: Duration, left: Duration) -> Option<Duration> {
    let rest = since.map_or(Duration::ZERO, |s| interval.saturating_sub(s));
    (rest <= left).then_some(rest)
}

/// A bitmap of 32 bits a pixel, top row first, in memory the program reads - and a device context it is selected into.
struct Dib {
    dc:     HDC,
    bitmap: HBITMAP,
    old:    HGDIOBJ,
    bits:   *mut u8,
    stride: usize,
    height: usize,
}

impl Dib {
    fn new(width: u32, height: u32) -> windows::core::Result<Self> {
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            let mut info = BITMAPINFO::default();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize:     std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth:    width as i32,
                biHeight:   -(height as i32),
                biPlanes:   1,
                biBitCount: 32,
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bitmap) if !bits.is_null() => bitmap,
                Ok(bitmap) => {
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                    let _ = DeleteDC(dc);
                    return Err(E_FAIL.into());
                }
                Err(e) => {
                    let _ = DeleteDC(dc);
                    return Err(e);
                }
            };
            let old = SelectObject(dc, HGDIOBJ(bitmap.0));
            Ok(Self { dc, bitmap, old, bits: bits as *mut u8, stride: stride(width, 32), height: height as usize })
        }
    }

    fn bytes(&self) -> &[u8] {
        // SAFETY: the bitmap of `stride * height` bytes lives as long as `self`; GDI writes it only in the calls of this thread
        unsafe { std::slice::from_raw_parts(self.bits, self.stride * self.height) }
    }

    fn bytes_mut(&mut self) -> &mut [u8] {
        // SAFETY: as `bytes`
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.stride * self.height) }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            let _ = DeleteDC(self.dc);
        }
    }
}

/// The capture of one display by GDI.
pub struct Gdi {
    source:   HDC,
    /// The source is the context of the whole screen ( `GetDC` ), not of this display: the display is at `origin` in it.
    screen:   bool,
    origin:   (i32, i32),
    pub width:  u32,
    pub height: u32,
    /// Two bitmaps, by turns: one is the last frame that differed ( what the encoder reads ), the other is copied into.
    frames:   [Dib; 2],
    latest:   Option<usize>,
    interval: Duration,
    last:     Option<Instant>,
    /// Since when the copies are the same as the frame before; none - the last one differed.
    still:    Option<Instant>,
    /// When the frame in `latest` was copied: QPC.
    pub time: i64,
    pub pointer: Pointer,
    /// The pointer drawn last, and where its hot spot is.
    cursor:   *mut c_void,
    monitor:  HMONITOR,
    rect:     (i32, i32, u32, u32),
    monitors: i32,
    looked:   Instant,
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
}

fn qpc() -> i64 {
    let mut now = 0;
    unsafe { QueryPerformanceCounter(&mut now) };
    now
}

/// `lost` of `video.rs` takes this for a desktop that changed: the capture is made again.
fn lost() -> Error { Box::new(windows::core::Error::from(DXGI_ERROR_ACCESS_LOST)) }

impl Gdi {
    pub fn new(display: &Display, fps: u32) -> windows::core::Result<Self> {
        // the worker of the service captures the desktop that has the input: the login screen, the prompt of UAC too
        super::desktop::follow();
        let (width, height) = (display.width, display.height);
        unsafe {
            // the context of this display alone: its desktop from (0, 0); where Windows gives none, the context of the screen
            let device: Vec<u16> = format!("\\\\.\\{}", display.name).encode_utf16().chain(Some(0)).collect();
            let own = CreateDCW(w!("DISPLAY"), PCWSTR(device.as_ptr()), PCWSTR::null(), None);
            let (source, screen, origin) = if own.is_invalid() {
                let all = GetDC(None);
                if all.is_invalid() {
                    return Err(windows::core::Error::from_thread());
                }
                (all, true, (display.x, display.y))
            } else {
                (own, false, (0, 0))
            };
            let release = |source: HDC| {
                if screen {
                    ReleaseDC(None, source);
                } else {
                    let _ = DeleteDC(source);
                }
            };
            let frames = match (Dib::new(width, height), Dib::new(width, height)) {
                (Ok(a), Ok(b)) => [a, b],
                (Err(e), _) | (_, Err(e)) => {
                    release(source);
                    return Err(e);
                }
            };
            Ok(Self {
                source,
                screen,
                origin,
                width,
                height,
                frames,
                latest: None,
                interval: interval_of(fps),
                last: None,
                still: None,
                time: 0,
                pointer: Pointer::default(),
                cursor: std::ptr::null_mut(),
                monitor: display.monitor,
                rect: (display.x, display.y, width, height),
                monitors: GetSystemMetrics(SM_CMONITORS),
                looked: Instant::now(),
            })
        }
    }

    /// The pixels of the last frame that differed to `f`: BGRA, rows `pitch` bytes apart. `None` before the first.
    pub fn pixels<R>(&self, f: impl FnOnce(&[u8], usize) -> R) -> Option<R> {
        let frame = &self.frames[self.latest?];
        Some(f(frame.bytes(), frame.stride))
    }

    /// Waits for the display to change, `wait` at most: the display is copied as often as the frame rate asks - never faster - and
    /// compared with the frame before.
    pub fn next(&mut self, wait: Duration) -> Result<Next, Error> {
        let deadline = Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match due_in(self.last.map(|t| t.elapsed()), pace(self.interval, self.still.map(|t| t.elapsed())), left) {
                Some(rest) => {
                    if !rest.is_zero() {
                        std::thread::sleep(rest);
                    }
                }
                None => {
                    std::thread::sleep(left);
                    self.tell_pointer();
                    return Ok(Next::Nothing);
                }
            }
            self.look_at_mode()?;
            if self.copy()? {
                self.tell_pointer();
                return Ok(Next::Frame);
            }
        }
    }

    /// The display copied into the bitmap that is not the last frame; `true` when it differs from it.
    fn copy(&mut self) -> Result<bool, Error> {
        let scratch = match self.latest {
            Some(i) => 1 - i,
            None => 0,
        };
        let copied = unsafe {
            BitBlt(self.frames[scratch].dc, 0, 0, self.width as i32, self.height as i32, Some(self.source), self.origin.0, self.origin.1, ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0))
        };
        self.last = Some(Instant::now());
        if copied.is_err() {
            // the desktop went elsewhere, or the mode changed: the capture is made again - not at once, it would turn in a loop
            std::thread::sleep(MODE_LOOK);
            return Err(lost());
        }
        unsafe {
            let _ = GdiFlush();
        }
        let changed = match self.latest {
            None => true,
            Some(i) => first_change(self.frames[i].bytes(), self.frames[scratch].bytes()).is_some(),
        };
        if changed {
            self.latest = Some(scratch);
            self.time = qpc();
            self.still = None;
        } else if self.still.is_none() {
            self.still = Some(Instant::now());
        }
        Ok(changed)
    }

    /// The mode of the display or the set of displays changed: the capture is made again, as the duplication would be lost.
    fn look_at_mode(&mut self) -> Result<(), Error> {
        if self.looked.elapsed() < MODE_LOOK {
            return Ok(());
        }
        self.looked = Instant::now();
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let r = unsafe {
            if !GetMonitorInfoW(self.monitor, &mut info).as_bool() {
                return Err(lost());
            }
            (info.rcMonitor.left, info.rcMonitor.top, (info.rcMonitor.right - info.rcMonitor.left) as u32, (info.rcMonitor.bottom - info.rcMonitor.top) as u32)
        };
        if r != self.rect || unsafe { GetSystemMetrics(SM_CMONITORS) } != self.monitors {
            return Err(lost());
        }
        Ok(())
    }

    /// The pointer: where it is, and its shape when it is another.
    fn tell_pointer(&mut self) {
        let mut info = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if unsafe { GetCursorInfo(&mut info) }.is_err() {
            return;
        }
        let (x, y) = (info.ptScreenPos.x - self.rect.0, info.ptScreenPos.y - self.rect.1);
        self.pointer.visible = info.flags.0 & CURSOR_SHOWING.0 != 0 && x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height;
        self.pointer.x = x;
        self.pointer.y = y;
        if self.pointer.visible && info.hCursor.0 != self.cursor {
            self.cursor = info.hCursor.0;
            if let Some(shape) = cursor_shape(HICON(info.hCursor.0)) {
                self.pointer.shape = Some(shape);
            }
        }
    }
}

impl Drop for Gdi {
    fn drop(&mut self) {
        unsafe {
            if self.screen {
                ReleaseDC(None, self.source);
            } else {
                let _ = DeleteDC(self.source);
            }
        }
    }
}

/// The shape of a pointer as BGRA with alpha, not premultiplied: width, height, hot spot. It is drawn twice, on black and on white;
/// what shows through is the transparency. A pixel that inverts the screen is black, as the duplication's shapes are made.
fn cursor_shape(cursor: HICON) -> Option<(u32, u32, u32, u32, Vec<u8>)> {
    unsafe {
        let mut info = ICONINFO::default();
        GetIconInfo(cursor, &mut info).ok()?;
        let mut bitmap = BITMAP::default();
        let source = if info.hbmColor.is_invalid() { info.hbmMask } else { info.hbmColor };
        let got = GetObjectW(HGDIOBJ(source.0), std::mem::size_of::<BITMAP>() as i32, Some(&mut bitmap as *mut _ as *mut c_void));
        // a pointer of two masks has the AND mask over the XOR mask in one bitmap
        let (width, height) = (bitmap.bmWidth, if info.hbmColor.is_invalid() { bitmap.bmHeight / 2 } else { bitmap.bmHeight });
        let hotspot = (info.xHotspot, info.yHotspot);
        let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        }
        if got == 0 || !(1..=256).contains(&width) || !(1..=256).contains(&height) {
            return None;
        }
        let mut dib = Dib::new(width as u32, height as u32).ok()?;
        let mut drawn: [Vec<u8>; 2] = [Vec::new(), Vec::new()];
        for (pass, out) in drawn.iter_mut().enumerate() {
            dib.bytes_mut().fill(if pass == 0 { 0 } else { 0xFF });
            DrawIconEx(dib.dc, 0, 0, cursor, width, height, 0, None, DI_NORMAL).ok()?;
            let _ = GdiFlush();
            *out = dib.bytes().to_vec();
        }
        Some((width as u32, height as u32, hotspot.0, hotspot.1, unmix(&drawn[0], &drawn[1])))
    }
}

/// The pixels of a picture drawn on black and on white, as BGRA with alpha, not premultiplied.
pub fn unmix(on_black: &[u8], on_white: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; on_black.len()];
    for ((o, b), w) in out.chunks_exact_mut(4).zip(on_black.chunks_exact(4)).zip(on_white.chunks_exact(4)) {
        // what the background lets through: 255 where it shows fully, 0 where the pixel covers it
        let through = (0..3).map(|c| w[c] as i32 - b[c] as i32).min().unwrap();
        if through < -127 {
            o.copy_from_slice(&[0, 0, 0, 255]); // inverts the screen
        } else {
            let alpha = (255 - through.max(0)).clamp(0, 255);
            if alpha > 0 {
                for c in 0..3 {
                    o[c] = (b[c] as i32 * 255 / alpha).min(255) as u8;
                }
            }
            o[3] = alpha as u8;
        }
    }
    out
}

/// The displays of the machine as Windows lists the monitors, where DXGI lists none: no output to duplicate, the adapter is the
/// software one of Windows - a name only. They are captured by GDI.
pub fn monitors() -> Vec<Display> {
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let list = &mut *(data.0 as *mut Vec<HMONITOR>);
        list.push(monitor);
        BOOL(1)
    }
    let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory4>() }) else { return Vec::new() };
    let Ok(adapter) = (unsafe { factory.EnumWarpAdapter::<IDXGIAdapter1>() }) else { return Vec::new() };
    let mut handles: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(each), LPARAM(&mut handles as *mut _ as isize));
    }
    let mut list = Vec::new();
    for monitor in handles.into_iter().take(16) {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if !unsafe { GetMonitorInfoW(monitor, &mut info.monitorInfo) }.as_bool() {
            continue;
        }
        let r = info.monitorInfo.rcMonitor;
        let device = String::from_utf16_lossy(&info.szDevice).trim_end_matches('\0').to_string();
        list.push(Display {
            screen:  list.len() as u8,
            x:       r.left,
            y:       r.top,
            width:   (r.right - r.left) as u32,
            height:  (r.bottom - r.top) as u32,
            name:    device.trim_start_matches("\\\\.\\").to_string(),
            primary: info.monitorInfo.dwFlags & 1 != 0, // MONITORINFOF_PRIMARY
            adapter: adapter.clone(),
            output:  None,
            monitor,
        });
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_aligned_to_four_bytes() {
        assert_eq!(stride(1920, 32), 7680);
        assert_eq!(stride(1, 32), 4);
        assert_eq!(stride(1, 24), 4);
        assert_eq!(stride(5, 24), 16);
        assert_eq!(stride(4320, 32), 17280);
        assert_eq!(stride(33, 8), 36);
    }

    #[test]
    fn a_change_is_found_in_its_block() {
        let a = vec![7u8; BLOCK * 3 + 100];
        let mut b = a.clone();
        assert_eq!(first_change(&a, &b), None);
        b[BLOCK * 3 + 99] = 8; // the short last block
        assert_eq!(first_change(&a, &b), Some(3));
        b[BLOCK] = 1;
        assert_eq!(first_change(&a, &b), Some(1));
        b[0] = 9;
        assert_eq!(first_change(&a, &b), Some(0));
        b[BLOCK - 1] = 0;
        assert_eq!(first_change(&a, &a[..BLOCK]), Some(0)); // another size is another picture
        assert_eq!(first_change(&[], &[]), None);
    }

    #[test]
    fn the_capture_waits_for_its_time() {
        let interval = interval_of(30);
        assert_eq!(interval, Duration::from_micros(33_333));
        assert_eq!(interval_of(0), Duration::from_secs(1));
        // the first capture is at once
        assert_eq!(due_in(None, interval, Duration::ZERO), Some(Duration::ZERO));
        // too early, and the time asked for is long enough: sleep the rest
        assert_eq!(due_in(Some(Duration::from_millis(10)), interval, Duration::from_millis(100)), Some(interval - Duration::from_millis(10)));
        // too early, and the time asked for ends first: nothing is copied
        assert_eq!(due_in(Some(Duration::from_millis(10)), interval, Duration::from_millis(5)), None);
        // late: at once, however short the time
        assert_eq!(due_in(Some(Duration::from_millis(50)), interval, Duration::ZERO), Some(Duration::ZERO));
        // on the dot
        assert_eq!(due_in(Some(interval), interval, Duration::ZERO), Some(Duration::ZERO));
    }

    #[test]
    fn a_still_display_is_looked_at_less_often() {
        let interval = interval_of(60);
        // changed at the last look, or still for less than a second: as often as the rate asks
        assert_eq!(pace(interval, None), interval);
        assert_eq!(pace(interval, Some(Duration::from_millis(999))), interval);
        // still for a second: no oftener than every 66 ms
        assert_eq!(pace(interval, Some(IDLE_AFTER)), IDLE_EVERY);
        // a rate slower than that stays as it is
        assert_eq!(pace(interval_of(10), Some(Duration::from_secs(60))), interval_of(10));
    }

    #[test]
    fn the_duplication_that_cannot_be_made_is_told_from_one_that_passes() {
        use windows::core::Error;
        for code in [E_ACCESSDENIED, DXGI_ERROR_UNSUPPORTED, DXGI_ERROR_NOT_CURRENTLY_AVAILABLE, DXGI_ERROR_SESSION_DISCONNECTED] {
            assert!(fallback(&Error::from(code)));
        }
        // a switch of the desktop or a mode change is a restart of the duplication, not the end of it
        assert!(!fallback(&Error::from(DXGI_ERROR_ACCESS_LOST)));
        assert!(!fallback(&Error::from(E_FAIL)));
    }

    /// The monitors of the desktop as Windows lists them, for a machine where DXGI lists none. Needs a desktop.
    #[test]
    #[ignore]
    fn monitors_are_listed_without_dxgi() {
        let list = monitors();
        assert!(!list.is_empty());
        assert!(list.iter().all(|d| d.output.is_none() && wanted(d)));
        assert!(list.iter().any(|d| d.primary));
        for d in &list {
            println!("{} {}x{} at {},{}", d.name, d.width, d.height, d.x, d.y);
        }
    }

    #[test]
    fn what_shows_through_is_the_alpha() {
        // opaque red, transparent, half of white, inverting
        let black = [0, 0, 200, 0, 0, 0, 0, 0, 127, 127, 127, 0, 255, 255, 255, 0];
        let white = [0, 0, 200, 0, 255, 255, 255, 0, 255, 255, 255, 0, 0, 0, 0, 0];
        let out = unmix(&black, &white);
        assert_eq!(&out[0..4], &[0, 0, 200, 255]);
        assert_eq!(out[7], 0);
        assert_eq!(out[11], 127); // 255 - (255 - 127)
        assert!(out[8] >= 254); // 127 * 255 / 127
        assert_eq!(&out[12..16], &[0, 0, 0, 255]);
    }

    /// The display captured for real: needs a desktop. `cargo test --lib gdi_copies -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn gdi_copies_the_primary_display() {
        let all = super::super::capture::displays();
        let display = all.iter().find(|d| d.primary).or(all.first()).expect("a display");
        let mut gdi = Gdi::new(display, 30).unwrap();
        let begin = Instant::now();
        let mut frames = 0;
        let mut checks = 0;
        while begin.elapsed() < Duration::from_secs(3) {
            checks += 1;
            if let Next::Frame = gdi.next(Duration::from_millis(50)).unwrap() {
                frames += 1;
            }
        }
        let seen = gdi.pixels(|b, pitch| (b.len(), pitch)).unwrap();
        println!("{}x{}: {frames} frames in {checks} looks, {} bytes, pitch {}", display.width, display.height, seen.0, seen.1);
        assert_eq!(seen.1, display.width as usize * 4);
        assert!(frames >= 1);
    }

    /// What one copy of the display costs, and what the comparison of two copies costs. `--ignored --nocapture`
    #[test]
    #[ignore]
    fn gdi_costs() {
        let all = super::super::capture::displays();
        let display = all.iter().find(|d| d.primary).or(all.first()).expect("a display");
        let mut gdi = Gdi::new(display, 30).unwrap();
        let n = 20;
        let t = Instant::now();
        for _ in 0..n {
            unsafe { BitBlt(gdi.frames[0].dc, 0, 0, gdi.width as i32, gdi.height as i32, Some(gdi.source), gdi.origin.0, gdi.origin.1, ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0)).unwrap() };
        }
        let with = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let t = Instant::now();
        for _ in 0..n {
            unsafe { BitBlt(gdi.frames[0].dc, 0, 0, gdi.width as i32, gdi.height as i32, Some(gdi.source), gdi.origin.0, gdi.origin.1, SRCCOPY).unwrap() };
        }
        let without = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        unsafe { BitBlt(gdi.frames[1].dc, 0, 0, gdi.width as i32, gdi.height as i32, Some(gdi.source), gdi.origin.0, gdi.origin.1, SRCCOPY).unwrap() };
        let t = Instant::now();
        let mut same = 0;
        for _ in 0..n {
            same += first_change(gdi.frames[0].bytes(), gdi.frames[1].bytes()).is_none() as u32;
        }
        let diff = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        // the same copy for smaller parts of the display: what a display of that size would cost
        for (w, h) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
            let (w, h) = (w.min(gdi.width as i32), h.min(gdi.height as i32));
            let t = Instant::now();
            for _ in 0..n {
                unsafe { BitBlt(gdi.frames[0].dc, 0, 0, w, h, Some(gdi.source), gdi.origin.0, gdi.origin.1, ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0)).unwrap() };
            }
            println!("  {w}x{h} of it: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
        }
        // the context of the whole screen, not of this display
        unsafe {
            let all = GetDC(None);
            let (w, h) = (1920.min(gdi.width as i32), 1080.min(gdi.height as i32));
            let t = Instant::now();
            for _ in 0..n {
                BitBlt(gdi.frames[0].dc, 0, 0, w, h, Some(all), display.x, display.y, ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0)).unwrap();
            }
            println!("  {w}x{h} from GetDC(NULL): {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
            ReleaseDC(None, all);
        }
        // two equal frames: the whole of them is compared
        let copy = gdi.frames[0].bytes().to_vec();
        gdi.frames[1].bytes_mut().copy_from_slice(&copy);
        let t = Instant::now();
        for _ in 0..n {
            assert!(first_change(gdi.frames[0].bytes(), gdi.frames[1].bytes()).is_none());
        }
        println!("  equal frames compared whole: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
        println!("{}x{}: BitBlt with CAPTUREBLT {with:.1} ms, without {without:.1} ms; compare {diff:.1} ms ( {same} of {n} the same )", display.width, display.height);
    }
}
