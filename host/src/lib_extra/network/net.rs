// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

use std::io;
use std::net::{SocketAddr, ToSocketAddrs};
use std::time::Duration;

/// A socket of the runtime ( `sockets` ): on the base provider of Windows, as the functions of the network make theirs.
pub(crate) use crate::lib::network::sockets::socket;
use crate::lib::network::sockets::{dial, udp};

fn first(at: impl ToSocketAddrs) -> io::Result<SocketAddr> {
    at.to_socket_addrs()?.next().ok_or_else(|| io::Error::other("no address"))
}

pub(crate) struct TcpStream;

impl TcpStream {
    /// Blocking, as `std::net::TcpStream::connect`: a peer that takes the stream in and closes it at once is no failure
    /// of the connect - `connect_timeout` sees it as one.
    pub(crate) fn connect(to: impl ToSocketAddrs) -> io::Result<std::net::TcpStream> {
        let to = first(to)?;
        let s = socket(socket2::Domain::for_address(to), socket2::Type::STREAM)?;
        s.connect(&to.into())?;
        Ok(s.into())
    }

    pub(crate) fn connect_timeout(to: &SocketAddr, timeout: Duration) -> io::Result<std::net::TcpStream> {
        dial(*to, timeout)
    }
}

pub(crate) struct TcpListener;

impl TcpListener {
    pub(crate) fn bind(at: impl ToSocketAddrs) -> io::Result<std::net::TcpListener> {
        let at = first(at)?;
        let s = socket(socket2::Domain::for_address(at), socket2::Type::STREAM)?;
        s.bind(&at.into())?;
        s.listen(128)?;
        Ok(s.into())
    }
}

pub(crate) struct UdpSocket;

impl UdpSocket {
    pub(crate) fn bind(at: impl ToSocketAddrs) -> io::Result<std::net::UdpSocket> {
        udp(first(at)?)
    }
}
