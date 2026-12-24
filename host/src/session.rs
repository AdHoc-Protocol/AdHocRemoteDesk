// The session of the machine: the WebSocket it listens on, the static key of its Noise, the login by the token, the viewers.
//
// Several viewers may be in at once: every one sees the screen, one controls it - its input, the fitted resolution, the microphone,
// the clipboard and the files to the machine are taken, those of the others are not. The first one in controls; `TakeControl` passes
// the control at once; when the one that controls leaves, the one in longest takes it. Each change is told to every viewer: `Audience`.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use arc_swap::ArcSwapOption;

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};
use crate::lib::adhoc::connection::external::Event;
use crate::lib::network::TCP::ExternalConnection;

/// Failed logins in a row of one address before the machine takes none from it for `LOCKOUT`.
const MAX_FAILURES: u8 = 5;
const LOCKOUT: Duration = Duration::from_secs(60);
/// The failed logins of all the addresses together in one `LOCKOUT`, past which nobody is let in until it is quiet: the guessing of a token
/// from many addresses at once. Far above what the owner and the ones who mistype it make.
const MAX_FAILURES_ALL: usize = 200;
/// The addresses with wrong tokens that are kept in mind; the ones quiet for `FORGET` are let go.
const MAX_TRACKED: usize = 1024;
const FORGET: Duration = Duration::from_secs(600);
/// The most viewers in at once: the next one is refused, `Reason::FULL`.
const MAX_VIEWERS: usize = 8;
/// The sockets the server takes in: the viewers, and the ones that have not logged in yet; of one address; its knocks in a window.
const MAX_CONNECTIONS: usize = 64;
const MAX_PER_ADDRESS: usize = 16;
const ACCEPT_RATE: usize = 40;
const ACCEPT_WINDOW: Duration = Duration::from_secs(10);
/// A socket that has not logged in this long after it was seated is closed - the handshake of the transport has its own 30 seconds.
const LOGIN_WAIT: Duration = Duration::from_secs(45);

/// What the machine is started with.
struct Config {
    token:     String,
    host_name: String,
    secret:    [u8; 32], // X25519: the static key of Noise
}

static CONFIG: OnceLock<Config> = OnceLock::new();

/// What the host was started with, for a start of it as administrator: the same address, key and token.
static LAUNCH: OnceLock<(SocketAddr, PathBuf, bool)> = OnceLock::new();

/// The relay of AdHoc Relay the host meets its viewer through: the rest of its line, as `relay::Where::line` makes it, and the
/// password or the key - `--relay`, `--relay-password`.
static RELAY: OnceLock<(String, String)> = OnceLock::new();

/// Started with `--direct`: started again as administrator, it is so again.
static DIRECT: OnceLock<()> = OnceLock::new();

/// What the user of the machine lets the viewers do: all, but what `--deny` names - and `browse`, the disks and folders of the
/// machine, and `modify`, the change of its files from them, which only `--allow` lets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    pub input:      bool,
    pub clipboard:  bool,
    pub files:      bool,
    pub sound:      bool,
    pub microphone: bool,
    pub privacy:    bool,
    pub restart:    bool,
    /// Off unless `--allow browse`.
    pub browse:     bool,
    /// Off unless `--allow modify`; works with `browse` and `files` only.
    pub modify:     bool,
}

impl Allowed {
    /// All that `--deny` can take away; `browse` and `modify` are off: they are let, not denied.
    pub const ALL: Allowed = Allowed { input: true, clipboard: true, files: true, sound: true, microphone: true, privacy: true, restart: true, browse: false, modify: false };
    /// The names `--deny` takes, in the order of the fields.
    pub const NAMES: [&'static str; 7] = ["input", "clipboard", "files", "sound", "microphone", "privacy", "restart"];
    /// The names `--allow` takes: what is off until the user of the machine lets it.
    pub const LETTABLE: [&'static str; 2] = ["browse", "modify"];

    pub fn get(&self, i: usize) -> bool { [self.input, self.clipboard, self.files, self.sound, self.microphone, self.privacy, self.restart][i] }

    pub fn set(&mut self, i: usize, on: bool) {
        *[&mut self.input, &mut self.clipboard, &mut self.files, &mut self.sound, &mut self.microphone, &mut self.privacy, &mut self.restart][i] = on;
    }

    /// All, but the names in `list`, parted by commas. Err - a name of none.
    pub fn but(list: &str) -> Result<Allowed, String> {
        let mut allowed = Allowed::ALL;
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let i = Allowed::NAMES.iter().position(|n| *n == name).ok_or_else(|| tr!(NoneOf, name, Allowed::NAMES.join(", ")))?;
            allowed.set(i, false);
        }
        Ok(allowed)
    }

    /// What `--deny` takes for it; empty - all is let.
    pub fn denied(&self) -> String { (0..7).filter(|&i| !self.get(i)).map(|i| Allowed::NAMES[i]).collect::<Vec<_>>().join(",") }

    /// `self` and what the names in `list`, parted by commas, let. Err - a name of none.
    pub fn but_also(mut self, list: &str) -> Result<Allowed, String> {
        for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            match name {
                "browse" => self.browse = true,
                "modify" => self.modify = true,
                _ => return Err(tr!(NoneOf, name, Allowed::LETTABLE.join(", "))),
            }
        }
        Ok(self)
    }

    /// What `--allow` takes for it; empty - nothing more than the default is let.
    pub fn granted(&self) -> String { [self.browse.then_some("browse"), self.modify.then_some("modify")].into_iter().flatten().collect::<Vec<_>>().join(",") }

    fn pack(&self) -> Machine_Allowed {
        let mut a = Machine_Allowed::default();
        a.set_input(self.input);
        a.set_clipboard(self.clipboard);
        a.set_files(self.files);
        a.set_sound(self.sound);
        a.set_microphone(self.microphone);
        a.set_privacy(self.privacy);
        a.set_restart(self.restart);
        a.set_browse(self.browse);
        a.set_modify(self.modify);
        a
    }
}

static ALLOWED: OnceLock<Allowed> = OnceLock::new();

/// What the user of the machine lets the viewers do.
pub fn allowed() -> Allowed { ALLOWED.get().copied().unwrap_or(Allowed::ALL) }

/// The program is the worker of the service of Windows: it starts with the system, and comes back after a restart by itself.
static AUTOSTART: OnceLock<()> = OnceLock::new();

pub fn autostart() -> bool { AUTOSTART.get().is_some() }

