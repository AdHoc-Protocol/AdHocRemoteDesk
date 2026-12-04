// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Windows: the catalog of Winsock, and the sockets past its layered providers ( LSPs ) - on the base provider of the system.
//! The catalog is read at the first socket, and again when a socket on its base provider is refused: `netsh winsock reset`
//! while the program runs. Of `sockets` alone: a host with no socket has none of it. The names past the LSPs are of `names`
//! ( `winsock_names.rs` ).

use std::io;
use std::os::windows::io::FromRawSocket;
use std::sync::OnceLock;

use parking_lot::RwLock;

/// An entry of the catalog of Winsock: WSAPROTOCOL_INFOW.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ProtocolInfo {
    service_flags: [u32; 4],
    provider_flags: u32,
    pub(crate) provider_id: [u8; 16],
    catalog_entry_id: u32,
    /// 0 - a layered protocol, 1 - a base one, more - a chain over layered ones
    pub(crate) chain_len: i32,
    chain_entries: [u32; 7],
    /// version, address family, max and min address length, socket type, protocol, max offset, byte order, security
    numbers: [i32; 9],
    message_size: u32,
    provider_reserved: u32,
    protocol: [u16; 256],
}

#[link(name = "ws2_32")]
extern "system" {
    fn WSAStartup(version: u16, data: *mut u8) -> i32;
    fn WSAEnumProtocolsW(protocols: *const i32, buffer: *mut ProtocolInfo, length: *mut u32) -> i32;
    fn WSCGetProviderPath(id: *const [u8; 16], path: *mut u16, length: *mut i32, error: *mut i32) -> i32;
    fn WSASocketW(family: i32, ty: i32, protocol: i32, info: *const ProtocolInfo, group: u32, flags: u32) -> usize;
}

#[cfg(debug_assertions)]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut core::ffi::c_void;
}

const AF_INET: i32 = 2;
const AF_INET6: i32 = 23;
const SOCK_STREAM: i32 = 1;
const SOCK_DGRAM: i32 = 2;
const IPPROTO_TCP: i32 = 6;
const IPPROTO_UDP: i32 = 17;
const WSA_FLAG_OVERLAPPED: u32 = 0x01;
const WSA_FLAG_NO_HANDLE_INHERIT: u32 = 0x80;
const INVALID_SOCKET: usize = usize::MAX;

/// The sockets of the runtime on the base provider from now on: `socket_options::socket` makes them by [`base`]. One atomic
/// store: before each socket, each listener and dial an engine is handed.
#[inline]
pub(crate) fn on() {
    super::super::socket_options::made_by(base);
}

/// The catalog of Winsock, its protocols in its order; empty - Winsock gave none.
pub(crate) fn catalog() -> Vec<ProtocolInfo> {
    static STARTED: OnceLock<bool> = OnceLock::new();
    if !*STARTED.get_or_init(|| {
        let mut data = [0u8; 512]; // WSADATA, with room
        unsafe { WSAStartup(0x0202, data.as_mut_ptr()) == 0 }
    }) {
        return Vec::new();
    }
    unsafe {
        let mut length = 0u32;
        WSAEnumProtocolsW(std::ptr::null(), std::ptr::null_mut(), &mut length); // the size it takes
        let count = length as usize / std::mem::size_of::<ProtocolInfo>() + 1;
        let mut all: Vec<ProtocolInfo> = Vec::with_capacity(count);
        length = (count * std::mem::size_of::<ProtocolInfo>()) as u32;
        let n = WSAEnumProtocolsW(std::ptr::null(), all.as_mut_ptr(), &mut length);
        if n <= 0 {
            return Vec::new();
        }
        all.set_len(n as usize);
        all
    }
}

/// The files of the layered providers of `catalog`, in small letters, each once.
pub(crate) fn layered(catalog: &[ProtocolInfo]) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for p in catalog.iter().filter(|p| p.chain_len != 1) {
        let mut path = [0u16; 520];
        let mut len = path.len() as i32;
        let mut error = 0i32;
        if unsafe { WSCGetProviderPath(&p.provider_id, path.as_mut_ptr(), &mut len, &mut error) } != 0 {
            continue;
        }
        let path = String::from_utf16_lossy(&path[..path.iter().position(|&c| c == 0).unwrap_or(path.len())]);
        let file = path.rsplit(['\\', '/']).next().unwrap_or(&path).to_ascii_lowercase();
        if !file.is_empty() && !files.contains(&file) {
            files.push(file);
        }
    }
    files
}

