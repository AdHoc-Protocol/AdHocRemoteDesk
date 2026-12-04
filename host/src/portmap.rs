// Way 4, one line: the router of the remote computer is asked to open a port of its own to the program - the way ② a person sets
// up by hand, done by the program. Three protocols, the first that works: PCP ( RFC 6887 ) and NAT-PMP ( RFC 6886 ), one datagram
// each to port 5351 of the gateway, and UPnP IGD, the one most home routers speak: a search by SSDP, the description of the
// router over HTTP, SOAP to its service WANIPConnection or WANPPPConnection. All of it on the sockets of the runtime.
//
// The port is opened for an hour and renewed every half of it: a program that stops without a word loses it within the hour. On
// Ctrl+C, or its window closed, the program closes it at once - also on a router that keeps ports forever.
//
// A port opened on a router that has no public address of its own - behind the NAT of the provider ( CGNAT ), or behind a second
// router - leads nowhere: then it is closed again, and the two lines of the exchange stay the way.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

// every socket through the runtime: one socket past it puts an LSP of Winsock into the process ( sockets )
use crate::lib::network::sockets;

/// The port of PCP and NAT-PMP on the gateway.
const PORT: u16 = 5351;
/// How long the router keeps the port, asked: renewed every half of it.
const LEASE: u32 = 3600;
/// How long PCP and NAT-PMP have to answer: a gateway that runs neither mostly says so at once ( an ICMP of a closed port ).
const ANSWERING: Duration = Duration::from_millis(1500);
/// How long the router has to answer the search of UPnP.
const SEARCHING: Duration = Duration::from_secs(2);
/// How long the router has to answer one request of HTTP: its description, an action of SOAP.
const ASKING: Duration = Duration::from_secs(3);
/// Where the search of UPnP goes: the group of SSDP.
const SSDP: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::new(239, 255, 255, 250), 1900));
/// What the router shows of the port, in its list of UPnP.
const NAME: &str = "AdHoc RemoteDesk";

/// How the port was opened.
pub enum How {
    Pcp { gateway: SocketAddr, nonce: [u8; 12] },
    NatPmp { gateway: SocketAddr },
    Upnp(Igd),
}

impl How {
    /// Its name: the tests tell by it which protocol opened the port.
    #[cfg(test)]
    pub fn name(&self) -> &'static str {
        match self {
            How::Pcp { .. } => "PCP",
            How::NatPmp { .. } => "NAT-PMP",
            How::Upnp(_) => "UPnP",
        }
    }
}

/// A port of the router opened to this computer.
pub struct Opened {
    pub how:      How,
    /// Where the router passes the connections: this computer, the port of the program.
    pub internal: SocketAddrV4,
    /// Where the internet reaches it.
    pub external: SocketAddrV4,
    /// How long the router keeps it, as it said; 0 - for good.
    pub lifetime: u32,
}

/// Why no port was opened.
pub enum Refused {
    /// No router answered: none of the three protocols, or each said no.
    NoRouter,
    /// A port was opened, and closed again: the address of the router is not public, a NAT of the provider before it.
    NotPublic,
}

/// Asks the router of this computer to open a port to `port` of it, the same port outside if it can.
pub fn open(port: u16) -> Result<Opened, Refused> {
    // the search of UPnP takes longest: it runs while PCP and NAT-PMP are asked
    let searching = thread::spawn(|| Igd::search(SSDP, SEARCHING));
    let gateway = netdev::get_default_gateway().ok().and_then(|g| g.ipv4.first().copied());
    let opened =
        gateway.and_then(|g| by_pcp_or_nat_pmp(SocketAddr::from((g, PORT)), port)).or_else(|| by_upnp(searching.join().ok()??, port));
    match opened {
        None => Err(Refused::NoRouter),
        Some(o) if public(*o.external.ip()) => Ok(o),
        Some(o) => {
            o.close();
            Err(Refused::NotPublic)
        }
    }
}

/// Whether `ip` is reached from the internet: not of a home network, not of the NAT of a provider ( 100.64.0.0/10 ).
pub fn public(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a >= 240
        || (a == 100 && b & 0xC0 == 64)
        || a == 0)
}

impl Opened {
    /// Asks for the port again, for another lifetime: the address outside, as the router says it now.
    pub fn renew(&mut self) -> io::Result<SocketAddrV4> {
        let (external, lifetime) = match &self.how {
            How::Pcp { gateway, nonce } => pcp(*gateway, self.internal, self.external.port(), LEASE, nonce)?,
            How::NatPmp { gateway } => nat_pmp(*gateway, self.internal.port(), self.external.port(), LEASE)?,
            How::Upnp(g) => {
                let lifetime = if self.lifetime == 0 { 0 } else { LEASE };
                g.add_port(self.external.port(), self.internal, lifetime)?;
                (self.external, lifetime)
            }
        };
        self.external = external;
        self.lifetime = lifetime;
        Ok(external)
    }

