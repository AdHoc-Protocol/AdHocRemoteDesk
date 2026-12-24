// The capture of a display by Windows Graphics Capture: the compositor hands the frames of the monitor over as they are made, as
// textures of the device of the encoder - no copy, no yellow border where the system lets it go, no pointer in them.
//
// It is the first choice of the program of a user. It is not used by the worker of the service, run as the system - on Windows 10
// the capture of the system faults inside the system's own code - nor in session 0, nor on the login screen and the secure desktop,
// where it gives nothing: those keep DXGI Desktop Duplication ( src/win/capture.rs ). The pointer comes from a duplication of the
// same display that reads nothing but the pointer: the viewer draws it, as with DXGI alone.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::core::{factory, Interface, Result};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, DXGI_ERROR_ACCESS_LOST};
use windows::Win32::Security::{GetTokenInformation, IsWellKnownSid, TokenUser, WinLocalSystemSid, TOKEN_QUERY, TOKEN_USER};
use windows::Win32::System::Threading::{CreateEventW, GetCurrentProcess, OpenProcessToken, SetEvent, WaitForSingleObject};
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;

use super::capture::Duplicator;
use crate::video::Next;

/// Graphics Capture failed or is not wanted: DXGI from then on.
static OFF: AtomicBool = AtomicBool::new(false);

/// Graphics Capture is no more used by this program: for a machine where it gave nothing, and for a test that compares the two.
pub fn disable() { OFF.store(true, Ordering::Relaxed); }

#[cfg(test)]
pub fn set_off(off: bool) { OFF.store(off, Ordering::Relaxed); }

/// How long a wait on the frames goes on before the pointer is looked at again: the pointer moves with no frame of the desktop.
const SLICE_MS: u32 = 5;
/// Frames the pool holds: one is held for the encoder, the others queue; only the newest is taken.
const BUFFERS: i32 = 4;

/// Whether this program may start Graphics Capture: not as the system, not in session 0, not as the worker of the service.
pub fn allowed() -> bool {
    if OFF.load(Ordering::Relaxed) || crate::session::autostart() {
        return false;
    }
    // SAFETY: calls of the system on the process itself; the token handle is closed here.
    unsafe {
        let mut session = 0u32;
        if windows::Win32::System::RemoteDesktop::ProcessIdToSessionId(windows::Win32::System::Threading::GetCurrentProcessId(), &mut session).is_err() || session == 0 {
            return false;
        }
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut buffer = [0u64; 32];
        let mut length = 0u32;
        let system = GetTokenInformation(token, TokenUser, Some(buffer.as_mut_ptr().cast()), std::mem::size_of_val(&buffer) as u32, &mut length).is_ok()
            && IsWellKnownSid((*(buffer.as_ptr() as *const TOKEN_USER)).User.Sid, WinLocalSystemSid).as_bool();
        let _ = CloseHandle(token);
        if system {
            return false;
        }
        GraphicsCaptureSession::IsSupported().unwrap_or(false)
    }
}

/// An event of the system, closed when the last who holds it lets go: the handler of the frames runs on threads of the system.
struct Event(HANDLE);

// SAFETY: a handle of an event is used from any thread.
unsafe impl Send for Event {}
unsafe impl Sync for Event {}

impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub struct Wgc {
    pool:    Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    item:    GraphicsCaptureItem,
    arrived: i64,
    closed:  i64,
    /// Set at every frame that comes: what the thread of the video waits on.
    event:   Arc<Event>,
    gone:    Arc<AtomicBool>,
    /// The frame given last, held until the next is taken - the encoder reads its texture in place.
    held:    Option<(Direct3D11CaptureFrame, ID3D11Texture2D)>,
    /// The size of the monitor the pool was made for.
    size:    (i32, i32),
    /// When the frame held was presented: QPC.
    pub time: i64,
    frequency: i64,
    /// Frames given since it started.
    frames:  u64,
    started: Instant,
}

