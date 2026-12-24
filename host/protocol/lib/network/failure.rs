// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Transport failures and their reporting context.
//!
//! A host reports socket errors, protocol failures, callback panics, and journal errors to its
//! failure handler. I/O loops report their own failures to the engine handler.

use std::sync::{Arc, LazyLock};

pub use crate::lib::adhoc::connection::external::{print_console, OnFailure};

/// A panic as the failure it is: what it said, when it said it in text.
pub(crate) fn panicked(why: &(dyn std::any::Any + Send)) -> std::io::Error {
    let text = why.downcast_ref::<&str>().copied().or_else(|| why.downcast_ref::<String>().map(String::as_str)).unwrap_or("not text");
    std::io::Error::other(format!("panicked: {text}"))
}

/// A peer that breaks the protocol.
pub(crate) fn protocol(why: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, why.into())
}

/// The reasons of the runtime to ask for a ban: a peer that does not speak the protocol of the port,
/// found at a connection the server accepted, before the protocol began ( `BAN.md` ). The reasons of
/// a program are not listed anywhere: it calls `ban` of the connection
/// ([`External::ban`](crate::lib::adhoc::connection::external::External::ban)). The ban itself is
/// the setting of a server ( `ban::Ban` ): with none, a failure of this kind is what it always was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BanReason {
    /// The first byte at a multiplexed port names no connection of the port.
    NoHost,
    /// At a WebSocket port: a request that is no upgrade - no `Sec-WebSocket-Key`, or a header line
    /// that fits no buffer.
    NotWebSocket,
    /// At a TLS port: bytes that are not TLS, or a handshake broken by the peer - but not one the
    /// peer ended with an alert.
    NotTls,
    /// At a WebSocket port that serves pages ( `web_socket::Pages` ): a plain request the pages do not
    /// answer - a name that is no page ( 404 ), a broken target ( 400 ), a method other than GET and
    /// HEAD ( 405 ). A browser of the application asks only for what its build put in the folder:
    /// anything else is a scan or an attack. No failure: the answer still goes, only the listener of
    /// the ban hears it.
    NoPage,
}

impl BanReason {
    /// The reason a failure carries, as a failure handler ([`OnFailure`]) is given it: `None` - an
    /// error as any. A failure carries one when the runtime asked for a ban by itself: the server has
    /// a ban ( `ban::Ban` ) with seconds above zero, and a listener of it accepted the connection.
    /// Otherwise its failures are what they always were.
    pub fn of(e: &(dyn std::error::Error + 'static)) -> Option<BanReason> {
        reason_of(e)
    }

    /// What a handshake of TLS that failed says, in the words of the native library: bytes that are
    /// not TLS, or a handshake broken by the peer with no alert of it.
    pub(crate) fn not_tls(why: &str) -> bool {
        why == "not TLS" || why.starts_with("handshake:") && !why.contains("ALERT")
    }
}

/// The failure `e` of a peer that does not speak the protocol of the port, with the reason the
/// runtime asked a ban of it for ([`BanReason`]): the same kind, the same words, and the reason with
/// them ([`reason_of`]).
pub(crate) fn not_protocol(reason: BanReason, e: std::io::Error) -> std::io::Error {
    std::io::Error::new(e.kind(), NotProtocol { reason, why: e.to_string() })
}

/// The reason a failure carries ([`not_protocol`]); `None` - an error as any.
pub(crate) fn reason_of(e: &(dyn std::error::Error + 'static)) -> Option<BanReason> {
    e.downcast_ref::<std::io::Error>()?.get_ref()?.downcast_ref::<NotProtocol>().map(|n| n.reason)
}

/// What a failure of a peer that does not speak the protocol of the port holds: the reason, and the
/// words of the failure.
#[derive(Debug)]
struct NotProtocol {
    reason: BanReason,
    why: String,
}

impl std::fmt::Display for NotProtocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.why) }
}

impl std::error::Error for NotProtocol {}