    /// Closes the port: best effort, the router may be gone.
    pub fn close(&self) {
        let _ = match &self.how {
            How::Pcp { gateway, nonce } => pcp(*gateway, self.internal, 0, 0, nonce).map(drop),
            How::NatPmp { gateway } => nat_pmp(*gateway, self.internal.port(), 0, 0).map(drop),
            How::Upnp(g) => g.remove_port(self.external.port()),
        };
    }

    /// Keeps the port while the program runs: renews it every half of its lifetime, calls `moved` with a new address outside,
    /// and closes it when the program is closed.
    pub fn keep(self, moved: impl Fn(SocketAddrV4) + Send + 'static) {
        let lifetime = self.lifetime;
        let opened = Arc::new(Mutex::new(Some(self)));
        let closing = opened.clone();
        let _ = ctrlc::set_handler(move || {
            if let Some(o) = closing.lock().take() {
                o.close();
            }
            std::process::exit(0);
        });
        if lifetime == 0 {
            return; // for good: nothing to renew
        }
        let _ = thread::Builder::new().name("port of the router".into()).spawn(move || {
            let mut wait = Duration::from_secs(u64::from(lifetime / 2).max(60));
            loop {
                thread::sleep(wait);
                let mut held = opened.lock();
                let Some(o) = held.as_mut() else { return };
                let before = o.external;
                match o.renew() {
                    Ok(now) => {
                        wait = Duration::from_secs(u64::from(o.lifetime / 2).max(60));
                        if now != before {
                            moved(now);
                        }
                    }
                    Err(_) => wait = Duration::from_secs(60), // the router is away a moment: again soon, the port lives on meanwhile
                }
            }
        });
    }
}

// ── PCP and NAT-PMP ──

/// PCP first; a gateway that answers in the version of NAT-PMP speaks NAT-PMP. One that answers nothing speaks neither.
fn by_pcp_or_nat_pmp(gateway: SocketAddr, port: u16) -> Option<Opened> {
    let here = toward(gateway)?;
    let internal = SocketAddrV4::new(here, port);
    let mut nonce = [0u8; 12];
    getrandom::fill(&mut nonce).ok()?;
    match pcp(gateway, internal, port, LEASE, &nonce) {
        Ok((external, lifetime)) => Some(Opened { how: How::Pcp { gateway, nonce }, internal, external, lifetime }),
        Err(e) if e.kind() == io::ErrorKind::Unsupported => {
            let (external, lifetime) = nat_pmp(gateway, port, port, LEASE).ok()?;
            Some(Opened { how: How::NatPmp { gateway }, internal, external, lifetime })
        }
        Err(_) => None,
    }
}

/// The address of this computer toward `to`: the one its packets go out from.
fn toward(to: SocketAddr) -> Option<Ipv4Addr> {
    let udp = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).ok()?;
    udp.connect(to).ok()?;
    match udp.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() => Some(ip),
        _ => None,
    }
}