/// The file the secrets of the host started again are handed over in, until that host has read it: see `relaunch_args`.
static HANDOFF: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The arguments of the host started again: the page logs in to it with the token it has. The token and the password of the relay go in
/// a file of their own, `--handoff`, for the owner of it alone - the command line of a process is read by every program of the computer
/// that lists the processes; they are on it only when no such file can be made.
pub fn relaunch_args() -> Vec<String> {
    let (listen, key, software) = LAUNCH.get().expect("the host is started");
    let mut args = vec!["--listen".into(), listen.to_string(), "--key".into(), key.display().to_string()];
    let mut secrets = String::new();
    if let Some(c) = CONFIG.get() {
        secrets += &format!("token = {}\n", c.token);
    }
    if let Some((_, password)) = RELAY.get() {
        secrets += &format!("relay_password = {password}\n");
    }
    let handed = hand_over(&secrets);
    match &handed {
        Some(file) => args.extend(["--handoff".into(), file.display().to_string()]),
        None => {
            if let Some(c) = CONFIG.get() {
                args.extend(["--token".into(), c.token.clone()]);
            }
        }
    }
    if *software {
        args.push("--software".into());
    }
    #[cfg(windows)]
    if crate::os::video::gdi_forced() {
        args.push("--gdi".into());
    }
    if let Some((point, password)) = RELAY.get() {
        args.extend(["--relay".into(), point.clone()]);
        if handed.is_none() {
            args.extend(["--relay-password".into(), password.clone()]);
        }
        // the host started again binds with the same id: the relay gives it the port it holds, and the viewer meets it there
        if let Some(id) = crate::relay::id() {
            args.extend(["--relay-id".into(), id]);
        }
    }
    if DIRECT.get().is_some() {
        args.push("--direct".into());
    }
    let denied = allowed().denied();
    if !denied.is_empty() {
        args.extend(["--deny".into(), denied]);
    }
    let granted = allowed().granted();
    if !granted.is_empty() {
        args.extend(["--allow".into(), granted]);
    }
    if autostart() {
        args.push("--autostart".into());
    }
    args.extend(["--lang".into(), crate::lang::current().code().into()]);
    args
}