/// A crash no one handled - an instruction the processor does not have, a wrong address -, in the
/// code of the program or in a library another program put into it ( a VPN, an antivirus ): on
/// Windows the process ends in silence, and a window opened by a double click closes. Caught, it
/// is told: what it was, the module and the offset in it, the calls that led there - to
/// `<program>-crash.log` beside the program, else in %TEMP%, and to the console, which waits for
/// Enter when it is of this program alone. A crash in a layered provider of Winsock ( an LSP ) is
/// said to be one, once the sockets of the runtime have read the catalog ( [`layered_providers`] ):
/// Windows puts it into every program that opens a socket, its own program running or not, so only
/// its removal helps. Set by the first [`super::engine::Engine`]; a program calls it itself to have
/// its start covered too. Elsewhere than on Windows: nothing.
pub fn catch_crashes() {
    #[cfg(windows)]
    {
        static SET: std::sync::Once = std::sync::Once::new();
        SET.call_once(|| unsafe {
            crash::SetUnhandledExceptionFilter(Some(crash::crashed));
        });
    }
}

/// Windows: the files of the layered providers of Winsock ( LSPs ), in small letters - a crash in
/// one of them is told as one. Given by the sockets of the runtime as they read the catalog of
/// Winsock, before their first socket: read at the start, not in a crash; the first given stays. A
/// host with no socket gives none.
#[cfg(windows)]
pub(crate) fn layered_providers(files: Vec<String>) {
    let _ = crash::LSP.set(files);
}

#[cfg(windows)]
mod crash {
    use std::ffi::c_void;
    use std::fmt::Write as _;
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[repr(C)]
    pub struct ExceptionRecord {
        code: u32,
        flags: u32,
        record: *mut ExceptionRecord,
        address: *mut c_void,
        parameters: u32,
        information: [usize; 15],
    }

    #[repr(C)]
    pub struct ExceptionPointers {
        record: *const ExceptionRecord,
        context: *const c_void,
    }

    #[repr(C)]
    struct OsVersion {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        service_pack: [u16; 128],
    }

    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    type Filter = unsafe extern "system" fn(*const ExceptionPointers) -> i32;

    #[link(name = "kernel32")]
    extern "system" {
        pub fn SetUnhandledExceptionFilter(filter: Option<Filter>) -> *mut c_void;
        fn GetModuleHandleExW(flags: u32, name: *const c_void, module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(module: *mut c_void, name: *mut u16, size: u32) -> u32;
        fn RtlCaptureStackBackTrace(skip: u32, count: u32, frames: *mut *mut c_void, hash: *mut u32) -> u16;
        fn GetLocalTime(time: *mut SystemTime);
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn RtlGetVersion(info: *mut OsVersion) -> i32;
    }

    /// The files of the layered providers of Winsock, in small letters ( [`super::layered_providers`] ).
    pub static LSP: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

    /// The first crash is told; a thread that crashes after it waits for the end.
    static TOLD: AtomicBool = AtomicBool::new(false);

    /// What the code of a crash means.
    fn named(code: u32) -> &'static str {
        match code {
            0xC000_001D => "an instruction this processor does not have",
            0xC000_0005 => "a wrong address of memory",
            0xC000_0096 => "a privileged instruction",
            0xC000_00FD => "the stack overflowed",
            0xC000_0094 => "an integer divided by zero",
            0xE06D_7363 => "an exception of C++",
            _ => "",
        }
    }