/// Sends `request` to `gateway` - again after 250 and 750 ms - and gives the first answer `fits`, within `ANSWERING`.
fn exchange(gateway: SocketAddr, request: &[u8], fits: impl Fn(&[u8]) -> bool) -> io::Result<Vec<u8>> {
    let udp = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into())?;
    udp.connect(gateway)?;
    let started = Instant::now();
    let mut resend = [Duration::ZERO, Duration::from_millis(250), Duration::from_millis(750)].into_iter().peekable();
    let mut b = [0u8; 1100];
    while started.elapsed() < ANSWERING {
        if resend.next_if(|at| started.elapsed() >= *at).is_some() {
            udp.send(request)?;
        }
        udp.set_read_timeout(Some(Duration::from_millis(50)))?;
        match udp.recv(&mut b) {
            Ok(n) if fits(&b[..n]) => return Ok(b[..n].to_vec()),
            Ok(_) => {}
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(e), // ConnectionReset, ConnectionRefused: nothing at that port
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}

/// A MAP of PCP for TCP: `internal` to `external` outside ( 0 - any ), for `lifetime` seconds ( 0 - closes it ). The address and
/// port outside, and the lifetime the gateway gave; `Unsupported` - the gateway speaks NAT-PMP.
fn pcp(gateway: SocketAddr, internal: SocketAddrV4, external: u16, lifetime: u32, nonce: &[u8; 12]) -> io::Result<(SocketAddrV4, u32)> {
    let mut r = [0u8; 60];
    r[0] = 2; // the version
    r[1] = 1; // MAP, a request
    r[4..8].copy_from_slice(&lifetime.to_be_bytes());
    r[18..20].copy_from_slice(&[0xFF, 0xFF]); // the address of the client, IPv4 in IPv6
    r[20..24].copy_from_slice(&internal.ip().octets());
    r[24..36].copy_from_slice(nonce);
    r[36] = 6; // TCP
    r[40..42].copy_from_slice(&internal.port().to_be_bytes());
    r[42..44].copy_from_slice(&external.to_be_bytes());
    r[54..56].copy_from_slice(&[0xFF, 0xFF]); // the address outside: any IPv4
    let a = exchange(gateway, &r, |a| a.len() >= 2 && (a[0] == 0 || (a.len() >= 60 && a[0] == 2 && a[1] == 0x81 && a[24..36] == *nonce)))?;
    if a[0] == 0 {
        return Err(io::ErrorKind::Unsupported.into()); // the version of NAT-PMP: it speaks that one
    }
    if a[3] != 0 {
        return Err(io::Error::other(format!("PCP: result {}", a[3])));
    }
    let lifetime = u32::from_be_bytes([a[4], a[5], a[6], a[7]]);
    let port = u16::from_be_bytes([a[42], a[43]]);
    Ok((SocketAddrV4::new(Ipv4Addr::new(a[56], a[57], a[58], a[59]), port), lifetime))
}

/// A mapping of NAT-PMP for TCP, as of `pcp`, then the address of the gateway outside - NAT-PMP gives it apart.
fn nat_pmp(gateway: SocketAddr, internal: u16, external: u16, lifetime: u32) -> io::Result<(SocketAddrV4, u32)> {
    let mut r = [0u8; 12];
    r[1] = 2; // map TCP
    r[4..6].copy_from_slice(&internal.to_be_bytes());
    r[6..8].copy_from_slice(&external.to_be_bytes());
    r[8..12].copy_from_slice(&lifetime.to_be_bytes());
    let a = exchange(gateway, &r, |a| a.len() >= 16 && a[0] == 0 && a[1] == 130 && a[8..10] == internal.to_be_bytes())?;
    if a[2..4] != [0, 0] {
        return Err(io::Error::other(format!("NAT-PMP: result {}", u16::from_be_bytes([a[2], a[3]]))));
    }
    let port = u16::from_be_bytes([a[10], a[11]]);
    let given = u32::from_be_bytes([a[12], a[13], a[14], a[15]]);
    if lifetime == 0 {
        return Ok((SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port), 0));
    }
    let b = exchange(gateway, &[0, 0], |b| b.len() >= 12 && b[0] == 0 && b[1] == 128)?;
    if b[2..4] != [0, 0] {
        return Err(io::Error::other(format!("NAT-PMP: result {}", u16::from_be_bytes([b[2], b[3]]))));
    }
    Ok((SocketAddrV4::new(Ipv4Addr::new(b[8], b[9], b[10], b[11]), port), given))
}

// ── UPnP ──

/// The router `gateway`, found by SSDP: the same port outside, else any; for an hour, or for good where it keeps ports only so.
fn by_upnp(gateway: Igd, port: u16) -> Option<Opened> {
    let internal = SocketAddrV4::new(toward(SocketAddr::V4(gateway.at))?, port);
    let outside = gateway.external_ip().ok()?;
    let mut lifetime = LEASE;
    let external = match gateway.add_port(port, internal, lifetime) {
        Ok(()) => port,
        Err(e) if Igd::fault(&e) == Some(ONLY_PERMANENT) => {
            lifetime = 0;
            gateway.add_port(port, internal, 0).ok()?;
            port
        }
        Err(_) => gateway.add_any_port(internal, lifetime).ok()?, // the port is taken outside
    };
    Some(Opened { how: How::Upnp(gateway), internal, external: SocketAddrV4::new(outside, external), lifetime })
}

/// The fault of SOAP of a router that keeps ports only for good ( OnlyPermanentLeasesSupported ).
const ONLY_PERMANENT: u16 = 725;
/// The fault of SOAP of a router that has no such action ( Invalid Action ): AddAnyPortMapping is of IGD 2 only.
const NO_ACTION: u16 = 401;

/// The service of a router that opens its ports: WANIPConnection, or WANPPPConnection of a router that dials the provider.
pub struct Igd {
    /// Where its HTTP is: the router.
    at:      SocketAddrV4,
    /// The path its actions of SOAP go to ( controlURL ).
    control: String,
    /// Its type: `urn:schemas-upnp-org:service:WANIPConnection:1` and the like.
    service: String,
}