impl Wgc {
    /// The capture of the display `dup` duplicates, on its device; frames come at `fps` at the most. The pointer of `dup` is all that is
    /// read of the duplication from now on.
    pub fn new(dup: &mut Duplicator, fps: u32) -> Result<Self> {
        if !allowed() {
            return Err(windows::core::Error::new(windows::Win32::Foundation::E_NOTIMPL, "Graphics Capture is not used here"));
        }
        // SAFETY: calls of the system with objects made here.
        unsafe {
            let interop = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
            let item: GraphicsCaptureItem = interop.CreateForMonitor(dup.display.monitor)?;
            let size = item.Size()?;
            let dxgi: IDXGIDevice = dup.device.cast()?;
            let device: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, DirectXPixelFormat::B8G8R8A8UIntNormalized, BUFFERS, size)?;
            let session = pool.CreateCaptureSession(&item)?;
            // the viewer draws the pointer itself
            session.SetIsCursorCaptureEnabled(false)?;
            // no frame around the monitor, where the system lets it go ( Windows 11 ); and frames as often as the rate asked, not at the
            // 60 Hz it holds them to by default ( Windows 11, 22H2 )
            let _ = session.SetIsBorderRequired(false);
            let _ = session.SetMinUpdateInterval(TimeSpan { duration: 10_000_000 / (fps.max(1) as i64 * 2) });

            let event = Arc::new(Event(CreateEventW(None, false, false, None)?));
            let gone = Arc::new(AtomicBool::new(false));
            let signal = event.clone();
            let arrived = pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
                let _ = SetEvent(signal.0);
                Ok(())
            }))?;
            let (signal, flag) = (event.clone(), gone.clone());
            let closed = item.Closed(&TypedEventHandler::new(move |_, _| {
                flag.store(true, Ordering::Release);
                let _ = SetEvent(signal.0);
                Ok(())
            }))?;
            let mut frequency = 0i64;
            QueryPerformanceFrequency(&mut frequency);
            session.StartCapture()?;
            Ok(Self {
                pool,
                session,
                item,
                arrived,
                closed,
                event,
                gone,
                held: None,
                size: (size.Width, size.Height),
                time: 0,
                frequency: frequency.max(1),
                frames: 0,
                started: Instant::now(),
            })
        }
    }

    /// The texture of the frame held, as the monitor shows it.
    pub fn frame(&self) -> Option<&ID3D11Texture2D> { self.held.as_ref().map(|(_, texture)| texture) }

    /// Waits for the next frame or change of the pointer, `ms` at most; the frame held is let go first. `Err` with `DXGI_ERROR_ACCESS_LOST` -
    /// the monitor changed its mode or went away: make a new one. Any other `Err` - Graphics Capture gives nothing here: DXGI is to take over.
    pub fn next(&mut self, dup: &mut Duplicator, ms: u32) -> Result<Next> {
        self.held = None;
        let until = Instant::now() + Duration::from_millis(ms as u64);
        loop {
            if self.gone.load(Ordering::Acquire) {
                return Err(DXGI_ERROR_ACCESS_LOST.into());
            }
            // the pointer first: it is current when the frame is told
            let pointer = dup.next(0)?;
            if self.take()? {
                return Ok(Next::Frame);
            }
            if let Next::Pointer = pointer {
                return Ok(Next::Pointer);
            }
            // the desktop changes and no frame comes: Graphics Capture does not work on this machine
            if self.frames == 0 && matches!(pointer, Next::Frame) && self.started.elapsed() > Duration::from_secs(3) {
                return Err(windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "Graphics Capture gave no frame"));
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(Next::Nothing);
            }
            unsafe { WaitForSingleObject(self.event.0, (left.as_millis() as u32).clamp(1, SLICE_MS)) };
        }
    }

    /// The newest frame of the pool, if there is one: the older ones are let go.
    fn take(&mut self) -> Result<bool> {
        let mut newest = None;
        while let Ok(frame) = self.pool.TryGetNextFrame() {
            newest = Some(frame);
        }
        let Some(frame) = newest else { return Ok(false) };
        let content = frame.ContentSize()?;
        if (content.Width, content.Height) != self.size {
            return Err(DXGI_ERROR_ACCESS_LOST.into());
        }
        let texture: ID3D11Texture2D = unsafe { frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
        let ticks = frame.SystemRelativeTime().map(|t| t.duration).unwrap_or(0);
        self.time = if ticks > 0 { (ticks as i128 * self.frequency as i128 / 10_000_000) as i64 } else { now() };
        self.frames += 1;
        self.held = Some((frame, texture));
        Ok(true)
    }
}

#[link(name = "kernel32")]
extern "system" {
    fn QueryPerformanceCounter(count: *mut i64) -> i32;
    fn QueryPerformanceFrequency(frequency: *mut i64) -> i32;
}

fn now() -> i64 {
    let mut count = 0i64;
    unsafe { QueryPerformanceCounter(&mut count) };
    count
}

impl Drop for Wgc {
    fn drop(&mut self) {
        self.held = None;
        let _ = self.pool.RemoveFrameArrived(self.arrived);
        let _ = self.item.RemoveClosed(self.closed);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