    /// The module `at` is in, and the offset in it; None - in no module.
    fn module_of(at: *const c_void) -> Option<(String, usize)> {
        let mut module: *mut c_void = std::ptr::null_mut();
        // FROM_ADDRESS | UNCHANGED_REFCOUNT
        if unsafe { GetModuleHandleExW(0x4 | 0x2, at, &mut module) } == 0 {
            return None;
        }
        let mut name = [0u16; 520];
        let n = unsafe { GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) } as usize;
        Some((String::from_utf16_lossy(&name[..n]), at as usize - module as usize))
    }

    pub unsafe extern "system" fn crashed(pointers: *const ExceptionPointers) -> i32 {
        if TOLD.swap(true, Ordering::AcqRel) {
            loop {
                std::thread::park(); // the first one tells, and ends the process
            }
        }
        let record = &*(*pointers).record;
        let at = record.address;
        let (module, offset) = module_of(at).unwrap_or_else(|| (String::from("no module"), at as usize));
        let thread = std::thread::current();
        let thread = thread.name().map(String::from).unwrap_or_else(|| format!("{:?}", thread.id()));
        let mut t = SystemTime::default();
        GetLocalTime(&mut t);
        let mut v = OsVersion { size: std::mem::size_of::<OsVersion>() as u32, major: 0, minor: 0, build: 0, platform: 0, service_pack: [0; 128] };
        RtlGetVersion(&mut v);
        let exe = std::env::current_exe().unwrap_or_default();

        let mut text = String::new();
        let _ = writeln!(text, "{}-{:02}-{:02} {:02}:{:02}:{:02}", t.year, t.month, t.day, t.hour, t.minute, t.second);
        let _ = writeln!(text, "{}, Windows {}.{} build {}", exe.display(), v.major, v.minor, v.build);
        let _ = writeln!(text, "The program crashed: {:#010x} {}, in {module} + {offset:#x}, the thread {thread}", record.code, named(record.code));
        if record.code == 0xC000_0005 && record.parameters >= 2 {
            let how = match record.information[0] {
                0 => "reading",
                1 => "writing",
                _ => "executing",
            };
            let _ = writeln!(text, "  {how} the address {:#x}", record.information[1]);
        }
        // of this program: what lies in its folder; else a layered provider of Winsock, of Windows, or of another program put into it
        let folder = exe.parent().map(|d| d.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let lsp = LSP.get().map(Vec::as_slice).unwrap_or_default();
        let file = module.rsplit('\\').next().unwrap_or(&module).to_ascii_lowercase();
        if lsp.contains(&file) {
            let _ = writeln!(text, "  This library is a layered provider of Winsock ( an LSP ) another program installed: Windows puts it into every");
            let _ = writeln!(text, "  program that uses the network, whether that program runs or not. Turning it off does not help: remove its LSP,");
            let _ = writeln!(text, "  then restart the computer; the program goes on working without it. Astrill VPN: hold Ctrl + click its menu,");
            let _ = writeln!(text, "  Help, LSP Uninstall. No such item: netsh winsock reset, as administrator.");
        } else if folder.is_empty() || !module.to_ascii_lowercase().starts_with(&folder) {
            let _ = writeln!(text, "  This library is not of this program: of Windows, or of another program put into it - a VPN, an antivirus.");
            let _ = writeln!(text, "  If it is not of Windows, turn that program off, a VPN first, and start this one again.");
        }
        // the calls that led there, from the place of the crash on, each as its module and the offset in it
        let mut frames = [std::ptr::null_mut::<c_void>(); 64];
        let n = RtlCaptureStackBackTrace(0, frames.len() as u32, frames.as_mut_ptr(), std::ptr::null_mut()) as usize;
        let from = frames[..n].iter().position(|&f| f == at).unwrap_or(0);
        let _ = writeln!(text, "The calls:");
        for &f in &frames[from..n] {
            match module_of(f) {
                Some((m, o)) => {
                    let _ = writeln!(text, "  {m} + {o:#x}");
                }
                None => {
                    let _ = writeln!(text, "  {f:p}");
                }
            }
        }

        let name = format!("{}-crash.log", exe.file_stem().and_then(|s| s.to_str()).unwrap_or("program"));
        let mut written = None;
        for path in exe.parent().map(|d| d.join(&name)).into_iter().chain([std::env::temp_dir().join(&name)]) {
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                if writeln!(f, "{text}").is_ok() {
                    written = Some(path);
                    break;
                }
            }
        }
        let mut err = std::io::stderr();
        let _ = writeln!(err, "\n ❌ {}", text.lines().nth(2).unwrap_or_default());
        for line in text.lines().skip(3).take_while(|l| l.starts_with("  ")) {
            let _ = writeln!(err, " {line}");
        }
        if let Some(path) = written {
            let _ = writeln!(err, " All of it is in {}", path.display());
        }
        // the console is of this process alone - opened for it by a double click, it closes with it: it stays to be read
        let mut list = [0u32; 2];
        if GetConsoleProcessList(list.as_mut_ptr(), 2) == 1 {
            let _ = writeln!(err, "\n Press Enter to close this window.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        1 // EXCEPTION_EXECUTE_HANDLER: the process ends
    }
}
