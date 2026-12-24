// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Socket options of the TCP streams a client connects and a server accepts: [`SocketOptions`]
//! applies them through `socket2`.
//!
//! The sockets the loops of an engine make themselves ( a listener, a dial ) are made by [`socket`]: on Windows by the maker
//! the functions of the network set before they hand the engine an address ( `sockets`: the base provider of the system, past
//! the layered providers of Winsock ), the core names none; elsewhere, and in a host with no socket, as `socket2` makes them.
//! The sockets of a program are of `sockets`, its names of `names`.

use std::time::Duration;

/// The maker of the sockets on Windows, past the LSPs: a `fn` ( [`Make`] ) set by the functions of the network that make
/// sockets ( [`made_by`] ); null - a host with no socket, or none made yet.
#[cfg(windows)]
static MADE_BY: std::sync::atomic::AtomicPtr<()> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// A maker of sockets: `None` - a socket it does not cover, `socket2` makes that one.
#[cfg(windows)]
pub(crate) type Make = fn(socket2::Domain, socket2::Type) -> Option<std::io::Result<socket2::Socket>>;

/// Windows: [`socket`] makes its sockets by `make` from now on.
#[cfg(windows)]
pub(crate) fn made_by(make: Make) {
    MADE_BY.store(make as *mut (), std::sync::atomic::Ordering::Release);
}

/// A socket of the system: TCP for [`socket2::Type::STREAM`], UDP for [`socket2::Type::DGRAM`]. On Windows - by the maker the
/// functions of the network set ( [`made_by`] ); none set - as `socket2::Socket::new`, as elsewhere.
pub(crate) fn socket(domain: socket2::Domain, ty: socket2::Type) -> std::io::Result<socket2::Socket> {
    #[cfg(windows)]
    {
        let make = MADE_BY.load(std::sync::atomic::Ordering::Acquire);
        if !make.is_null() {
            // SAFETY: `made_by` alone stores here, a `Make`
            let make = unsafe { std::mem::transmute::<*mut (), Make>(make) };
            if let Some(made) = make(domain, ty) {
                return made;
            }
        }
    }
    let protocol = if ty == socket2::Type::DGRAM { socket2::Protocol::UDP } else { socket2::Protocol::TCP };
    socket2::Socket::new(domain, ty, Some(protocol))
}

/// Socket tuning of accepted/connected streams.
#[derive(Debug, Clone, Copy)]
pub struct SocketOptions {
    /// Enables TCP_NODELAY when true. Defaults to true.
    pub no_delay: bool,
    /// `SO_KEEPALIVE`, and the idle time before the first probe (`TCP_KEEPIDLE`); `Duration::ZERO`
    /// - `SO_KEEPALIVE` alone, the system's idle time; `None` - off.
    pub keep_alive: Option<Duration>,
    /// `socket_receive_buffer`; `None` - OS default.
    pub socket_receive_buffer: Option<usize>,
    /// `socket_transmit_buffer`; `None` - OS default.
    pub socket_transmit_buffer: Option<usize>,
}

impl Default for SocketOptions {
    fn default() -> Self {
        Self {
            no_delay: true,
            keep_alive: None,
            socket_receive_buffer: None,
            socket_transmit_buffer: None,
        }
    }
}

impl SocketOptions {
    /// Applies socket options to `stream`. Reports each failed operation through `failed` and
    /// continues applying the remaining options. An unsupported option does not close the stream.
    pub fn apply_mio(&self, stream: &mio::net::TcpStream, failed: impl Fn(&std::io::Error)) {
        let check = |r: std::io::Result<()>| {
            if let Err(e) = r {
                failed(&e);
            }
        };
        check(stream.set_nodelay(self.no_delay));
        let sock = socket2::SockRef::from(stream);
        if let Some(idle) = self.keep_alive {
            check(sock.set_keepalive(true));
            if !idle.is_zero() {
                check(sock.set_tcp_keepalive(&socket2::TcpKeepalive::new().with_time(idle)));
            }
        }
        if let Some(size) = self.socket_receive_buffer {
            check(sock.set_recv_buffer_size(size));
        }
        if let Some(size) = self.socket_transmit_buffer {
            check(sock.set_send_buffer_size(size));
        }
    }

    /// A socket to `addr`, connecting: its buffer sizes are set before the connect - the window
    /// scaling of the handshake is settled by then -, the rest once it is a stream. An option the
    /// system refuses goes to `failed`, the rest are still set.
    pub fn connect_mio(&self, addr: std::net::SocketAddr, failed: impl Fn(&std::io::Error)) -> std::io::Result<mio::net::TcpStream> {
        let check = |r: std::io::Result<()>| {
            if let Err(e) = r {
                failed(&e);
            }
        };
        let sock = socket(socket2::Domain::for_address(addr), socket2::Type::STREAM)?;
        sock.set_nonblocking(true)?;
        if let Some(size) = self.socket_receive_buffer {
            check(sock.set_recv_buffer_size(size));
        }
        if let Some(size) = self.socket_transmit_buffer {
            check(sock.set_send_buffer_size(size));
        }
        // all before the connect: on Windows an option set while a non-blocking connect is under way fails
        // with WSAEINVAL, on a remote host - a loopback connect is over at once and does not show it
        check(sock.set_tcp_nodelay(self.no_delay));
        if let Some(idle) = self.keep_alive {
            check(sock.set_keepalive(true));
            if !idle.is_zero() {
                check(sock.set_tcp_keepalive(&socket2::TcpKeepalive::new().with_time(idle)));
            }
        }
        match sock.connect(&addr.into()) {
            Ok(()) => {}
            Err(e) if in_progress(&e) => {} // on its way
            Err(e) => return Err(e),
        }
        Ok(mio::net::TcpStream::from_std(sock.into()))
    }
}

/// A non-blocking connect under way: `EINPROGRESS` on unix, `WSAEWOULDBLOCK` on Windows
/// (`ErrorKind::InProgress` is not stable).
#[inline]
fn in_progress(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(libc::EINPROGRESS)
    }
    #[cfg(not(unix))]
    {
        e.kind() == std::io::ErrorKind::WouldBlock
    }
}