impl Igd {
    /// The router that answers a search of SSDP sent to `to` ( the group of SSDP; a test - an address of its own ) within
    /// `within`, with a service that opens ports. None - none answered, or none had such a service.
    fn search(to: SocketAddr, within: Duration) -> Option<Igd> {
        let udp = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).ok()?;
        let ask = |kind: &str| format!("M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {kind}\r\n\r\n");
        let kinds = ["urn:schemas-upnp-org:device:InternetGatewayDevice:1", "urn:schemas-upnp-org:device:InternetGatewayDevice:2"];
        let until = Instant::now() + within;
        let mut sent = 0;
        let mut b = [0u8; 2048];
        let mut seen: Vec<String> = Vec::new();
        while Instant::now() < until {
            if sent < 2 && (sent == 0 || until.saturating_duration_since(Instant::now()) < within / 2) {
                for kind in kinds {
                    udp.send_to(ask(kind).as_bytes(), to).ok()?;
                }
                sent += 1; // once more half way: a datagram may be lost
            }
            udp.set_read_timeout(Some(until.saturating_duration_since(Instant::now()).clamp(Duration::from_millis(1), Duration::from_millis(200)))).ok()?;
            let Ok((n, _)) = udp.recv_from(&mut b) else { continue };
            let answer = String::from_utf8_lossy(&b[..n]);
            let Some(location) = header(&answer, "location") else { continue };
            if seen.iter().any(|s| s == location) {
                continue;
            }
            seen.push(location.to_string());
            if let Some(igd) = Self::described(location) {
                return Some(igd);
            }
        }
        None
    }

    /// The service that opens ports, from the description at `location` ( `http://192.168.1.1:5000/rootDesc.xml` ).
    fn described(location: &str) -> Option<Igd> {
        let (at, path) = url(location)?;
        let (code, xml) = http(at, &format!("GET {path} HTTP/1.1\r\nHOST: {at}\r\nConnection: close\r\n\r\n")).ok()?;
        if code != 200 {
            return None;
        }
        let services: Vec<&str> = xml.split("<service>").skip(1).map(|s| s.split("</service>").next().unwrap_or(s)).collect();
        for wanted in ["WANIPConnection:2", "WANIPConnection:1", "WANPPPConnection:1"] {
            let Some(s) = services.iter().find(|s| tag(s, "serviceType").is_some_and(|t| t.ends_with(wanted))) else { continue };
            let control = tag(s, "controlURL")?.trim();
            // the path of it: absolute, or of the base of the description
            let control = match url(control) {
                Some((_, p)) => p,
                None if control.starts_with('/') => control.to_string(),
                None => format!("/{control}"),
            };
            return Some(Igd { at, control, service: tag(s, "serviceType")?.trim().to_string() });
        }
        None
    }

    /// The address of the router outside, as it says.
    fn external_ip(&self) -> io::Result<Ipv4Addr> {
        let answer = self.soap("GetExternalIPAddress", &[])?;
        tag(&answer, "NewExternalIPAddress").and_then(|ip| ip.trim().parse().ok()).ok_or_else(|| io::Error::other("UPnP: no address outside"))
    }

    /// The port `external` outside to `internal`, for `lifetime` seconds ( 0 - for good ).
    fn add_port(&self, external: u16, internal: SocketAddrV4, lifetime: u32) -> io::Result<()> {
        let (port, ip, lease, ext) = (internal.port().to_string(), internal.ip().to_string(), lifetime.to_string(), external.to_string());
        self.soap(
            "AddPortMapping",
            &[("NewRemoteHost", ""), ("NewExternalPort", &ext), ("NewProtocol", "TCP"), ("NewInternalPort", &port), ("NewInternalClient", &ip), ("NewEnabled", "1"), ("NewPortMappingDescription", NAME), ("NewLeaseDuration", &lease)],
        )
        .map(drop)
    }

    /// Any port outside to `internal`: the one the router picks ( AddAnyPortMapping, IGD 2 ), else a random one free.
    fn add_any_port(&self, internal: SocketAddrV4, lifetime: u32) -> io::Result<u16> {
        let (port, ip, lease) = (internal.port().to_string(), internal.ip().to_string(), lifetime.to_string());
        match self.soap(
            "AddAnyPortMapping",
            &[("NewRemoteHost", ""), ("NewExternalPort", &port), ("NewProtocol", "TCP"), ("NewInternalPort", &port), ("NewInternalClient", &ip), ("NewEnabled", "1"), ("NewPortMappingDescription", NAME), ("NewLeaseDuration", &lease)],
        ) {
            Ok(answer) => return tag(&answer, "NewReservedPort").and_then(|p| p.trim().parse().ok()).ok_or_else(|| io::Error::other("UPnP: no port given")),
            Err(e) if Self::fault(&e) != Some(NO_ACTION) => return Err(e),
            Err(_) => {} // IGD 1: random ports, as the router has no such action
        }
        let mut last = io::Error::other("UPnP: no port outside free");
        for _ in 0..10 {
            let mut r = [0u8; 2];
            getrandom::fill(&mut r).map_err(|e| io::Error::other(e.to_string()))?;
            let external = 1024 + u16::from_be_bytes(r) % (65535 - 1024);
            match self.add_port(external, internal, lifetime) {
                Ok(()) => return Ok(external),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// Closes the port `external` outside.
    fn remove_port(&self, external: u16) -> io::Result<()> {
        self.soap("DeletePortMapping", &[("NewRemoteHost", ""), ("NewExternalPort", &external.to_string()), ("NewProtocol", "TCP")]).map(drop)
    }

    /// An action of SOAP: the body of the answer; a fault - an error that `fault` reads the code of.
    fn soap(&self, action: &str, args: &[(&str, &str)]) -> io::Result<String> {
        let mut body = format!("<?xml version=\"1.0\"?>\r\n<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{}\">", self.service);
        for (name, value) in args {
            body.push_str(&format!("<{name}>{}</{name}>", escape(value)));
        }
        body.push_str(&format!("</u:{action}></s:Body></s:Envelope>\r\n"));
        let request = format!(
            "POST {} HTTP/1.1\r\nHOST: {}\r\nContent-Type: text/xml; charset=\"utf-8\"\r\nSOAPAction: \"{}#{action}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.control,
            self.at,
            self.service,
            body.len()
        );
        let (code, answer) = http(self.at, &request)?;
        match code {
            200 => Ok(answer),
            _ => Err(io::Error::other(Fault(tag(&answer, "errorCode").and_then(|c| c.trim().parse().ok()).unwrap_or(0), code))),
        }
    }

    /// The code of the fault of SOAP in `e`; None - another error.
    fn fault(e: &io::Error) -> Option<u16> {
        e.get_ref().and_then(|e| e.downcast_ref::<Fault>()).map(|f| f.0)
    }
}

/// A fault of SOAP: its code ( 0 - none in the answer ), the status of HTTP.
#[derive(Debug)]
struct Fault(u16, u16);

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "UPnP: the router refused, fault {} ( HTTP {} )", self.0, self.1)
    }
}

