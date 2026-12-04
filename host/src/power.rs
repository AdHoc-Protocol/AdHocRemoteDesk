// The power of the machine and of its neighbours: the viewer that controls restarts the machine ( `RestartRequest`, if its user lets the
// viewers - `--deny restart` does not ), and wakes another computer of its network ( `Wake` ): the magic packet of Wake-on-LAN, to the
// broadcast addresses. The page knows the computers to wake by `Welcome.mac` and `network`: what `lan` tells of this one.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::OnceLock;
use std::time::Duration;

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};

pub fn register() {
    actor0::working::on_receive_d::Viewer_RestartRequest.add(on_restart);
    actor0::working::on_receive_d::Viewer_Wake.add(on_wake);
}

/// The network card the machine reaches the internet through: its MAC as 48 bits, its network with the host bits zero, the bits of
/// its mask.
#[derive(Clone, Copy)]
pub struct Lan {
    pub mac:     u64,
    pub network: u32,
    pub bits:    u8,
}

/// What `Welcome` tells of this machine; None - unknown. Looked up once.
pub fn lan() -> Option<Lan> {
    static LAN: OnceLock<Option<Lan>> = OnceLock::new();
    *LAN.get_or_init(|| {
        let card = netdev::get_default_interface().ok()?;
        let mac = card.mac_addr?.octets().iter().fold(0u64, |m, &b| m << 8 | b as u64);
        let net = card.ipv4.first()?;
        let bits = net.prefix_len();
        let mask = if bits == 0 { 0 } else { u32::MAX << (32 - bits as u32) };
        (mac != 0).then_some(Lan { mac, network: u32::from(net.addr()) & mask, bits })
    })
}

fn tell(conn: &Connection, state: Machine_Restart_State) {
    actor0::working::transmitter::send_machine_restart(Machine_Restart::new(state), conn);
}

fn on_restart(_: &mut Viewer_RestartRequest, conn: &Connection, _actor: &Actor0) {
    if !crate::session::controls(conn) {
        return;
    }
    if !crate::session::allowed().restart {
        return tell(conn, Machine_Restart_State::NOT_ALLOWED);
    }
    let Some(conn) = crate::session::viewer(conn) else { return };
    std::thread::Builder::new()
        .name("restart".into())
        .spawn(move || {
            say!("🔁", News, "The viewer restarts this computer{}", if crate::session::autostart() { ": the program comes back by itself" } else { "" });
            tell(&conn, Machine_Restart_State::STARTED);
            std::thread::sleep(Duration::from_millis(300)); // the answer goes out before the system closes the programs
            if let Err(e) = restart() {
                say!("🔁", Bad, "The system does not restart: {e}");
                tell(&conn, Machine_Restart_State::FAILED);
            }
        })
        .expect("the thread of the restart");
}

/// Restarts the system now: Err - it refused, or this system has no way for a program.
fn restart() -> Result<(), String> {
    #[cfg(windows)]
    return crate::os::power::restart();
    #[cfg(target_os = "macos")]
    return run("osascript", &["-e", "tell application \"System Events\" to restart"]);
    #[cfg(all(target_os = "linux", not(target_os = "android")))]
    return run("systemctl", &["reboot"]);
    #[cfg(target_os = "android")]
    return Err(String::from("a phone restarts only by its own buttons"));
}

#[cfg(all(unix, not(target_os = "android")))]
fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let status = std::process::Command::new(program).args(args).status().map_err(|e| format!("{program}: {e}"))?;
    status.success().then_some(()).ok_or_else(|| format!("{program}: {status}"))
}

/// The viewer that controls wakes a computer of this network.
fn on_wake(wake: Viewer_Wake, conn: &Connection, _actor: &Actor0) {
    if !crate::session::controls(conn) {
        return;
    }
    let mac = wake.mac;
    let shown = (0..6).rev().map(|i| format!("{:02X}", (mac >> (i * 8)) & 0xff)).collect::<Vec<_>>().join(":");
    match send_magic(mac) {
        0 => say!("⏰", Bad, "The wake signal for {shown} went nowhere: no network to send it to"),
        n => say!("⏰", News, "The wake signal for {shown} is sent to {n} address(es) of this network"),
    }
}

/// The magic packet of `mac`: 6 bytes of 0xFF, then the MAC 16 times. Sent to 255.255.255.255 and to the broadcast address of each
/// network of the machine, ports 9 and 7, three times: a packet of UDP may be lost. The count of the addresses it went to.
fn send_magic(mac: u64) -> usize {
    let mut packet = [0xffu8; 102];
    let octets = mac.to_be_bytes();
    for i in 0..16 {
        packet[6 + i * 6..12 + i * 6].copy_from_slice(&octets[2..8]);
    }
    let mut to: Vec<Ipv4Addr> = vec![Ipv4Addr::BROADCAST];
    for card in netdev::get_interfaces() {
        for net in &card.ipv4 {
            let broadcast = net.broadcast();
            if !net.addr().is_loopback() && !to.contains(&broadcast) {
                to.push(broadcast);
            }
        }
    }
    let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else { return 0 };
    if socket.set_broadcast(true).is_err() {
        return 0;
    }
    let mut sent = 0;
    for address in &to {
        let mut reached = false;
        for _ in 0..3 {
            for port in [9, 7] {
                reached |= socket.send_to(&packet, SocketAddr::from((*address, port))).is_ok();
            }
        }
        sent += reached as usize;
    }
    sent
}
