// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Windows: a name past the layered providers of Winsock ( LSPs ) - `getaddrinfo` puts the library of one into the process.
//! The catalog of Winsock ( `sockets::winsock` ) is read at each name: an LSP put in while the program runs is seen. Only a host that
//! turns names into addresses ( `names::resolve` ) has it.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// A record of an answer of `DnsQuery_W`: DNS_RECORDW, its data from `data` on.
#[repr(C)]
struct DnsRecord {
    next: *mut DnsRecord,
    name: *const u16,
    ty: u16,
    data_length: u16,
    flags: u32,
    ttl: u32,
    reserved: u32,
    data: [u8; 16],
}

#[link(name = "dnsapi")]
extern "system" {
    fn DnsQuery_W(name: *const u16, ty: u16, options: u32, extra: *mut u8, records: *mut *mut DnsRecord, reserved: *mut u8) -> i32;
    fn DnsFree(data: *mut DnsRecord, kind: u32);
}

const DNS_TYPE_A: u16 = 1;
const DNS_TYPE_AAAA: u16 = 28;
const DNS_FREE_RECORD_LIST: u32 = 1;
/// `DnsQuery_W`: no such name ( DNS_ERROR_RCODE_NAME_ERROR ), no record of the type ( DNS_INFO_NO_RECORDS )
const NO_NAME: i32 = 9003;
const NO_RECORDS: i32 = 9501;

/// Asked of the DNS Client service: `None` - no LSP in the catalog, `getaddrinfo` is the one to ask. The catalog is read
/// at each name: an LSP put in while the program runs is seen.
pub(crate) fn resolve(host: &str, port: u16) -> Option<io::Result<Vec<SocketAddr>>> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Some(Ok(vec![SocketAddr::new(ip, port)]));
    }
    if super::super::sockets::winsock::catalog().iter().all(|p| p.chain_len == 1) {
        return None;
    }
    let name = host.strip_suffix('.').unwrap_or(host);
    if name.eq_ignore_ascii_case("localhost") || name.len() > 10 && name[name.len() - 10..].eq_ignore_ascii_case(".localhost") {
        // `DnsQuery_W` puts the LSP into the process for it
        return Some(Ok(vec![SocketAddr::new(Ipv6Addr::LOCALHOST.into(), port), SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port)]));
    }
    let wide: Vec<u16> = host.encode_utf16().chain(Some(0)).collect();
    let mut found = Vec::new();
    let mut failed = 0;
    for ty in [DNS_TYPE_AAAA, DNS_TYPE_A] {
        let mut records: *mut DnsRecord = std::ptr::null_mut();
        let status = unsafe { DnsQuery_W(wide.as_ptr(), ty, 0, std::ptr::null_mut(), &mut records, std::ptr::null_mut()) };
        let mut r = records;
        while !r.is_null() {
            let record = unsafe { &*r };
            match record.ty {
                DNS_TYPE_A if ty == DNS_TYPE_A => {
                    let d = &record.data;
                    found.push(SocketAddr::new(Ipv4Addr::new(d[0], d[1], d[2], d[3]).into(), port));
                }
                DNS_TYPE_AAAA if ty == DNS_TYPE_AAAA => found.push(SocketAddr::new(Ipv6Addr::from(record.data).into(), port)),
                _ => {} // a CNAME on the way
            }
            r = record.next;
        }
        if !records.is_null() {
            unsafe { DnsFree(records, DNS_FREE_RECORD_LIST) };
        }
        if status != 0 && status != NO_NAME && status != NO_RECORDS {
            failed = status;
        }
    }
    Some(if !found.is_empty() {
        Ok(found)
    } else if failed != 0 {
        Err(io::Error::other(format!("no address for {host}: the DNS Client service of Windows answered {failed}")))
    } else {
        Err(io::Error::new(io::ErrorKind::NotFound, format!("no address for {host}")))
    })
}