impl std::error::Error for Fault {}

/// One request of HTTP to `at`, the whole answer read: its status and body ( chunked or not ). The answer ends with its
/// Content-Length, its last chunk, or the end of the connection: a router may keep it open though asked to close it.
fn http(at: SocketAddrV4, request: &str) -> io::Result<(u16, String)> {
    let mut s = sockets::dial(SocketAddr::V4(at), ASKING)?;
    s.set_read_timeout(Some(ASKING))?;
    s.write_all(request.as_bytes())?;
    let mut all = Vec::new();
    let mut b = [0u8; 4096];
    loop {
        let n = s.read(&mut b)?;
        all.extend_from_slice(&b[..n]);
        let Some(end) = all.windows(4).position(|w| w == b"\r\n\r\n") else {
            if n == 0 {
                return Err(io::Error::other("UPnP: not an answer of HTTP"));
            }
            continue;
        };
        let head = String::from_utf8_lossy(&all[..end]).into_owned();
        let body = &all[end + 4..];
        let chunked = header(&head, "transfer-encoding").is_some_and(|t| t.eq_ignore_ascii_case("chunked"));
        let length = header(&head, "content-length").and_then(|l| l.parse::<usize>().ok());
        let whole = n == 0 || length.is_some_and(|l| body.len() >= l) || chunked && body.ends_with(b"0\r\n\r\n");
        if !whole {
            continue;
        }
        let code = head.split_whitespace().nth(1).and_then(|c| c.parse().ok()).ok_or_else(|| io::Error::other("UPnP: no status"))?;
        let body = String::from_utf8_lossy(&body[..length.map_or(body.len(), |l| l.min(body.len()))]);
        return Ok((code, if chunked { unchunk(&body) } else { body.into_owned() }));
    }
}

/// The body of an answer in chunks, joined.
fn unchunk(mut rest: &str) -> String {
    let mut out = String::new();
    while let Some((size, after)) = rest.split_once("\r\n") {
        let Ok(n) = usize::from_str_radix(size.split(';').next().unwrap_or("").trim(), 16) else { break };
        if n == 0 || after.len() < n {
            break;
        }
        out.push_str(&after[..n]);
        rest = after[n..].trim_start_matches("\r\n");
    }
    out
}

/// The value of the header `name` ( any case ) in the head of an answer.
fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().find_map(|l| l.split_once(':').filter(|(n, _)| n.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim()))
}