/// `secrets` in a new file in the temporary folder, made for its owner alone: its path. None - nothing to hand over, or no file could be
/// made. `drop_handoff` removes it when the host is not started again after all.
fn hand_over(secrets: &str) -> Option<PathBuf> {
    use std::io::Write;
    if secrets.is_empty() {
        return None;
    }
    let mut random = [0u8; 8];
    getrandom::fill(&mut random).ok()?;
    let file = std::env::temp_dir().join(format!("adhoc-remotedesk-handoff-{}", random.iter().map(|b| format!("{b:02x}")).collect::<String>()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = options.open(&file).and_then(|mut f| f.write_all(secrets.as_bytes()));
    if written.is_err() {
        let _ = std::fs::remove_file(&file);
        return None;
    }
    *HANDOFF.lock().unwrap() = Some(file.clone());
    Some(file)
}

/// The host was not started again: the file of its secrets goes.
pub fn drop_handoff() {
    if let Some(file) = HANDOFF.lock().unwrap().take() {
        let _ = std::fs::remove_file(file);
    }
}

/// The secrets a host that started this one left in `file`, as `key = value` lines - read once, the file removed.
fn take_handoff(file: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let _ = std::fs::remove_file(file);
    text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect()
}

/// The connections seated now, with the transport each sits on, and when each was seated.
static SEATED: Mutex<Vec<(Weak<Connection>, Weak<ExternalConnection>, Instant)>> = Mutex::new(Vec::new());

/// A viewer that is in: its connection and the name it gave.
struct In {
    conn: Arc<Connection>,
    name: String,
}

/// The viewers in, in the order they came: the first has watched longest.
static AUDIENCE: Mutex<Vec<In>> = Mutex::new(Vec::new());

/// The viewer that controls the machine: read by every pack of input, without a lock; changed under the lock of `AUDIENCE`.
static CONTROLLER: ArcSwapOption<Connection> = ArcSwapOption::const_empty();

/// The wrong tokens of the logins, by the address they came from.
static LOGINS: Mutex<Lockout> = Mutex::new(Lockout::new());

/// What the machine remembers of the wrong tokens: each address has its own count, so one that guesses is shut out and the owner is not. The
/// pages that come by the direct way, past the router, all have the address of the bridge - 127.0.0.1: one count for them.
struct Lockout {
    by:  Option<HashMap<u128, Tries>>,
    /// When the wrong tokens of all the addresses were tried, the last `LOCKOUT` of them.
    all: VecDeque<Instant>,
}

struct Tries {
    failures: u8,
    last:     Instant,
    /// Since when the address is shut out.
    locked:   Option<Instant>,
}

impl Lockout {
    const fn new() -> Self { Lockout { by: None, all: VecDeque::new() } }

    /// The key an address is counted under: an IPv4 address whole, an IPv6 one by its /64 prefix - a host has the whole of it -, an address
    /// that is not known as zero.
    fn key(peer: Option<SocketAddr>) -> u128 {
        match peer.map(|a| a.ip()) {
            Some(IpAddr::V4(v4)) => u32::from(v4) as u128,
            Some(IpAddr::V6(v6)) => match v6.to_ipv4_mapped() {
                Some(v4) => u32::from(v4) as u128,
                None => (u128::from(v6) >> 64) << 64,
            },
            None => 0,
        }
    }

    /// Is a login of `peer` refused now: it has had too many wrong tokens, or all the addresses together have.
    fn locked(&mut self, peer: u128, now: Instant) -> bool {
        self.all.retain(|t| now.saturating_duration_since(*t) < LOCKOUT);
        if self.all.len() >= MAX_FAILURES_ALL {
            return true;
        }
        let Some(tries) = self.by.as_mut().and_then(|by| by.get_mut(&peer)) else { return false };
        match tries.locked {
            Some(since) if now.saturating_duration_since(since) < LOCKOUT => true,
            Some(_) => {
                // the lockout is over: it starts anew
                self.by.as_mut().map(|by| by.remove(&peer));
                false
            }
            None => false,
        }
    }

    /// A wrong token of `peer`: how many tries it has left before it is shut out.
    fn failed(&mut self, peer: u128, now: Instant) -> u8 {
        self.all.push_back(now);
        let by = self.by.get_or_insert_with(HashMap::new);
        if by.len() >= MAX_TRACKED {
            by.retain(|_, t| t.locked.is_some_and(|s| now.saturating_duration_since(s) < LOCKOUT) || now.saturating_duration_since(t.last) < FORGET);
        }
        if by.len() >= MAX_TRACKED && !by.contains_key(&peer) {
            return MAX_FAILURES - 1; // no room to count it: the total of all the addresses still holds
        }
        let tries = by.entry(peer).or_insert(Tries { failures: 0, last: now, locked: None });
        if now.saturating_duration_since(tries.last) >= FORGET {
            tries.failures = 0; // quiet for long: the ones before do not count
        }
        tries.failures = tries.failures.saturating_add(1); // many at once, before the fifth is counted: no overflow
        tries.last = now;
        let left = MAX_FAILURES.saturating_sub(tries.failures);
        if left == 0 {
            tries.locked = Some(now);
        }
        left
    }

    /// `peer` logged in: what it had wrong is forgotten.
    fn succeeded(&mut self, peer: u128) {
        if let Some(by) = self.by.as_mut() {
            by.remove(&peer);
        }
    }
}

/// The secret key of Noise of this machine: the region "The keys of Noise" of protocol/gen/session/connection.rs takes it.
pub fn noise_secret() -> Option<[u8; 32]> { CONFIG.get().map(|c| c.secret) }

/// The viewer that controls the machine now.
pub fn controller() -> Option<Arc<Connection>> { CONTROLLER.load_full() }

/// `conn` is of the viewer that controls the machine: its input is taken.
pub fn controls(conn: &Connection) -> bool { CONTROLLER.load().as_deref().is_some_and(|c| std::ptr::eq(c, conn)) }

/// The name the viewer on `conn` gave; empty - it is not in.
pub fn name_of(conn: &Connection) -> String { AUDIENCE.lock().unwrap().iter().find(|v| std::ptr::eq(Arc::as_ptr(&v.conn), conn)).map(|v| v.name.clone()).unwrap_or_default() }

/// The viewers in now.
pub fn viewers() -> Vec<Arc<Connection>> { AUDIENCE.lock().unwrap().iter().map(|v| v.conn.clone()).collect() }

/// The viewer in whose socket - the end on the side of the page - is at `local`, when it is in: the one a meeting of the direct way
/// bridged to the server of the sessions, once it logged in ( src/lossy.rs ).
pub fn viewer_at(local: SocketAddr) -> Option<Arc<Connection>> {
    let seated = SEATED.lock().unwrap().iter().filter_map(|(c, e, _)| Some((c.upgrade()?, e.upgrade()?))).find(|(_, e)| e.remote() == Some(local)).map(|(c, _)| c)?;
    AUDIENCE.lock().unwrap().iter().find(|v| Arc::ptr_eq(&v.conn, &seated)).map(|v| v.conn.clone())
}

/// The `Arc` of the viewer in on `conn`.
pub fn viewer(conn: &Connection) -> Option<Arc<Connection>> {
    AUDIENCE.lock().unwrap().iter().find(|v| std::ptr::eq(Arc::as_ptr(&v.conn), conn)).map(|v| v.conn.clone())
}

/// The file of the secret key of this machine, as the program was started with it.
pub fn key_file() -> Option<PathBuf> { LAUNCH.get().map(|(_, key, _)| key.clone()) }

pub fn run() {
    let mut listen: SocketAddr = "0.0.0.0:8765".parse().unwrap();
    let mut token = std::env::var("RDP_TOKEN").ok().filter(|t| !t.is_empty());
    let mut key_file = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("host.key"))).unwrap_or_else(|| PathBuf::from("host.key"));

    let mut software = false;
    let mut relay: Option<String> = None;
    let mut relay_password = std::env::var("RDP_RELAY_PASSWORD").ok().map(|p| p.trim().to_string()).filter(|p| !p.is_empty());
    let mut relay_id: Option<[u8; 8]> = None;
    let mut forward: Option<String> = None;
    let mut direct = false;
    let mut allowed = Allowed::ALL;
    // as given; started by a double click, the answer of the menu ( src/menu.rs )
    let mut args = crate::menu::arguments().into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--listen" => listen = args.next().and_then(|v| v.parse().ok()).expect("--listen <address:port>"),
            "--token" => token = args.next(),
            "--key" => key_file = PathBuf::from(args.next().expect("--key <file>")),
            "--software" => {
                software = true;
                crate::os::video::software_only();
            }
            // Windows: the capture by GDI, not by the duplication of DXGI - for a machine whose duplication does not start
            "--gdi" => {
                #[cfg(windows)]
                crate::os::video::gdi_only();
                #[cfg(not(windows))]
                eprintln!("{}", tr!(GdiIgnored));
            }
            "--relay" => relay = Some(args.next().expect("--relay <the line of the relay>, such as 'Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉'")),
            "--relay-password" => relay_password = args.next().map(|p| p.trim().to_string()),
            // the host started again as administrator: the id of the start before, its port at the relay given to it
            "--relay-id" => relay_id = Some(args.next().and_then(|v| crate::relay::parse_id(&v)).expect("--relay-id <id in 16 hex digits>")),
            "--direct" => direct = true,
            // the host started again as administrator: the token and the password of the relay are in this file, read once ( `relaunch_args` )
            "--handoff" => {
                for (key, value) in take_handoff(Path::new(&args.next().unwrap_or_default())) {
                    match key.as_str() {
                        "token" if !value.is_empty() => token = Some(value),
                        "relay_password" if !value.is_empty() => relay_password = Some(value),
                        _ => {}
                    }
                }
            }
            // the language of the texts: read before, by `lang` ( src/lang.rs ), when the first text was said
            "--lang" => {
                let _ = args.next();
            }
            // what the viewers may not do: input, clipboard, files, sound, microphone, privacy, restart - parted by commas
            "--deny" => {
                let list = args.next().unwrap_or_default();
                match Allowed::but(&list) {
                    Ok(denied) => allowed = Allowed { browse: allowed.browse, modify: allowed.modify, ..denied },
                    Err(e) => {
                        eprintln!("--deny {list}: {e}");
                        std::process::exit(2);
                    }
                }
            }
            // what the viewers may do only when the user of the machine says so: browse - the disks and folders of the machine; modify - to change them
            "--allow" => {
                let list = args.next().unwrap_or_default();
                match allowed.but_also(&list) {
                    Ok(more) => allowed = more,
                    Err(e) => {
                        eprintln!("--allow {list}: {e}");
                        std::process::exit(2);
                    }
                }
            }
            // the worker of the service of Windows ( src/service.rs ): it comes back by itself after a restart
            "--autostart" => {
                let _ = AUTOSTART.set(());
            }
            // the relay: the meetings joined to this server, not taken by AdHoc RemoteDesk - a port of this computer, or address:port
            "--forward" => {
                let to = args.next().expect("--forward <port> or <address:port>, such as 3389 or 192.168.1.5:22");
                forward = Some(if to.bytes().all(|b| b.is_ascii_digit()) { format!("127.0.0.1:{to}") } else { to });
            }
            _ => {
                eprintln!("{}", help());
                std::process::exit(2);
            }
        }
    }
    let _ = ALLOWED.set(allowed);
    if direct && relay.is_some() {
        eprintln!("{}", tr!(ErrDirectRelay));
        std::process::exit(2);
    }
    if direct {
        let _ = DIRECT.set(());
    }
    let relay = relay.map(|given| {
        // the password or the key in the line of the relay, else --relay-password
        let (with, rest) = crate::relay::Relay::given(&given);
        let password = with.or(relay_password).unwrap_or_default();
        match crate::relay::Relay::of(&password, &rest) {
            Ok(relay) => {
                let _ = RELAY.set((relay.at.line(), password));
                relay
            }
            Err(e) => {
                eprintln!("{}", tr!(ErrRelay, crate::relay::pretty(&rest), e));
                std::process::exit(2);
            }
        }
    });
    // the way to another server: no session of AdHoc RemoteDesk here - no key, no token, no screen; the meetings go to the server named
    match (forward, relay) {
        (Some(to), Some(relay)) => {
            crate::relay::forward(relay, to);
            loop {
                std::thread::park(); // a relay that answered nothing: said; the window stays to read it
            }
        }
        (Some(_), None) => {
            eprintln!("{}", tr!(ErrForward));
            std::process::exit(2);
        }
        (None, relay) => run_session(listen, token, key_file, software, relay, relay_id, direct),
    }
}

