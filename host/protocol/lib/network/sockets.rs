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

/// A TCP stream to `to`, connected in `timeout`, blocking: `std::net::TcpStream::connect_timeout` by [`socket`].
pub fn dial(to: SocketAddr, timeout: Duration) -> io::Result<std::net::TcpStream> {
    let s = socket(socket2::Domain::for_address(to), socket2::Type::STREAM)?;
    s.connect_timeout(&to.into(), timeout)?;
    Ok(s.into())
}

#[cfg(windows)]
#[path = "winsock.rs"]
pub(crate) mod winsock;