/// The text of the first element `name` in `xml`, with a prefix of a namespace or not ( `<u:name>`, `<name>` ).
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(i) = xml[from..].find(name) {
        let at = from + i;
        let open = xml[..at].rfind('<')?;
        let between = &xml[open + 1..at];
        let after = &xml[at + name.len()..];
        if (between.is_empty() || between.ends_with(':') && !between.contains(['/', ' ', '>'])) && (after.starts_with('>') || after.starts_with(' ')) {
            let start = at + name.len() + after.find('>')? + 1;
            let end = xml[start..].find("</")?;
            return Some(&xml[start..start + end]);
        }
        from = at + name.len();
    }
    None
}

/// `http://host:port/path` - the address and the path; None - not such a URL with an IPv4 address.
fn url(text: &str) -> Option<(SocketAddrV4, String)> {
    let rest = text.trim().strip_prefix("http://")?;
    let (host, path) = rest.split_once('/').map_or((rest, "/".to_string()), |(h, p)| (h, format!("/{p}")));
    let at = if host.contains(':') { host.parse().ok()? } else { SocketAddrV4::new(host.parse().ok()?, 80) };
    Some((at, path))
}

/// `text` as the text of an element of XML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gateway on 127.0.0.1: `answer` makes the reply to each request.
    fn gateway(answer: impl Fn(&[u8]) -> Vec<u8> + Send + 'static) -> SocketAddr {
        let udp = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let at = udp.local_addr().unwrap();
        thread::spawn(move || {
            let mut b = [0u8; 1100];
            while let Ok((n, from)) = udp.recv_from(&mut b) {
                let _ = udp.send_to(&answer(&b[..n]), from);
            }
        });
        at
    }

    #[test]
    fn a_port_by_pcp() {
        let gw = gateway(|r| {
            assert_eq!((r.len(), r[0], r[1], r[36]), (60, 2, 1, 6));
            let mut a = r.to_vec();
            a[1] = 0x81;
            a[3] = 0; // success
            a[4..8].copy_from_slice(&1800u32.to_be_bytes());
            a[42..44].copy_from_slice(&41000u16.to_be_bytes());
            a[44..60].copy_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xFF, 198, 51, 100, 9]);
            a
        });
        let o = by_pcp_or_nat_pmp(gw, 8765).unwrap();
        assert_eq!(o.how.name(), "PCP");
        assert_eq!((o.external, o.lifetime, o.internal.port()), ("198.51.100.9:41000".parse().unwrap(), 1800, 8765));
    }

    #[test]
    fn a_port_by_nat_pmp_after_pcp() {
        let gw = gateway(|r| match (r.len(), r[0], r[1]) {
            (60, 2, _) => vec![0, 0x81, 0, 1], // a gateway of NAT-PMP: the version of PCP is not its own
            (12, 0, 2) => {
                let mut a = vec![0, 130, 0, 0, 0, 0, 0, 7];
                a.extend_from_slice(&r[4..6]); // the internal port
                a.extend_from_slice(&40999u16.to_be_bytes());
                a.extend_from_slice(&3600u32.to_be_bytes());
                a
            }
            (2, 0, 0) => vec![0, 128, 0, 0, 0, 0, 0, 7, 198, 51, 100, 10],
            _ => panic!("{r:?}"),
        });
        let o = by_pcp_or_nat_pmp(gw, 8765).unwrap();
        assert_eq!(o.how.name(), "NAT-PMP");
        assert_eq!((o.external, o.lifetime), ("198.51.100.10:40999".parse().unwrap(), 3600));
    }

    #[test]
    fn no_gateway_at_the_port() {
        let closed = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap().local_addr().unwrap(); // bound, then dropped: closed
        let started = Instant::now();
        assert!(by_pcp_or_nat_pmp(closed, 8765).is_none());
        assert!(started.elapsed() <= ANSWERING + Duration::from_millis(200));
    }

    #[test]
    fn public_addresses() {
        assert!(public(Ipv4Addr::new(123, 120, 50, 115)));
        for ip in [
            [192, 168, 1, 1],
            [10, 1, 2, 3],
            [172, 16, 0, 1],
            [100, 64, 0, 1],
            [100, 127, 255, 1],
            [169, 254, 1, 1],
            [127, 0, 0, 1],
            [0, 0, 0, 0],
        ] {
            assert!(!public(Ipv4Addr::from(ip)), "{ip:?}");
        }
        assert!(public(Ipv4Addr::new(100, 128, 0, 1)));
    }

    /// The router of this computer, read only: what it answers, nothing opened. `cargo test -- --ignored router_here --nocapture`
    #[test]
    #[ignore]
    fn router_here() {
        let gw = netdev::get_default_gateway().ok().and_then(|g| g.ipv4.first().copied());
        println!("gateway {gw:?}");
        if let Some(g) = gw {
            let at = SocketAddr::from((g, PORT));
            println!("NAT-PMP, the address outside: {:?}", exchange(at, &[0, 0], |b| b.len() >= 12 && b[0] == 0 && b[1] == 128));
        }
        match Igd::search(SSDP, SEARCHING) {
            Some(g) => println!("UPnP {} at {}{}, the address outside {:?}", g.service, g.at, g.control, g.external_ip()),
            None => println!("UPnP: no router answered"),
        }
    }

    // ── UPnP: a router on 127.0.0.1 ──

    /// The description of a router: two services, the one that opens ports second.
    const DESCRIPTION: &str = "<?xml version=\"1.0\"?><root xmlns=\"urn:schemas-upnp-org:device-1-0\"><device><deviceType>urn:schemas-upnp-org:device:InternetGatewayDevice:1</deviceType><deviceList><device><serviceList>\
        <service><serviceType>urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1</serviceType><controlURL>/ctl/CmnIfCfg</controlURL></service>\
        <service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><serviceId>urn:upnp-org:serviceId:WANIPConn1</serviceId><controlURL>/ctl/IPConn</controlURL></service>\
        </serviceList></device></deviceList></device></root>";

    /// A fault of SOAP with the code `code`.
    fn fault(code: u16) -> (u16, String) {
        (500, format!("<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body><s:Fault><faultcode>s:Client</faultcode><detail><UPnPError xmlns=\"urn:schemas-upnp-org:control-1-0\"><errorCode>{code}</errorCode></UPnPError></detail></s:Fault></s:Body></s:Envelope>"))
    }

    /// A router of UPnP on 127.0.0.1: it answers a search with the place of its description, serves it, and answers each action
    /// of SOAP by `act` ( its name and body ); every action, `name body`, goes to the list returned. It keeps each connection open
    /// after the answer, as some routers do: the answer must end by its Content-Length. The address its search goes to.
    fn router(act: impl Fn(&str, &str) -> (u16, String) + Send + 'static) -> (SocketAddr, Arc<Mutex<Vec<String>>>) {
        let web = crate::lib_extra::network::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let at = web.local_addr().unwrap();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let kept = asked.clone();
        thread::spawn(move || {
            let mut open = Vec::new(); // kept open
            for s in web.incoming() {
                let Ok(mut s) = s else { break };
                let mut all = Vec::new();
                let mut b = [0u8; 4096];
                let (head, body) = loop {
                    let n = s.read(&mut b).unwrap();
                    all.extend_from_slice(&b[..n]);
                    let text = String::from_utf8_lossy(&all).into_owned();
                    if let Some((head, body)) = text.split_once("\r\n\r\n") {
                        let length = header(head, "content-length").map_or(0, |l| l.parse().unwrap());
                        if body.len() >= length {
                            break (head.to_string(), body.to_string());
                        }
                    }
                };
                let (code, answer) = if head.starts_with("GET /desc.xml ") {
                    (200, DESCRIPTION.to_string())
                } else {
                    assert!(head.starts_with("POST /ctl/IPConn "), "{head}");
                    let action = header(&head, "soapaction").unwrap().trim_matches('"').rsplit('#').next().unwrap().to_string();
                    assert!(header(&head, "soapaction").unwrap().contains("urn:schemas-upnp-org:service:WANIPConnection:1#"));
                    kept.lock().push(format!("{action} {body}"));
                    act(&action, &body)
                };
                s.write_all(format!("HTTP/1.1 {code} X\r\nContent-Type: text/xml\r\nContent-Length: {}\r\n\r\n{answer}", answer.len()).as_bytes()).unwrap();
                open.push(s);
            }
        });
        let ssdp = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let to = ssdp.local_addr().unwrap();
        thread::spawn(move || {
            let mut b = [0u8; 1500];
            while let Ok((n, from)) = ssdp.recv_from(&mut b) {
                if b[..n].starts_with(b"M-SEARCH * HTTP/1.1") {
                    let answer = format!("HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=120\r\nST: urn:schemas-upnp-org:device:InternetGatewayDevice:1\r\nLOCATION: http://{at}/desc.xml\r\n\r\n");
                    let _ = ssdp.send_to(answer.as_bytes(), from);
                }
            }
        });
        (to, asked)
    }

    /// The answer of an action that has nothing to say.
    fn done(action: &str) -> (u16, String) {
        (200, format!("<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body><u:{action}Response xmlns:u=\"urn:schemas-upnp-org:service:WANIPConnection:1\"></u:{action}Response></s:Body></s:Envelope>"))
    }

    /// The address outside, as a router says it.
    fn outside(ip: &str) -> (u16, String) {
        (200, format!("<s:Envelope><s:Body><u:GetExternalIPAddressResponse><NewExternalIPAddress>{ip}</NewExternalIPAddress></u:GetExternalIPAddressResponse></s:Body></s:Envelope>"))
    }

    #[test]
    fn a_port_by_upnp_and_closed_again() {
        let (to, asked) = router(|action, _| if action == "GetExternalIPAddress" { outside("198.51.100.12") } else { done(action) });
        let g = Igd::search(to, Duration::from_secs(2)).expect("the router found");
        assert_eq!((g.control.as_str(), g.service.as_str()), ("/ctl/IPConn", "urn:schemas-upnp-org:service:WANIPConnection:1"));
        let o = by_upnp(g, 8765).unwrap();
        assert_eq!(o.how.name(), "UPnP");
        assert_eq!((o.external, o.lifetime, o.internal), ("198.51.100.12:8765".parse().unwrap(), LEASE, "127.0.0.1:8765".parse().unwrap()));
        o.close();
        let asked = asked.lock().clone();
        assert_eq!(asked.iter().map(|a| a.split(' ').next().unwrap()).collect::<Vec<_>>(), ["GetExternalIPAddress", "AddPortMapping", "DeletePortMapping"]);
        for part in ["<NewExternalPort>8765</NewExternalPort>", "<NewProtocol>TCP</NewProtocol>", "<NewInternalPort>8765</NewInternalPort>", "<NewInternalClient>127.0.0.1</NewInternalClient>", "<NewLeaseDuration>3600</NewLeaseDuration>", "<NewPortMappingDescription>AdHoc RemoteDesk</NewPortMappingDescription>"] {
            assert!(asked[1].contains(part), "{part} in {}", asked[1]);
        }
        assert!(asked[2].contains("<NewExternalPort>8765</NewExternalPort>"));
    }

    #[test]
    fn a_router_that_keeps_ports_only_for_good() {
        let (to, _) = router(|action, body| match action {
            "GetExternalIPAddress" => outside("198.51.100.13"),
            _ if body.contains("<NewLeaseDuration>3600<") => fault(ONLY_PERMANENT),
            _ => done(action),
        });
        let o = by_upnp(Igd::search(to, Duration::from_secs(2)).unwrap(), 8765).unwrap();
        assert_eq!((o.external, o.lifetime), ("198.51.100.13:8765".parse().unwrap(), 0));
    }

    #[test]
    fn the_port_taken_outside_any_port_instead() {
        let (to, _) = router(|action, _| match action {
            "GetExternalIPAddress" => outside("198.51.100.14"),
            "AddPortMapping" => fault(718), // ConflictInMappingEntry
            "AddAnyPortMapping" => (200, "<s:Envelope><s:Body><u:AddAnyPortMappingResponse><NewReservedPort>40123</NewReservedPort></u:AddAnyPortMappingResponse></s:Body></s:Envelope>".to_string()),
            _ => done(action),
        });
        let o = by_upnp(Igd::search(to, Duration::from_secs(2)).unwrap(), 8765).unwrap();
        assert_eq!(o.external, "198.51.100.14:40123".parse().unwrap());
    }

    #[test]
    fn a_router_of_igd_1_a_random_port_instead() {
        let (to, asked) = router(|action, body| match action {
            "GetExternalIPAddress" => outside("198.51.100.15"),
            "AddPortMapping" if body.contains("<NewExternalPort>8765<") => fault(718),
            "AddAnyPortMapping" => fault(NO_ACTION),
            _ => done(action),
        });
        let o = by_upnp(Igd::search(to, Duration::from_secs(2)).unwrap(), 8765).unwrap();
        assert_ne!(o.external.port(), 8765);
        assert!(asked.lock().last().unwrap().contains(&format!("<NewExternalPort>{}<", o.external.port())));
    }

    #[test]
    fn no_router_answers_the_search() {
        let silent = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        let started = Instant::now();
        assert!(Igd::search(silent.local_addr().unwrap(), Duration::from_millis(500)).is_none());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn the_parts_of_answers() {
        assert_eq!(tag("<s:Body><u:X><NewReservedPort>5</NewReservedPort></u:X>", "NewReservedPort"), Some("5"));
        assert_eq!(tag("<a:NewExternalIPAddress xmlns:a=\"x\">1.2.3.4</a:NewExternalIPAddress>", "NewExternalIPAddress"), Some("1.2.3.4"));
        assert_eq!(tag("<NewExternalIPAddressX>1</NewExternalIPAddressX>", "NewExternalIPAddress"), None);
        assert_eq!(url("http://192.168.1.1:5000/rootDesc.xml"), Some(("192.168.1.1:5000".parse().unwrap(), "/rootDesc.xml".to_string())));
        assert_eq!(url("http://10.0.0.1/"), Some(("10.0.0.1:80".parse().unwrap(), "/".to_string())));
        assert_eq!(unchunk("5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n"), "hello world");
        assert_eq!(header("HTTP/1.1 200 OK\r\nLocation: http://a/b\r\n", "LOCATION"), Some("http://a/b"));
    }
}