/// The session of AdHoc RemoteDesk: the server of the page, the way the page comes by.
#[allow(clippy::too_many_arguments)]
fn run_session(listen: SocketAddr, token: Option<String>, key_file: PathBuf, software: bool, relay: Option<crate::relay::Relay>, relay_id: Option<[u8; 8]>, direct: bool) {

    let key_file = std::path::absolute(&key_file).unwrap_or(key_file); // a start as administrator begins in another folder
    let _ = LAUNCH.set((listen, key_file.clone(), software));
    // none given: the token kept beside the program, made at the first start - the line stays the same from start to start
    #[cfg(not(target_os = "android"))]
    let token = token.unwrap_or_else(crate::menu::kept_token);
    #[cfg(target_os = "android")]
    let token = token.unwrap_or_else(new_token);
    let secret = load_or_make_key(&key_file);
    let host_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| String::from("machine"));
    // what the line carries after #: the token, and the check of the key of the machine - the page checks the key against it before
    // the token goes, so the line alone tells the page it is this machine
    let pass = format!("{token}-{}", key_check(&crate::lib::x25519::public_key(&secret)));
    let _ = CONFIG.set(Config { token: token.clone(), host_name, secret });

    actor0::start::on_receive_d::Viewer_Hello.add(on_hello);
    actor0::working::on_receive_d::Viewer_TakeControl.add(on_take_control);
    crate::gen::session::OnEvent.add(on_event);
    crate::video::register();
    crate::input::register();
    crate::marks::register();
    crate::clipboard::register();
    crate::files::register();
    crate::browse::register();
    crate::audio::register();
    crate::resize::register();
    crate::elevate::register();
    crate::privacy::register();
    crate::catcher::register();
    crate::power::register();

    // the frames of the video are large: a buffer of 64 KiB takes a frame in fewer pieces
    crate::lib::network::engine::Engine::configure_shared(std::thread::available_parallelism().map(|n| n.get().min(4)).unwrap_or(2), 1 << 16);
    // a viewer that leaves - the page moves past the relay, or closes - leaves the frames queued for it unsent: no failure to tell
    // the user of this computer; every other error of a transmit goes to the console, as by default
    {
        use crate::lib::adhoc::connection::transmitter::on_error::{set_tx_handler, tx_to_console, TxOnError};
        set_tx_handler(|e, src, arg, ex| {
            if e != TxOnError::DiscardedOnClose {
                tx_to_console(e, src, arg, ex)
            }
        });
    }

    // started again as administrator, the host before may hold the port a moment longer: a few tries
    let mut tries = 0;
    let server = loop {
        let built = admission(crate::lib::network::TCP::server::Builder::new("adhoc-remotedesk", listen))
            .web_socket()
            .on_failure(crate::lib::network::failure::print_console())
            .on_connect(Arc::new(seat))
            .build();
        match built {
            Ok(server) => break server,
            Err(e) if tries < 50 && e.kind() == std::io::ErrorKind::AddrInUse => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => panic!("cannot listen on {listen}: {e}"),
        }
    };

    if crate::elevate::elevated_now() {
        tsay!("🛡️", News, AsAdministrator);
    }
    // the data channels of the pages - way 4, and the pages of the other ways that go direct, past the relay - come to a server of
    // their own on 127.0.0.1: the bytes of the session as they are, no WebSocket; its sessions are the ones of the other ways
    // every page that comes this way has the address of the bridge: no limit of one address, nor of its knocks
    let bridge = crate::lib::network::TCP::server::Builder::new("adhoc-remotedesk direct", SocketAddr::from((std::net::Ipv4Addr::LOCALHOST, 0)))
        .max_connections(MAX_CONNECTIONS)
        .on_failure(crate::lib::network::failure::print_console())
        .on_connect(Arc::new(seat))
        .build()
        .expect("the server of the direct way on 127.0.0.1");
    let bridged = bridge.local_addr().expect("the address of the direct way");
    // a page of the relay asks for the direct way at once: the STUN servers are asked now, not then
    crate::direct::allow_upgrade(bridged, token.clone(), relay.is_some());
    match relay {
        Some(relay) => crate::relay::start(relay, server.clone(), relay_id, pass), // the token and the check go in its line for the viewer
        None if direct => crate::direct::start(bridged, token, pass, listen),
        None => {
            // the line for the viewer: all it needs, the address, the port and after / the token and the check, in one piece. Not #:
            // WeChat takes it for a tag, and copies the line cut
            let port = listen.port();
            let in_network = here(listen).map(|ip| format!("{ip}:{port}/{pass}"));
            let unknown_here = format!("<address of this computer>:{port}/{pass}");
            let unknown_public = format!("<public address>:{port}/{pass}");
            /// The one line of the way chosen: in a frame and in the clipboard when its address is known; else the line to fill in.
            fn one(line: Option<&str>, unknown: &str) {
                match line {
                    Some(line) => crate::console::line_to_send(line),
                    None => {
                        crate::console::line_to_send(unknown);
                        tsay!("✏️", Warn, FillAddress);
                    }
                }
            }
            match crate::menu::chosen() {
                Some(crate::menu::Way::Here) => one(in_network.as_deref(), &unknown_here),
                // from the internet: the address it sees this computer at is asked of STUN
                Some(crate::menu::Way::Internet) => {
                    let from_internet = crate::direct::public_ip().map(|ip| format!("{ip}:{port}/{pass}"));
                    one(from_internet.as_deref(), &unknown_public);
                }
                // started from a console or a script: both lines, each for where it goes
                _ => {
                    tsay!("📨", News, SendOneOf);
                    tsay!("🏠", Good, LineNetwork, in_network.as_deref().unwrap_or(&unknown_here));
                    if listen.ip().is_unspecified() {
                        tsay!("🌍", Good, LineInternet, unknown_public, port);
                    }
                }
            }
            tsay!("👀", Wait, Waiting);
            crate::console::stay_awake();
        }
    }

    crate::filelog::start(!direct);
    watch_logins();
    let _bridge = bridge; // lives as long as the program
    loop {
        std::thread::park(); // the connections live on the threads of the transport
    }
}

