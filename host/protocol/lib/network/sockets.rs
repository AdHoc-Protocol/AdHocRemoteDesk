// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! The sockets of the runtime and of a program: every socket is made by [`socket`] ( [`udp`], [`dial`] ), and the loops of an
//! engine make theirs ( a listener, a dial ) once the function of the network that hands them the address turned the sockets
//! [`on`]. On Windows they keep the library of a layered provider of Winsock ( an LSP: of a VPN, a proxy ) out of the process:
//! once it is there it can crash the process - Astrill VPN ( `ASProxy64.dll` ) does, on the first socket the loop waits on,
//! whatever provider that socket is of. A socket is always made on the base provider of the system, past every LSP, one put in
//! while the program runs too ( `winsock` ). A program that opens sockets of its own takes them here too: one socket past them
//! puts the library into the process. The names are turned into addresses past the LSPs by `names`. A host with no socket
//! has none of it.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

/// The sockets the loops of an engine make ( `socket_options::socket` ) on the base provider of Windows from now on: a function
/// of the network calls it before it hands the engine an address to listen on or to dial. Elsewhere nothing.
#[inline]
pub(crate) fn on() {
    #[cfg(windows)]
    winsock::on();
}

/// A socket of the system: TCP for [`socket2::Type::STREAM`], UDP for [`socket2::Type::DGRAM`]. On Windows - on the base
/// provider of the system, past the LSPs: the provider the system takes with no LSP; elsewhere as `socket2::Socket::new`.
pub fn socket(domain: socket2::Domain, ty: socket2::Type) -> io::Result<socket2::Socket> {
    on();
    super::socket_options::socket(domain, ty)
}

/// A UDP socket bound to `at`, blocking: `std::net::UdpSocket::bind` by [`socket`].
pub fn udp(at: SocketAddr) -> io::Result<std::net::UdpSocket> {
    let s = socket(socket2::Domain::for_address(at), socket2::Type::DGRAM)?;
    s.bind(&at.into())?;
    Ok(s.into())
}

/// A TCP stream to `to`, connected in `timeout`, blocking: `std::net::TcpStream::connect_timeout` by [`socket`] - but not on
/// Windows, see [`connect`].
pub fn dial(to: SocketAddr, timeout: Duration) -> io::Result<std::net::TcpStream> {
    let s = socket(socket2::Domain::for_address(to), socket2::Type::STREAM)?;
    Ok(connect(s, to, timeout)?.into())
}

/// `s` connected to `to` in `timeout`; the socket stays blocking.
///
/// Elsewhere it is `connect_timeout`: the socket is made non-blocking, the connect is started, and the socket is made blocking again.
///
/// Not on Windows. `connect_timeout` of `socket2` and of `std` make the socket blocking again at once after the non-blocking
/// `connect`, while the connect is still under way ( a loopback connect too: its answer comes a moment later ). A connection made
/// so loses its end now and then: what the peer sent arrives whole, `shutdown(Write)` returns `Ok`, and the FIN never comes to
/// the peer, so that its `read` waits until Windows gives the connection up - `WSAETIMEDOUT` ( 10060 ) after 120 seconds. Seen with
/// a relay of two threads that joins two connections, when the processor is busy: in runs of 100 on 8 threads at once, 5 to 8 of
/// the 8 lost an end, and none did in 800 runs with a plain blocking `connect`. The reason is the one `socket_options` names for
/// the options: on Windows nothing is to touch a socket while its non-blocking connect is under way.
///
/// So the connect is blocking, on a thread of its own, and the caller waits `timeout` for it: the socket is never changed. A
/// connect that takes longer is let go: its thread ends with the timeout of the system, and the socket is closed with it.
#[cfg(windows)]
fn connect(s: socket2::Socket, to: SocketAddr, timeout: Duration) -> io::Result<socket2::Socket> {
    let (told, answer) = std::sync::mpsc::channel();
    std::thread::Builder::new().name("dial".into()).spawn(move || {
        let made = s.connect(&to.into());
        // nobody waits any more: the socket goes with the failed send
        let _ = told.send((s, made));
    })?;
    match answer.recv_timeout(timeout) {
        Ok((s, made)) => made.map(|()| s),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(io::Error::new(io::ErrorKind::TimedOut, format!("no answer from {to} in {timeout:?}"))),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(io::Error::other(format!("the connect to {to} ended with no answer"))),
    }
}

#[cfg(not(windows))]
fn connect(s: socket2::Socket, to: SocketAddr, timeout: Duration) -> io::Result<socket2::Socket> {
    s.connect_timeout(&to.into(), timeout)?;
    Ok(s)
}

#[cfg(windows)]
#[path = "winsock.rs"]
pub(crate) mod winsock;
