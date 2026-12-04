// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! The addresses of a name: every name of the runtime ( the host of a WebSocket URL, an AdHoc Relay ) is turned into addresses
//! by [`resolve`]. On Windows it keeps the library of a layered provider of Winsock ( an LSP ) out of the process, as the sockets
//! of `sockets` do: `getaddrinfo` puts it in, and once it is there it can crash the process. A program that asks for
//! names of its own takes them here too. A host that dials and listens by addresses alone has none of it.

use std::io;
use std::net::SocketAddr;

/// The addresses of `host` ( a name or an IP ) at `port`, in the order the system gives them; an error - none. As
/// `ToSocketAddrs`, but on Windows with an LSP in the catalog at the moment of the call: an IP and `localhost` are not asked of
/// anybody, a name is asked of the DNS Client service of Windows ( `DnsQuery_W`: the hosts file and the DNS of the system ) -
/// `getaddrinfo` puts the library of the LSP into the process.
pub fn resolve(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    #[cfg(windows)]
    if let Some(found) = winsock_names::resolve(host, port) {
        return found;
    }
    use std::net::ToSocketAddrs;
    Ok((host, port).to_socket_addrs()?.collect())
}

/// The addresses of `host`, never none: IPv4 first, so `localhost` reaches an IPv4-only listener
/// even when DNS lists IPv6 first; each family in the order DNS gave.
pub(crate) fn addresses(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    let mut all: Vec<SocketAddr> = resolve(host, port)?;
    if all.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("no address for {host}")));
    }
    all.sort_by_key(|a| !a.is_ipv4()); // stable
    Ok(all)
}

#[cfg(windows)]
#[path = "winsock_names.rs"]
mod winsock_names;