/// The limits of the sockets a server takes in: the number of them, of one address, and how often one address knocks - before any of them
/// has said a word.
fn admission(builder: crate::lib::network::TCP::server::Builder) -> crate::lib::network::TCP::server::Builder {
    builder.max_connections(MAX_CONNECTIONS).max_per_address(MAX_PER_ADDRESS).accept_rate(ACCEPT_RATE, ACCEPT_WINDOW)
}

/// The sockets seated for `LOGIN_WAIT` of `now` that no viewer is on: they hold a place and say nothing.
fn unlogged(seated: &[(Weak<Connection>, Weak<ExternalConnection>, Instant)], audience: &[Arc<Connection>], now: Instant) -> Vec<Arc<ExternalConnection>> {
    seated
        .iter()
        .filter(|(_, _, at)| now.saturating_duration_since(*at) >= LOGIN_WAIT)
        .filter_map(|(c, e, _)| Some((c.upgrade()?, e.upgrade()?)))
        .filter(|(c, _)| !audience.iter().any(|v| Arc::ptr_eq(v, c)))
        .map(|(_, e)| e)
        .collect()
}

/// The thread that closes the sockets that do not log in: a viewer that connects and sends nothing, or never the right token, holds a
/// place of the server until the system takes it - this ends it.
fn watch_logins() {
    let _ = std::thread::Builder::new().name("logins".into()).spawn(|| loop {
        std::thread::sleep(Duration::from_secs(5));
        let seated = SEATED.lock().unwrap().clone();
        let late = unlogged(&seated, &viewers(), Instant::now());
        for ext in late {
            ext.abort();
        }
    });
}

/// The text of `--help`, and of a wrong option: the usage and the options, each with its words in the language ( src/lang ).
fn help() -> String {
    format!(
        "adhoc-remotedesk [--listen 0.0.0.0:8765] [--token <token>] [--key <file>] [--software] [--gdi] [--deny <what>] [--allow browse,modify] [--relay <the line of the relay> [--relay-password <16 characters>] [--forward <port> | <address:port>] | --direct] [--lang <code>]\n  --deny: {}\n  --allow: {}\n  token: {}\n  --software: {}\n  --gdi: {}\n  --relay: {}\n  --forward: {}\n  --direct: {}\n  --lang: {}",
        tr!(HelpDeny),
        tr!(HelpAllow),
        tr!(HelpToken),
        tr!(HelpSoftware),
        tr!(HelpGdi),
        tr!(HelpRelay),
        tr!(HelpForward),
        tr!(HelpDirect),
        tr!(HelpLang),
    )
}

/// The session of a socket of a page: seated, kept among the ones of the machine.
fn seat(ext: &Arc<ExternalConnection>) -> (Box<dyn crate::lib::adhoc::BytesDst>, Box<dyn crate::lib::adhoc::BytesSrc>) {
    let (connection, sink, source) = Connection::seat(ext);
    let mut seated = SEATED.lock().unwrap();
    seated.retain(|(c, _, _)| c.strong_count() > 0);
    seated.push((Arc::downgrade(&connection), Arc::downgrade(ext), Instant::now()));
    (sink, source)
}