/// The base protocols of the catalog: TCP over IPv4 and IPv6, then UDP over IPv4 and IPv6 - each the first of the catalog,
/// as the system takes it with no LSP.
struct Base {
    protocols: [Option<ProtocolInfo>; 4],
    /// the files of the LSPs, as `GetModuleHandleW` takes them: to tell one put into the process past the runtime
    #[cfg(debug_assertions)]
    files: Vec<Vec<u16>>,
}

/// `None` - Winsock gave no catalog: sockets as `socket2` makes them.
static BASE: OnceLock<RwLock<Option<Box<Base>>>> = OnceLock::new();

fn read() -> Option<Box<Base>> {
    let all = catalog();
    if all.is_empty() {
        return None;
    }
    let lsp = layered(&all);
    #[cfg(debug_assertions)]
    let files = lsp.iter().map(|f| f.encode_utf16().chain(Some(0)).collect()).collect();
    super::super::failure::layered_providers(lsp); // a crash in one of them is told as one: the first read, before the first socket
    let mut protocols = [None; 4];
    for p in all.iter().filter(|p| p.chain_len == 1) {
        let i = match (p.numbers[1], p.numbers[4], p.numbers[5]) {
            (AF_INET, SOCK_STREAM, IPPROTO_TCP) => 0,
            (AF_INET6, SOCK_STREAM, IPPROTO_TCP) => 1,
            (AF_INET, SOCK_DGRAM, IPPROTO_UDP) => 2,
            (AF_INET6, SOCK_DGRAM, IPPROTO_UDP) => 3,
            _ => continue,
        };
        if protocols[i].is_none() {
            protocols[i] = Some(*p);
        }
    }
    Some(Box::new(Base {
        protocols,
        #[cfg(debug_assertions)]
        files,
    }))
}

fn base_state() -> &'static RwLock<Option<Box<Base>>> {
    BASE.get_or_init(|| RwLock::new(read()))
}

/// A socket on the base provider of `domain` and `ty`, past the LSPs - with an LSP in the catalog or none, and one put in
/// later; `None` - Winsock gave no catalog, or a socket the base protocols do not cover: as usual.
pub(crate) fn base(domain: socket2::Domain, ty: socket2::Type) -> Option<io::Result<socket2::Socket>> {
    let family = i32::from(domain);
    let i = match (family, i32::from(ty)) {
        (AF_INET, SOCK_STREAM) => 0,
        (AF_INET6, SOCK_STREAM) => 1,
        (AF_INET, SOCK_DGRAM) => 2,
        (AF_INET6, SOCK_DGRAM) => 3,
        _ => return None,
    };
    let state = base_state();
    let mut refused = None;
    for again in [false, true] {
        if again {
            *state.write() = read(); // the catalog changed under the program, maybe
        }
        let made = {
            let guard = state.read();
            let base = guard.as_ref()?;
            let info = base.protocols[i].as_ref()?;
            let made = unsafe { WSASocketW(info.numbers[1], info.numbers[4], info.numbers[5], info, 0, WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT) };
            #[cfg(debug_assertions)]
            watch(&base.files);
            made
        };
        if made != INVALID_SOCKET {
            return Some(Ok(unsafe { socket2::Socket::from_raw_socket(made as _) }));
        }
        refused = Some(io::Error::last_os_error());
    }
    refused.map(Err)
}

/// In a debug build: says, once, that an LSP is in the process already - a socket or a name past the runtime put it
/// there, and it may crash the process.
#[cfg(debug_assertions)]
fn watch(files: &[Vec<u16>]) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static TOLD: AtomicBool = AtomicBool::new(false);
    if TOLD.load(Ordering::Relaxed) {
        return;
    }
    if let Some(file) = files.iter().find(|f| !unsafe { GetModuleHandleW(f.as_ptr()) }.is_null()) {
        if !TOLD.swap(true, Ordering::Relaxed) {
            let file = String::from_utf16_lossy(&file[..file.len() - 1]);
            eprintln!(
                "{file}, a layered provider of Winsock ( an LSP ), is in this process: a socket or a name was taken past \
                 lib::network::sockets ( socket, udp, dial ) and lib::network::names ( resolve ). It may crash the process."
            );
        }
    }
}
