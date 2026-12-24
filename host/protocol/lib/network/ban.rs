// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! [`Ban`] is the setting of a server whose connections can have their peers banned for a time by
//! the router: by the program, for any reason of its own, and by the runtime for a peer that does
//! not speak the protocol of the port ([`BanReason`]). The server itself bans nobody. A server takes
//! it with [`Builder::ban`](super::TCP::server::Builder::ban), defined here: the core keeps only a
//! slot of it ( `external_connection::Bans` ), a server with no ban has none of this.

use std::net::SocketAddr;
use std::sync::Arc;

pub use super::failure::BanReason;
use super::TCP::external_connection::{Bans, ExternalConnection};

/// What the listener of a ban hears: the connection the runtime asked a ban of by itself, and why.
pub type Told = Arc<dyn Fn(&super::TCP::ExternalConnection, BanReason) + Send + Sync>;

/// The protocol of a connection in the word to the router: TCP.
pub(crate) const PROTOCOL_TCP: u8 = 6;

/// The setting `ban` of a server that accepts TCP connections
/// ([`Builder::ban`](super::TCP::server::Builder::ban)): banning the peer of a connection for a
/// time, which the router does. With it set, `ban( seconds )` of a connection a listener of the
/// server accepted ([`External::ban`](crate::lib::adhoc::connection::external::External::ban))
/// names the connection to the router - one datagram of integers, every one the high byte first:
/// `token 16 | own address 16 | peer address 16 | own port 2 | peer port 2 | seconds 2 |
/// protocol 1`, an IPv4 address as the IPv4-mapped one -, the router finds whose connection it is
/// and drops what comes from that address next, on every port, for the time asked, then forgets it
/// ( `adhoc-ban.sh` beside this file puts its listener on the router ). The program asks so for any
/// reason of its own; with [`seconds`](Self::seconds) above zero the runtime asks by itself for a
/// peer that does not speak the protocol of the port ([`BanReason`]). Nothing is kept here: no
/// addresses, and nobody is refused at the accept. The datagram is never waited for and the answer
/// of the router is not read.
pub struct Ban {
    /// The listener of the router: its address and its UDP port.
    pub router: SocketAddr,
    /// The 16 bytes both sides were given.
    pub token: [u8; 16],
    /// For the bans the runtime asks for by itself, in seconds - the router takes no more than an
    /// hour; 0, the default: it asks for none.
    pub seconds: u16,
    /// Hears the connection the runtime asked a ban of by itself, and the reason.
    told: Option<Told>,
    /// What the datagrams leave from: opened by the first one, never read.
    socket: std::sync::OnceLock<std::net::UdpSocket>,
}

impl Ban {
    pub fn new<A: Into<SocketAddr>>(router: A, token: [u8; 16]) -> Self {
        Self { router: router.into(), token, seconds: 0, told: None, socket: std::sync::OnceLock::new() }
    }

    /// For how long the runtime asks for a ban by itself, of a peer that does not speak the
    /// protocol of the port ([`BanReason`]). Default 0: it asks for none, the program alone does.
    pub fn seconds(mut self, seconds: u16) -> Self {
        self.seconds = seconds;
        self
    }

    /// The listener of the ban: it hears, on the thread of the connection, each connection the
    /// runtime asked a ban of by itself, and the reason - for a log. What the program asks it does
    /// not hear: the program knows it.
    pub fn told(mut self, f: impl Fn(&super::TCP::ExternalConnection, BanReason) + Send + Sync + 'static) -> Self {
        self.told = Some(Arc::new(f));
        self
    }

    /// The word to the router: the connection of these four values - each address an integer, an
    /// IPv4 one as the IPv4-mapped - is to have its peer banned for `seconds`. One datagram, not
    /// waited for: `true` - it was sent; a send that fails is dropped in silence.
    pub(crate) fn send(&self, own: u128, peer: u128, own_port: u16, peer_port: u16, seconds: u16, protocol: u8) -> bool {
        let mut word = [0u8; 55];
        word[..16].copy_from_slice(&self.token);
        word[16..32].copy_from_slice(&own.to_be_bytes());
        word[32..48].copy_from_slice(&peer.to_be_bytes());
        word[48..50].copy_from_slice(&own_port.to_be_bytes());
        word[50..52].copy_from_slice(&peer_port.to_be_bytes());
        word[52..54].copy_from_slice(&seconds.to_be_bytes());
        word[54] = protocol;
        self.socket().is_some_and(|socket| socket.send_to(&word, self.router).is_ok())
    }

    /// The socket of the datagrams, non-blocking; `None` - the system gave none: the next call asks
    /// again.
    fn socket(&self) -> Option<&std::net::UdpSocket> {
        if let Some(socket) = self.socket.get() {
            return Some(socket);
        }
        let any: SocketAddr = if self.router.is_ipv4() { (std::net::Ipv4Addr::UNSPECIFIED, 0).into() } else { (std::net::Ipv6Addr::UNSPECIFIED, 0).into() };
        let socket = super::sockets::udp(any).ok()?;
        socket.set_nonblocking(true).ok()?;
        Some(self.socket.get_or_init(|| socket))
    }
}

/// What a connection a listener of the server accepted asks of the ban: the slot the core keeps.
impl Bans for Ban {
    #[inline]
    fn seconds(&self) -> u16 {
        self.seconds
    }

    fn send(&self, own: u128, peer: u128, own_port: u16, peer_port: u16, seconds: u16) -> bool {
        Ban::send(self, own, peer, own_port, peer_port, seconds, PROTOCOL_TCP)
    }

    fn tell(&self, ext: &ExternalConnection, reason: BanReason) {
        if let Some(told) = &self.told {
            told(ext, reason);
        }
    }
}

impl super::TCP::server::Builder {
    /// The peers of the connections the listeners of this server accept can be banned for a time by
    /// the router ([`Ban`], `BAN.md`): `ban( seconds )` of a connection
    /// ([`ExternalConnection::ban`]) names the connection to the router, for any reason of the
    /// program; with the seconds of `ban` above zero the runtime asks so by itself for a peer that
    /// does not speak the protocol of the port, before the protocol began ([`BanReason`]). The
    /// server bans nobody itself. Default: no ban - nothing is asked, and nothing is done for it.
    pub fn ban(mut self, ban: Ban) -> Self {
        self.ban = Some(Arc::new(ban));
        self
    }
}