/// A login: the token, at most `MAX_VIEWERS` viewers, no more than `MAX_FAILURES` wrong tokens in a row from one address.
fn on_hello(hello: &mut Viewer_Hello, conn: &Connection, _actor: &Actor0) {
    let config = CONFIG.get().expect("the machine is configured");
    // the name comes from the page: no line of the window is made by it ( src/filelog.rs )
    let name = crate::filelog::clean_name(&hello.client_name.clone().unwrap_or_default());
    let from = address_of(conn).map(|a| a.to_string()).unwrap_or_default();

    let deny = |reason: Reason, attempts_left: Option<u8>| {
        let mut denied = Machine_Denied::new(0);
        denied.set_reason(reason);
        match attempts_left {
            Some(n) => denied.set_attempts_left(n),
            None => denied.attempts_left_to_null(),
        }
        actor0::granting::transmitter::send_machine_denied(denied, conn);
    };

    let peer = Lockout::key(address_of(conn));
    if LOGINS.lock().unwrap().locked(peer, Instant::now()) {
        tsay!("⛔", Bad, RefusedLocked, name, from);
        return deny(Reason::HOST_OVERLOAD, None);
    }

    if !same(hello.token.as_deref().unwrap_or_default().as_bytes(), config.token.as_bytes()) {
        let left = LOGINS.lock().unwrap().failed(peer, Instant::now());
        tsayn!("⛔", Bad, left, RefusedTokenOne, RefusedTokenOther, name, from, left);
        return deny(Reason::AUTHENTICATION_FAILED, Some(left));
    }

    let Some(this) = arc_of(conn) else { return deny(Reason::UNEXPECTED, None) };
    LOGINS.lock().unwrap().succeeded(peer);
    {
        let mut audience = AUDIENCE.lock().unwrap();
        if audience.len() >= MAX_VIEWERS {
            drop(audience);
            tsay!("⛔", Bad, RefusedFull, name, from, MAX_VIEWERS);
            return deny(Reason::FULL, None);
        }
        // under the lock: no `Audience` of another change goes before the welcome - the state of the login sends none
        let mut welcome = Machine_Welcome::default();
        welcome.host_name = Some(config.host_name.clone());
        welcome.set_administrator(crate::elevate::elevated_now());
        welcome.set_phone(cfg!(target_os = "android")); // its page shows Back, Home, Recents and types text
        welcome.allowed = allowed().pack();
        welcome.set_autostart(autostart());
        // the page keeps them: to wake this machine through another one of its network
        match crate::power::lan() {
            Some(lan) => {
                welcome.mac = lan.mac;
                welcome.set_network(lan.network);
                welcome.set_network_bits(lan.bits);
            }
            None => {
                welcome.mac_to_null();
                welcome.network_to_null();
                welcome.network_bits_to_null();
            }
        }
        actor0::granting::transmitter::send_machine_welcome(std::sync::Arc::new(welcome), conn);
        audience.push(In { conn: this.clone(), name: name.clone() });
        // the viewer that comes in controls: it came to work - the one that controlled watches, and takes it back with a press
        if let Some(before) = CONTROLLER.swap(Some(this.clone())) {
            if let Some(v) = audience.iter().find(|v| Arc::ptr_eq(&v.conn, &before)) {
                crate::filelog::summary(&crate::filelog::Who::named(Arc::as_ptr(&before) as usize, &v.name), false);
            }
            crate::input::release_all();
            crate::audio::mic_off();
        }
        tsayn!("✅", Good, audience.len(), InControlsOne, InControlsOther, name, from, audience.len());
        announce(&audience);
        crate::privacy::control_changed(&mut audience.iter().map(|v| &*v.conn));
        crate::catcher::control_changed();
        crate::privacy::tell(&this);
    }
    // the sound is off till the viewer turns it on ( Viewer_AudioControl ): nobody is heard, nor sent sound, unasked
    // the codecs the page decodes; a page that says none decodes H.264 only
    crate::video::start(this, name, if hello.codecs_hasValue() { hello.codecs() } else { 1 });
}

/// The viewer takes the control: what the one before held goes up, its microphone stops.
fn on_take_control(_: &mut Viewer_TakeControl, conn: &Connection, _: &Actor0) {
    let audience = AUDIENCE.lock().unwrap();
    let Some(taker) = audience.iter().find(|v| std::ptr::eq(Arc::as_ptr(&v.conn), conn)) else { return };
    if controls(conn) {
        return;
    }
    if let Some(before) = CONTROLLER.swap(Some(taker.conn.clone())) {
        if let Some(v) = audience.iter().find(|v| Arc::ptr_eq(&v.conn, &before)) {
            crate::filelog::summary(&crate::filelog::Who::named(Arc::as_ptr(&before) as usize, &v.name), false);
        }
    }
    crate::input::release_all();
    crate::audio::mic_off();
    tsay!("🎮", News, TakesControl, taker.name);
    announce(&audience);
    crate::privacy::control_changed(&mut audience.iter().map(|v| &*v.conn));
    crate::catcher::control_changed();
}

fn on_event(conn: &Connection, e: Event) {
    if !e.is_close() {
        return;
    }
    crate::video::stop(conn);
    crate::audio::stop(conn);
    crate::files::stop(conn);
    crate::browse::stop(conn);
    let left = {
        let mut audience = AUDIENCE.lock().unwrap();
        audience.iter().position(|v| std::ptr::eq(Arc::as_ptr(&v.conn), conn)).map(|i| {
            let gone = audience.remove(i);
            let controlled = controls(conn);
            if controlled {
                // the one in longest takes the control; what the one that left held goes up
                CONTROLLER.store(audience.first().map(|v| v.conn.clone()));
                crate::input::release_all();
                crate::audio::mic_off();
                crate::privacy::control_changed(&mut audience.iter().map(|v| &*v.conn));
                crate::catcher::control_changed();
            }
            tsayn!("👋", Quiet, audience.len(), LeftOne, LeftOther, gone.name, audience.len());
            crate::filelog::summary(&crate::filelog::Who::named(conn as *const Connection as usize, &gone.name), true);
            announce(&audience);
            (controlled, audience.is_empty())
        })
    };
    // the mode of a display is changed out of the lock: it takes a while
    if let Some((controlled, nobody)) = left {
        crate::resize::left(conn, controlled, nobody);
    }
    SEATED.lock().unwrap().retain(|(c, _, _)| c.upgrade().is_some_and(|c| !std::ptr::eq(Arc::as_ptr(&c), conn)));
}

/// Tells every viewer how many watch and who controls, each as it sees it: under the lock of `AUDIENCE`, so they go in the order of the
/// changes.
fn announce(audience: &[In]) {
    let controller = CONTROLLER.load();
    let is_controller = |v: &In| controller.as_ref().is_some_and(|c| Arc::ptr_eq(c, &v.conn));
    let name = audience.iter().find(|v| is_controller(v)).map(|v| v.name.as_str()).unwrap_or_default();
    for v in audience {
        let mut told = Machine_Audience::default();
        told.set_watchers(audience.len() as u8);
        told.set_yours(is_controller(v));
        told.controller = Some(name.to_owned());
        told.set_no_input(!crate::os::input::taken());
        actor0::working::transmitter::send_machine_audience(told, &v.conn);
    }
}

/// The machine began or stopped taking input ( a phone: its user turned the control on or off ): every viewer is told.
#[allow(dead_code)] // of a phone only: a computer always takes it
pub fn input_changed() { announce(&AUDIENCE.lock().unwrap()); }

/// The `Arc` of a connection a handler sees by reference: it was seated by `on_connect`.
fn arc_of(conn: &Connection) -> Option<Arc<Connection>> {
    SEATED.lock().unwrap().iter().filter_map(|(c, _, _)| c.upgrade()).find(|c| std::ptr::eq(Arc::as_ptr(c), conn))
}

fn address_of(conn: &Connection) -> Option<SocketAddr> {
    SEATED.lock().unwrap().iter().find(|(c, _, _)| c.upgrade().is_some_and(|c| std::ptr::eq(Arc::as_ptr(&c), conn))).and_then(|(_, e, _)| e.upgrade()?.remote())
}

/// Equal bytes, in a time that does not depend on where they differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// The letters and digits of the token and the check: none mistaken for another, 5 bits each.
const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// A token of 20 characters, 100 bits: kept for good beside the program ( src/menu.rs ).
pub fn fresh_token() -> String { new_token() }

/// A token of 20 characters, 100 bits, of letters and digits that are not mistaken for one another.
fn new_token() -> String {
    let mut bytes = [0u8; 20];
    getrandom::fill(&mut bytes).expect("the random numbers of the system");
    bytes.iter().map(|b| ALPHABET[(*b & 31) as usize] as char).collect()
}

/// The check of the key of the machine its line carries after the token and `-`: 8 characters of `ALPHABET`, the first 40 bits of the
/// SHA-256 of `public`. Another machine answering at the address would have to find a key of the same 40 bits - while the line is on
/// its way. The page checks it in src/worker/session.ts, as `keyCheck`.
pub fn key_check(public: &[u8; 32]) -> String {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(public);
    let bits = u64::from_be_bytes([0, 0, 0, h[0], h[1], h[2], h[3], h[4]]);
    (0..8).rev().map(|i| ALPHABET[(bits >> (i * 5) & 31) as usize] as char).collect()
}

/// The secret key of Noise from `file` ( 64 hex digits ); a new one, written there, when there is none.
fn load_or_make_key(file: &Path) -> [u8; 32] {
    if let Ok(text) = std::fs::read_to_string(file) {
        let text = text.trim();
        if text.len() == 64 && text.is_ascii() {
            let mut key = [0u8; 32];
            if (0..32).all(|i| u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).map(|b| key[i] = b).is_ok()) {
                return key;
            }
        }
        panic!("{} is not a key of 64 hex digits", file.display());
    }
    let (secret, _) = crate::lib::x25519::keypair();
    write_secret(file, secret.iter().map(|b| format!("{b:02x}")).collect::<String>().as_bytes()).unwrap_or_else(|e| panic!("cannot write {}: {e}", file.display()));
    secret
}

/// A file of secrets - the key, the token, the settings that keep it: read by its owner alone where the system has modes, whether the
/// file is new or was there before; on Windows, where the service keeps it, by the system and the administrators alone - set before
/// the first byte is written. Nobody else of the computer has any use of it.
pub(crate) fn write_secret(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut open = options.open(file)?;
    #[cfg(unix)]
    open.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?; // a file made before, with other modes
    #[cfg(windows)]
    crate::os::service::protect_if_service(file)?;
    open.write_all(bytes)
}

/// The address of this computer in its network, for the line of the viewer: the one `listen` names, else the one the system would
/// send from to the internet - a socket of UDP connected, nothing sent. None - no network.
fn here(listen: SocketAddr) -> Option<std::net::IpAddr> {
    if !listen.ip().is_unspecified() {
        return Some(listen.ip());
    }
    here_ip()
}

/// The address the system would send from to the internet: a socket of UDP connected, nothing sent. None - no network.
pub fn here_ip() -> Option<std::net::IpAddr> {
    let udp = crate::lib::network::sockets::udp((std::net::Ipv4Addr::UNSPECIFIED, 0).into()).ok()?;
    udp.connect(("192.0.2.1", 9)).ok()?; // TEST-NET-1: only the route is looked up
    Some(udp.local_addr().ok()?.ip()).filter(|ip| !ip.is_unspecified())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The check of a key: the same as the page makes of it ( src/worker/session.ts ), and as SHA-256 says.
    #[test]
    fn the_check_of_a_key() {
        assert_eq!(key_check(&core::array::from_fn(|i| i as u8)), "NNG64LMG");
    }

    /// `--deny`: the names it takes, back as it wrote them; a name of none is refused.
    #[test]
    fn what_the_viewers_may_do() {
        assert_eq!(Allowed::but("").unwrap(), Allowed::ALL);
        let some = Allowed::but("files, restart,privacy").unwrap();
        assert!(some.input && some.clipboard && some.sound && some.microphone);
        assert!(!some.files && !some.privacy && !some.restart);
        assert_eq!(some.denied(), "files,privacy,restart");
        assert_eq!(Allowed::but(&some.denied()).unwrap(), some);
        assert!(Allowed::but("keyboard").is_err());
    }

    /// `--allow`: browse and modify are off until they are named, `--deny` does not touch them, the names come back as they were written.
    #[test]
    fn what_is_let_only_when_named() {
        assert!(!Allowed::ALL.browse && !Allowed::but("files").unwrap().browse);
        assert!(!Allowed::ALL.modify && !Allowed::but("files").unwrap().modify);
        let on = Allowed::ALL.but_also(" browse ").unwrap();
        assert!(on.browse && !on.modify && on.input && on.files);
        assert_eq!((on.granted().as_str(), on.denied().as_str()), ("browse", ""));
        assert_eq!(Allowed::ALL.but_also(&on.granted()).unwrap(), on);
        assert_eq!(Allowed::ALL.granted(), "");
        assert_eq!(Allowed::ALL.but_also("").unwrap(), Allowed::ALL);
        assert!(Allowed::ALL.but_also("files").is_err());
        assert!(Allowed::but("browse").is_err() && Allowed::but("modify").is_err()); // --deny takes the old names only
        // modify: alone, together with browse, twice, in either order
        let both = Allowed::ALL.but_also("browse,modify").unwrap();
        assert!(both.browse && both.modify);
        assert_eq!(both.granted(), "browse,modify");
        assert_eq!(Allowed::ALL.but_also("modify, browse").unwrap(), both);
        assert_eq!(Allowed::ALL.but_also("modify").unwrap().but_also("browse").unwrap(), both);
        assert_eq!(Allowed::ALL.but_also(&both.granted()).unwrap(), both);
        let only = Allowed::ALL.but_also("modify").unwrap();
        assert!(only.modify && !only.browse);
        assert_eq!(only.granted(), "modify");
        assert!(Allowed::ALL.but_also("browse,delete").is_err());
        // what the page is told: the bits of the pack
        let told = both.pack();
        assert!(told.browse() && told.modify() && told.files() && told.input());
        let told = only.pack();
        assert!(!told.browse() && told.modify());
        assert!(!Allowed::ALL.pack().modify() && !Allowed::ALL.pack().browse());
        assert_eq!(told.Value & 0x180, 0x100); // browse 0x80, modify 0x100
    }

    /// Wrong tokens are counted for each address: one that guesses is shut out for a minute, another is not, and the owner at the same
    /// address is let in again when it is over. All the addresses together have a cap too.
    #[test]
    fn the_lockout_is_of_an_address() {
        let (thief, owner) = (Lockout::key(Some("203.0.113.7:5000".parse().unwrap())), Lockout::key(Some("198.51.100.2:6000".parse().unwrap())));
        assert_ne!(thief, owner);
        let mut l = Lockout::new();
        let t0 = Instant::now();
        assert!(!l.locked(thief, t0));
        for i in 1..=MAX_FAILURES {
            assert_eq!(l.failed(thief, t0), MAX_FAILURES - i);
        }
        assert!(l.locked(thief, t0 + Duration::from_secs(10)));
        assert!(!l.locked(owner, t0 + Duration::from_secs(10)), "another address is shut out with it");
        assert!(!l.locked(thief, t0 + LOCKOUT + Duration::from_secs(1)), "the lockout does not end");
        // a right token forgets the wrong ones
        l.failed(owner, t0);
        l.succeeded(owner);
        assert_eq!(l.failed(owner, t0), MAX_FAILURES - 1);
        // the wrong tokens that were long ago are not counted
        let mut l = Lockout::new();
        for _ in 0..MAX_FAILURES - 1 {
            l.failed(thief, t0);
        }
        assert_eq!(l.failed(thief, t0 + FORGET + Duration::from_secs(1)), MAX_FAILURES - 1);
        // IPv6: the hosts of one /64 are one address; a mapped IPv4 address is the IPv4 one
        let v6 = |a: &str| Lockout::key(Some(format!("[{a}]:1").parse().unwrap()));
        assert_eq!(v6("2001:db8:1:2::1"), v6("2001:db8:1:2:ffff::9"));
        assert_ne!(v6("2001:db8:1:2::1"), v6("2001:db8:1:3::1"));
        assert_eq!(v6("::ffff:203.0.113.7"), thief);
        assert_eq!(Lockout::key(None), 0);
    }

    /// Wrong tokens from many addresses fill the cap of all of them: then nobody is let in, until the minute is over; and the table of the
    /// addresses does not grow without end.
    #[test]
    fn the_lockout_of_all_and_its_table() {
        let mut l = Lockout::new();
        let t0 = Instant::now();
        for i in 0..MAX_FAILURES_ALL as u128 {
            l.failed(1000 + i, t0);
        }
        assert!(l.locked(7, t0 + Duration::from_secs(1)));
        assert!(!l.locked(7, t0 + LOCKOUT + Duration::from_secs(1)));
        let mut l = Lockout::new();
        for i in 0..(MAX_TRACKED * 3) as u128 {
            l.failed(i, t0 + Duration::from_secs(i as u64 / 100));
        }
        assert!(l.by.as_ref().unwrap().len() <= MAX_TRACKED);
    }

    /// The server takes no more than `MAX_PER_ADDRESS` sockets of one address, `MAX_CONNECTIONS` of all, and `ACCEPT_RATE` knocks of one
    /// address in `ACCEPT_WINDOW`: the rest are turned away before they say a word.
    #[test]
    fn a_crowd_from_one_address_is_turned_away() {
        let build = || admission(crate::lib::network::TCP::server::Builder::new("test crowd", (std::net::Ipv4Addr::LOCALHOST, 0))).admission.expect("limits");
        let (a, b): (SocketAddr, SocketAddr) = ("203.0.113.7:1000".parse().unwrap(), "198.51.100.2:1000".parse().unwrap());
        // of one address: the 17th is turned away, another address is not, a place given back is taken again
        let limits = build();
        let taken: Vec<Option<bool>> = (0..MAX_PER_ADDRESS + 3).map(|_| limits.admit(a, 0)).collect();
        assert!(taken[..MAX_PER_ADDRESS].iter().all(|t| t.is_some()), "{taken:?}");
        assert!(taken[MAX_PER_ADDRESS..].iter().all(|t| t.is_none()), "{taken:?}");
        assert!(limits.admit(b, 0).is_some());
        assert_eq!(limits.turned_away().2, 3);
        limits.closed(a);
        assert!(limits.admit(a, 0).is_some());
        // of all: the machine is full
        let limits = build();
        assert!(limits.admit(a, MAX_CONNECTIONS - 1).is_some());
        assert!(limits.admit(b, MAX_CONNECTIONS).is_none());
        assert_eq!(limits.turned_away().0, 1);
        // how often one address knocks: the sockets that came and went still count
        let limits = build();
        let knocks = (0..ACCEPT_RATE + 5).filter(|_| limits.admit(a, 0).map(|counted| counted.then(|| limits.closed(a))).is_none()).count();
        assert_eq!(knocks, 5);
        assert_eq!(limits.turned_away().1, 5);
    }

    /// Sockets that never log in are found by their time; the ones gone are not.
    #[test]
    fn the_sockets_that_do_not_log_in() {
        let now = Instant::now();
        let gone = [(Weak::new(), Weak::new(), now.checked_sub(LOGIN_WAIT * 2).unwrap_or(now))];
        assert!(unlogged(&gone, &[], now).is_empty());
    }

    /// The secrets of a host that starts the next one go in a file for its owner, are read once, and the file is gone.
    #[test]
    fn secrets_are_handed_over_in_a_file() {
        assert!(hand_over("").is_none());
        let file = hand_over("token = abc123\nrelay_password = p w\n").expect("a file");
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&file).unwrap().permissions()) & 0o077, 0);
        let read = take_handoff(&file);
        assert_eq!(read, vec![("token".to_string(), "abc123".to_string()), ("relay_password".to_string(), "p w".to_string())]);
        assert!(!file.exists());
        drop_handoff(); // the file is gone: nothing to remove, no panic
        assert!(take_handoff(&file).is_empty());
        let again = hand_over("token = x").unwrap();
        drop_handoff();
        assert!(!again.exists());
    }

    /// The file of the key is written for its owner alone where the system has modes, and read back as it was.
    #[test]
    fn the_key_is_kept_for_its_owner() {
        let file = std::env::temp_dir().join(format!("adhoc-remotedesk-key-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let hex: String = (0..32u8).map(|b| format!("{:02x}", b * 7)).collect();
        write_secret(&file, hex.as_bytes()).unwrap();
        // the file is there, so no new key is made: the random numbers of the machine are not needed
        let read = load_or_make_key(&file);
        assert_eq!(read, core::array::from_fn::<u8, 32, _>(|i| i as u8 * 7));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&file).unwrap().permissions()) & 0o077, 0);
        // written again, shorter: nothing of the old text is left
        write_secret(&file, b"x").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"x");
        let _ = std::fs::remove_file(&file);
    }
}
