// The start of the program by a double click: no arguments, a window of its own. The user of the machine is asked how the viewer
// will reach it - a number to press, the key alone, never an option to type - and the answer becomes the arguments a start from a
// console takes, so all that follows is the same. The answer is kept beside the program ( adhoc-remotedesk.settings ): the next start offers
// it on Enter.
//
// Typed is only what cannot be chosen: the relay, one line with its password and port, the first time. Started with arguments, or without a
// console to ask in ( a service, a script ), the program does as it is told and asks nothing. On a phone the app is the menu
// ( `given` ): the questions below are of a computer only.
#![cfg_attr(target_os = "android", allow(dead_code, unused_imports))]

use crate::console::paint;
use crossterm::style::Color;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::thread::{self, ThreadId};

/// How the viewer reaches the machine: the ways of the README.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// ① in this network
    Here,
    /// ② from the internet: the machine or its router has a public address
    Internet,
    /// ③ through a relay of AdHoc Relay
    Relay,
    /// ④ straight, nothing set up
    Direct,
}

/// The way chosen in the menu; None - started with arguments.
static CHOSEN: OnceLock<Way> = OnceLock::new();

/// The thread the menu asked on: a failure there leaves the window open until Enter, so the user reads why.
static ASKED_ON: OnceLock<ThreadId> = OnceLock::new();

pub fn chosen() -> Option<Way> { CHOSEN.get().copied() }

/// The way and the arguments the app of a phone made of what its user chose there: it is the menu of a phone.
#[cfg(target_os = "android")]
static GIVEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[cfg(target_os = "android")]
pub fn given(way: Way, args: Vec<String>) {
    let _ = CHOSEN.set(way);
    *GIVEN.lock().unwrap() = args;
}

/// The arguments the app of a phone gave.
#[cfg(target_os = "android")]
pub fn arguments() -> Vec<String> { std::mem::take(&mut *GIVEN.lock().unwrap()) }

/// The arguments of the program: as given; or, started by a double click, what the menu makes of the answer.
#[cfg(not(target_os = "android"))]
pub fn arguments() -> Vec<String> {
    let given: Vec<String> = std::env::args().skip(1).collect();
    // the service of Windows ( src/win/service.rs ): run by the system; its worker; made and removed as administrator
    #[cfg(windows)]
    match given.first().map(String::as_str) {
        Some("--service") => {
            if let Err(e) = crate::os::service::run() {
                eprintln!("{e}: --service is for the service manager of Windows");
            }
            std::process::exit(0);
        }
        Some("--install") => std::process::exit(match crate::os::service::install() {
            Ok(_) => 0,
            Err(e) => {
                service_log(&format!("not installed: {e}"));
                1
            }
        }),
        Some("--uninstall") => std::process::exit(match crate::os::service::uninstall() {
            Ok(()) => 0,
            Err(e) => {
                service_log(&format!("not removed: {e}"));
                1
            }
        }),
        Some("--worker") => return worker_arguments(),
        _ => {}
    }
    crate::console::banner();
    if !given.is_empty() || !io::stdin().is_terminal() {
        return given;
    }
    let _ = ASKED_ON.set(thread::current().id());
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        if ASKED_ON.get() == Some(&thread::current().id()) {
            wait_to_close();
        }
    }));
    let (way, args) = ask(&mut io::stdin().lock(), true, &Kept::file());
    let _ = CHOSEN.set(way);
    args
}

/// The token of a start given none: the one kept beside the program, made and kept at the first start - so the line of the viewer
/// stays the same from start to start, after a restart of the computer too. Not kept - the folder takes no file -: a new one, said.
#[cfg(not(target_os = "android"))]
pub fn kept_token() -> String { token_in(&Kept::file()) }

/// The token kept in `file`; none there - a new one, kept in it.
fn token_in(file: &std::path::Path) -> String {
    let mut kept = Kept::load(file);
    if let Some(token) = kept.token {
        return token;
    }
    let token = crate::session::fresh_token();
    kept.token = Some(token.clone());
    kept.save(file);
    token
}

/// What the user of a window opened by a double click needs before it closes: the time to read it.
pub fn wait_to_close() {
    if CHOSEN.get().is_none() {
        return;
    }
    print!("\n {}", paint("Press Enter to close this window.", Color::Cyan, false));
    let _ = io::stdout().flush();
    let _ = io::stdin().lock().read_line(&mut String::new());
    std::process::exit(1);
}

/// The ways as the menu shows them: the sign, the name, a word on when.
const WAYS: [(&str, &str, &str); 4] = [
    ("🏠", "From this network", "the same home or office"),
    ("🌍", "From the internet", "this computer or its router has a public address"),
    ("🤝", "Relay", "AdHoc Relay on a router of yours"),
    ("⚡", "Direct", "nothing to set up"),
];

/// What the relay of way 3 is a relay to, as the menu offers it: the sign, the name, a word on it.
const RELAYS: [(&str, &str, &str); 3] = [
    ("🖥️", "AdHoc RemoteDesk", "the page of AdHoc RemoteDesk, as on the other ways"),
    ("🪟", "Windows Remote Desktop", "Remote Desktop Connection ( mstsc ): a long, strong password on the account is a must"),
    ("🔌", "Another port", "of this computer or of its network: you type which"),
];

/// The questions, answered from `input` - the keys of the console, when `keys`; what is kept, in `file`. The way chosen, and the
/// arguments it makes.
fn ask(input: &mut dyn BufRead, keys: bool, file: &std::path::Path) -> (Way, Vec<String>) {
    let mut kept = Kept::load(file);
    #[cfg(windows)]
    if keys && crate::os::service::installed() {
        say!("⚙️", Warn, "The service runs this program already, from {}: it starts with Windows. Press 5 to see its settings, or to turn it off", crate::os::service::folder().display());
    }
    let show = |kept: &Kept| {
        say!("🧭", News, "How will the viewer reach this computer?");
        println!();
        for (i, (sign, name, when)) in WAYS.iter().enumerate() {
            let when = match (i, &kept.relay) {
                (2, Some(r)) => format!("AdHoc Relay: {}", crate::relay::pretty(r)),
                _ => when.to_string(),
            };
            println!("    {}  {sign}  {}{}", paint(i + 1, Color::Yellow, true), paint(format!("{name:<20}"), Color::White, true), paint(when, Color::DarkGrey, false));
        }
        println!("    {}  ⚙️  {}{}", paint(5, Color::Yellow, true), paint(format!("{:<20}", "Settings"), Color::White, true), paint("what the viewer may do · start with Windows · new token", Color::DarkGrey, false));
        println!();
        print!(" {} ", match kept.way {
            Some(w) => paint(format!("Press 1, 2, 3 or 4 · Enter: {} as last time ›", w as u8 + 1), Color::Cyan, false),
            None => paint("Press 1, 2, 3 or 4 ›", Color::Cyan, false),
        });
    };
    show(&kept);
    // the key is the answer: nothing to press after it
    let way = loop {
        let last = kept.way;
        match press(input, keys) {
            None => std::process::exit(0),
            Some('1') => break Way::Here,
            Some('2') => break Way::Internet,
            Some('3') => break Way::Relay,
            Some('4') => break Way::Direct,
            Some('5') => {
                println!();
                settings(input, keys, &mut kept, file);
                show(&kept);
            }
            Some('\n') if last.is_some() => break last.unwrap(),
            _ => {}
        }
    };
    let (sign, name, _) = WAYS[way as usize];
    println!("{}", paint(format!("{}  {sign} {name}", way as u8 + 1), Color::Green, true));
    let mut args = Vec::new();
    match way {
        Way::Here | Way::Internet => {}
        Way::Direct => args.push(String::from("--direct")),
        Way::Relay => {
            // what the relay is the way to: AdHoc RemoteDesk, Windows Remote Desktop, or a port typed
            say!("🤝", News, "Use AdHoc Relay as the way to:");
            for (i, (sign, name, about)) in RELAYS.iter().enumerate() {
                println!("    {}  {sign}  {}{}", paint(i + 1, Color::Yellow, true), paint(format!("{name:<27}"), Color::White, true), paint(about, Color::DarkGrey, false));
            }
            let last = kept.relay_to;
            print!(" {} ", match last {
                Some(r) => paint(format!("Press 1, 2 or 3 · Enter: {} as last time ›", r + 1), Color::Cyan, false),
                None => paint("Press 1, 2 or 3 ›", Color::Cyan, false),
            });
            let to = loop {
                match press(input, keys) {
                    None => std::process::exit(0),
                    Some(c @ '1'..='3') => break c as u8 - b'1',
                    Some('\n') if last.is_some() => break last.unwrap(),
                    _ => {}
                }
            };
            let (sign, name, _) = RELAYS[to as usize];
            println!("{}", paint(format!("{}  {sign} {name}", to + 1), Color::Green, true));
            let mut line = |prompt: &str| line(input, prompt);
            let forward = match to {
                0 => None,
                1 => Some(format!("127.0.0.1:{}", crate::relay::MSTSC)),
                _ => Some(loop {
                    let typed = match &kept.forward {
                        Some(f) => line(&format!("Which port: of this computer, such as 22, or address:port of its network - Enter for {f}: ")),
                        None => line("Which port: of this computer, such as 22, or address:port of its network: "),
                    };
                    let typed = if typed.is_empty() { kept.forward.clone().unwrap_or_default() } else { typed };
                    if let Some(to) = target(&typed) {
                        break to;
                    }
                    say!("💡", Warn, "A port, such as 22 or 5900, or an address and a port, such as 192.168.1.5:80");
                }),
            };
            say!("💤", Warn, "To connect later, this computer must stay on and awake: asleep, it lets nobody in");
            // the relay and its password or key - of the relay, of a fixed port, of a user -, as its owner gave them: in one line, as the
            // page of AdHoc Relay copies it, or apart: kept, offered on Enter. The relay is kept without its key, from the first 👉 or 🌐
            // on, the ports put in, with its emoji, as it is shown; in memory and in the arguments in the signs of the keyboard - 👉 >, 🌐 @
            let (point, with) = loop {
                let typed = match &kept.relay {
                    Some(r) => line(&format!("The relay - Enter for {}: ", crate::relay::pretty(r))),
                    None => line("The relay, as its owner gave it: "),
                };
                let typed = if typed.is_empty() { kept.relay.clone().unwrap_or_default() } else { typed };
                let (with, rest) = crate::relay::Relay::given(&typed);
                if let Ok(at) = crate::relay::Relay::place(&rest) {
                    break (at.line(), with.filter(|k| crate::relay::Relay::of(k, "router").is_ok()));
                }
                say!("💡", Warn, "As its owner gave it - such as Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉, or Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉 for a relay whose address is read there - or a name or an address, and :port when its owner gave one");
            };
            let same_point = kept.relay.as_deref() == Some(point.as_str());
            let password = if let Some(p) = with { p } else { loop {
                let typed = match (&kept.relay_password, same_point) {
                    (Some(_), true) => line("Its password or key, 16 characters - Enter for the same as last time: "),
                    _ => line("Its password or key, 16 characters: "),
                };
                let password = if typed.is_empty() && same_point { kept.relay_password.clone().unwrap_or_default() } else { typed };
                if crate::relay::Relay::of(&password, &point).is_ok() {
                    break password;
                }
                say!("💡", Warn, "The password or the key of a relay is 16 letters and digits, as its owner gave it");
            } };
            args.extend([String::from("--relay"), point.clone(), String::from("--relay-password"), password.clone()]);
            if let Some(f) = &forward {
                args.extend([String::from("--forward"), f.clone()]);
            }
            kept.relay = Some(point);
            kept.relay_password = Some(password);
            kept.relay_to = Some(to);
            if to == 2 {
                kept.forward = forward;
            }
        }
    }
    kept.way = Some(way);
    kept.save(file);
    let denied = kept.allowed.denied();
    if !denied.is_empty() {
        args.extend([String::from("--deny"), denied]);
    }
    println!();
    (way, args)
}

/// What the user of the machine lets the viewers do, and - on Windows - the service: each a number to switch, Enter back.
fn settings(input: &mut dyn BufRead, keys: bool, kept: &mut Kept, file: &std::path::Path) {
    const WHAT: [&str; 7] = [
        "Control: the keyboard, the mouse, touch",
        "Clipboard: text, pictures and files both ways",
        "Files both ways",
        "Hear the sound of this computer",
        "Speak through the speakers of this computer",
        "Privacy: this screen black, this mouse and keyboard off",
        "Restart this computer",
    ];
    loop {
        say!("⚙️", News, "What the viewer may do:");
        for (i, what) in WHAT.iter().enumerate() {
            println!("    {}  {}  {what}", paint(i + 1, Color::Yellow, true), if kept.allowed.get(i) { "✅" } else { "⛔" });
        }
        #[cfg(windows)]
        let service = crate::os::service::installed();
        #[cfg(windows)]
        println!(
            "    {}  {}  Start with Windows: a service lets you in after a restart and at the login screen, nobody there",
            paint(8, Color::Yellow, true),
            if service { "✅" } else { "⬜" }
        );
        println!("    {}  🔑  New token: the lines given before let nobody in", paint(9, Color::Yellow, true));
        print!(" {} ", paint("Press a number · Enter: back ›", Color::Cyan, false));
        match press(input, keys) {
            None => std::process::exit(0),
            Some('\n') => {
                println!();
                return;
            }
            Some(c @ '1'..='7') => {
                let i = (c as u8 - b'1') as usize;
                kept.allowed.set(i, !kept.allowed.get(i));
                kept.save(file);
                println!("{}", paint(format!("{c}  {}", WHAT[i]), Color::Green, true));
                // the service keeps a copy of the settings in its folder: made anew when it is made
                #[cfg(windows)]
                if service {
                    say!("💡", Warn, "The service takes it when you turn it off and on again with 8");
                }
            }
            #[cfg(windows)]
            Some('8') => {
                println!();
                if service { turn_off_service() } else { turn_on_service(kept, file) }
            }
            // the token kept for good, made anew: each line given before has the old one
            Some('9') => {
                kept.token = Some(crate::session::fresh_token());
                kept.save(file);
                println!("{}", paint("9  🔑 New token", Color::Green, true));
                say!("✅", Good, "A new token: the lines given before let nobody in. The program shows the new line at its next start");
                // the service keeps a copy of the settings in its folder: made anew when it is made
                #[cfg(windows)]
                if service {
                    say!("💡", Warn, "The service takes it when you turn it off and on again with 8");
                }
            }
            _ => println!(),
        }
    }
}

/// The service is made, as administrator: the user confirms it. It takes the token kept, so the line stays the same; this program
/// then ends - the service runs it.
#[cfg(windows)]
fn turn_on_service(kept: &mut Kept, file: &std::path::Path) {
    let Some(way) = kept.way else {
        return say!("💡", Warn, "Choose the way first - 1, 2, 3 or 4 - and start once: the service then starts that way");
    };
    if way == Way::Direct {
        say!("💡", Warn, "Way 4 with two lines needs somebody here to paste the line of the page: the service takes only its one line");
    }
    if kept.token.is_none() {
        kept.token = Some(crate::session::fresh_token());
    }
    kept.save(file);
    say!("🛡️", Wait, "Confirm it on the screen: the service is made as administrator");
    let line_file = crate::os::service::folder().join("adhoc-remotedesk.line");
    let _ = std::fs::remove_file(&line_file);
    match crate::os::rights::relaunch(&[String::from("--install")]) {
        Ok(()) => {
            say!("⏳", Wait, "The service starts the program…");
            // the worker of the service writes its line once it is out: shown here, in a frame, and in the clipboard
            for _ in 0..60 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if let Some(line) = std::fs::read_to_string(&line_file).ok().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()) {
                    say!("✅", Good, "The service runs the program now: it starts with Windows, and lets you in after a restart. Its line stays the same:");
                    crate::console::line_to_send(&line);
                    wait_then_exit();
                }
            }
            say!("⚠️", Bad, "The service gave no line: see adhoc-remotedesk-service.log in {}", crate::os::service::folder().display());
        }
        Err(crate::os::rights::Refused::Declined) => say!("🛡️", Warn, "Not confirmed: no service"),
        Err(crate::os::rights::Refused::Failed(e)) => say!("🛡️", Bad, "The service cannot be made: {e}"),
    }
}

#[cfg(windows)]
fn turn_off_service() {
    say!("🛡️", Wait, "Confirm it on the screen: the service is removed as administrator");
    match crate::os::rights::relaunch(&[String::from("--uninstall")]) {
        Ok(()) => {
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if !crate::os::service::installed() {
                    return say!("✅", Good, "The service is removed: the program no longer starts with Windows");
                }
            }
            say!("⚠️", Bad, "The service is still there: see adhoc-remotedesk-service.log in {}", crate::os::service::folder().display());
        }
        Err(crate::os::rights::Refused::Declined) => say!("🛡️", Warn, "Not confirmed: the service stays"),
        Err(crate::os::rights::Refused::Failed(e)) => say!("🛡️", Bad, "The service cannot be removed: {e}"),
    }
}

#[cfg(windows)]
fn wait_then_exit() -> ! {
    print!("\n {}", paint("Press Enter to close this window: the service goes on without it.", Color::Cyan, false));
    let _ = io::stdout().flush();
    let _ = io::stdin().lock().read_line(&mut String::new());
    std::process::exit(0);
}

/// A line of the service and of its making, into its log beside the program.
#[cfg(windows)]
fn service_log(text: &str) {
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf)) {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("adhoc-remotedesk-service.log")) {
            let _ = writeln!(f, "install: {text}");
        }
    }
}

/// The arguments of the worker of the service: what the menu would make of the answers kept, with nobody to ask - the same way, the
/// same relay, the token kept for good, what the viewer may not do.
#[cfg(windows)]
fn worker_arguments() -> Vec<String> {
    let kept = Kept::load(&Kept::file());
    let mut args = Vec::new();
    // the way chosen, as the menu would: the program prints the one line of that way - into adhoc-remotedesk.line, the menu shows it
    let way = kept.way.unwrap_or(Way::Here);
    let _ = CHOSEN.set(way);
    match way {
        Way::Here | Way::Internet => {}
        Way::Direct => args.push(String::from("--direct")),
        Way::Relay => {
            if let (Some(relay), Some(password)) = (&kept.relay, &kept.relay_password) {
                args.extend([String::from("--relay"), relay.clone(), String::from("--relay-password"), password.clone()]);
                match kept.relay_to {
                    Some(1) => args.extend([String::from("--forward"), format!("127.0.0.1:{}", crate::relay::MSTSC)]),
                    Some(2) => {
                        if let Some(f) = &kept.forward {
                            args.extend([String::from("--forward"), f.clone()]);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if let Some(token) = &kept.token {
        args.extend([String::from("--token"), token.clone()]);
    }
    let denied = kept.allowed.denied();
    if !denied.is_empty() {
        args.extend([String::from("--deny"), denied]);
    }
    args.push(String::from("--autostart"));
    args
}

/// Where a relay goes, of what the user typed: a port alone - of this computer -, or address:port. None - neither.
fn target(typed: &str) -> Option<String> {
    let typed = typed.trim();
    if let Ok(port) = typed.parse::<u16>() {
        return (port != 0).then(|| format!("127.0.0.1:{port}"));
    }
    let (host, port) = typed.rsplit_once(':')?;
    (!host.is_empty() && !host.contains(' ') && port.parse::<u16>().is_ok_and(|p| p != 0)).then(|| typed.to_string())
}

/// The key pressed: of the console, when `keys`; else the next character of `input` ( '\n' - Enter ). None - the input is over.
fn press(input: &mut dyn BufRead, keys: bool) -> Option<char> {
    if keys {
        return crate::console::key();
    }
    let mut b = [0u8];
    loop {
        if input.read(&mut b).ok()? == 0 {
            return None;
        }
        if b[0] != b'\r' {
            return Some(b[0] as char);
        }
    }
}

/// A line the user typed, trimmed; the end of the input - the window is closing.
fn line(input: &mut dyn BufRead, prompt: &str) -> String {
    print!(" {} ", paint(prompt, Color::Cyan, false));
    let _ = io::stdout().flush();
    let mut s = String::new();
    if input.read_line(&mut s).unwrap_or(0) == 0 {
        std::process::exit(0);
    }
    s.trim().to_string()
}

/// What the menu keeps beside the program: the last way, the relay and its password, what it is a relay to and the port
/// typed for it, the token. Lines `key = value`.
struct Kept {
    way:            Option<Way>,
    /// the line of the relay without its key, as `relay::Where::line` makes it
    relay:          Option<String>,
    relay_password: Option<String>,
    /// 0 - AdHoc RemoteDesk, 1 - Windows Remote Desktop, 2 - the port typed
    relay_to:       Option<u8>,
    forward:        Option<String>,
    /// The token kept for good: made at the first start - the line stays the same from start to start; Settings, 9 - a new one.
    token:          Option<String>,
    /// What the viewers may do.
    allowed:        crate::session::Allowed,
}

impl Kept {
    fn file() -> PathBuf {
        std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("adhoc-remotedesk.settings"))).unwrap_or_else(|| PathBuf::from("adhoc-remotedesk.settings"))
    }

    fn load(file: &std::path::Path) -> Self {
        let mut kept = Kept { way: None, relay: None, relay_password: None, relay_to: None, forward: None, token: None, allowed: crate::session::Allowed::ALL };
        for l in std::fs::read_to_string(file).unwrap_or_default().lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            let v = v.trim().to_string();
            match k.trim() {
                "way" => kept.way = [Way::Here, Way::Internet, Way::Relay, Way::Direct].get(v.parse::<usize>().unwrap_or(0).wrapping_sub(1)).copied(),
                // a line as `relay::Where::line` makes it, else none
                "relay" => kept.relay = crate::relay::Relay::place(&v).ok().map(|at| at.line()).filter(|at| at == &crate::relay::plain(&v)),
                "relay_password" if !v.is_empty() => kept.relay_password = Some(v),
                "relay_to" => kept.relay_to = v.parse::<u8>().ok().filter(|r| (1..=3).contains(r)).map(|r| r - 1),
                "forward" if !v.is_empty() => kept.forward = Some(v),
                "token" if !v.is_empty() => kept.token = Some(v),
                "deny" => kept.allowed = crate::session::Allowed::but(&v).unwrap_or(crate::session::Allowed::ALL),
                _ => {}
            }
        }
        kept
    }

    fn save(&self, file: &std::path::Path) {
        let mut s = String::from("# AdHoc RemoteDesk: what the window of the program offers on Enter\n");
        if let Some(w) = self.way {
            s += &format!("way = {}\n", w as u8 + 1);
        }
        // kept as it is shown: the emoji
        if let Some(r) = &self.relay {
            s += &format!("relay = {}\n", crate::relay::pretty(r));
        }
        if let Some(p) = &self.relay_password {
            s += &format!("relay_password = {p}\n");
        }
        if let Some(r) = self.relay_to {
            s += &format!("relay_to = {}\n", r + 1);
        }
        if let Some(f) = &self.forward {
            s += &format!("forward = {f}\n");
        }
        if let Some(t) = &self.token {
            s += &format!("token = {t}\n");
        }
        let denied = self.allowed.denied();
        if !denied.is_empty() {
            s += &format!("deny = {denied}\n");
        }
        if let Err(e) = std::fs::write(file, s) {
            say!("💾", Quiet, "Not kept for the next start: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(answers: &str, file: &std::path::Path) -> (Way, Vec<String>) { ask(&mut io::Cursor::new(answers.as_bytes().to_vec()), false, file) }

    #[test]
    fn the_menu_asks_and_keeps() {
        let file = std::env::temp_dir().join(format!("adhoc-remotedesk-menu-{}.settings", std::process::id()));
        let _ = std::fs::remove_file(&file);

        // the first start: Enter is no answer yet, 7 is none; the key 4 - directly, nothing after it
        assert_eq!(run("\n74", &file), (Way::Direct, vec![String::from("--direct")]));
        // the next one: Enter - as last time
        assert_eq!(run("\n", &file), (Way::Direct, vec![String::from("--direct")]));
        // a relay: a wrong one, then the right one; a short password, then the right one. Kept and passed on as every program
        // writes the line: the signs of the keyboard, the port put in, 👉 last
        let args = |point: &str, key: &str| ["--relay", point, "--relay-password", key].map(String::from).to_vec();
        assert_eq!(run("31router:abc\nrouter.example.org:40000\nTr7kQ2xZ\nTr7kQ2xZp4Lm9sWd\n", &file), (Way::Relay, args(">router.example.org:40000>", "Tr7kQ2xZp4Lm9sWd")));
        // kept: Enter, Enter, Enter, Enter - the same way, the same way to, relay and password
        assert_eq!(run("\n\n\n\n", &file).1, args(">router.example.org:40000>", "Tr7kQ2xZp4Lm9sWd"));
        // another relay: its password is asked anew
        assert_eq!(run("3\nother.example.org:41000\n\nAb12Cd34Ef56Gh78\n", &file).1, args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"));
        // one line, as the page of AdHoc Relay copies it: no password asked; kept apart, the relay without it - in the arguments in the signs of the keyboard, in the file with its emoji
        assert_eq!(run("31Yk0n6jLeQ2wE4rT6👉unirail.org👉\n", &file).1, args(">unirail.org:40000>", "Yk0n6jLeQ2wE4rT6"));
        assert_eq!(run("31Ab12Cd34Ef56Gh78👉other.example.org:41000👉\n", &file).1, args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"));
        assert!(std::fs::read_to_string(&file).unwrap().contains("relay = 👉other.example.org:41000👉\n"));
        assert_eq!(run("\n\n\n\n", &file).1, args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"));
        // a wrong line is no line, nor the line of an old form: said, and the next one taken
        assert_eq!(run("31Ab12Cd34Ef56Gh78@other.example.org:41000\nAb12Cd34Ef56Gh78👉👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000:40000👉\nAb12Cd34Ef56Gh78>other.example.org:41000>\n", &file).1, args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"));
        // the key of a fixed port: the same line, 👉 at the end or not
        assert_eq!(run("31Fx2pL8wNq7Rk3mZa👉other.example.org:40000\n", &file).1, args(">other.example.org:40000>", "Fx2pL8wNq7Rk3mZa"));
        assert_eq!(run("\n\n\n\n", &file).1, args(">other.example.org:40000>", "Fx2pL8wNq7Rk3mZa"));
        // an address read where the record of the relay is kept
        let read = "@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@Hx4nT7wAe2Kq9VsM>s2.example.org:40000@40000>";
        assert_eq!(run("31Ab12Cd34Ef56Gh78🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐Hx4nT7wAe2Kq9VsM👉s2.example.org:40000🌐40000👉\n", &file).1, args(read, "Ab12Cd34Ef56Gh78"));
        assert!(std::fs::read_to_string(&file).unwrap().contains("relay = 🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐Hx4nT7wAe2Kq9VsM👉s2.example.org:40000🌐40000👉\n"));
        assert_eq!(run("\n\n\n\n", &file).1, args(read, "Ab12Cd34Ef56Gh78"));
        // the relay apart, its key typed after it - the signs of the keyboard as good as the emoji
        assert_eq!(run("31>other.example.org:41000\nFx2pL8wNq7Rk3mZa\n", &file).1, args(">other.example.org:41000>", "Fx2pL8wNq7Rk3mZa"));
        assert_eq!(run("31Ab12Cd34Ef56Gh78>other.example.org:41000>\n", &file).1, args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"));
        // the way to Windows Remote Desktop: its port, nothing typed
        let to = |forward: &str| [args(">other.example.org:41000>", "Ab12Cd34Ef56Gh78"), vec!["--forward".into(), forward.into()]].concat();
        assert_eq!(run("32\n\n", &file).1, to("127.0.0.1:3389"));
        // the way to a port typed: a wrong one, then a port of this computer; then another of its network; Enter - the same
        assert_eq!(run("33x\n22\n\n\n", &file).1, to("127.0.0.1:22"));
        assert_eq!(run("3\n192.168.1.5:5900\n\n\n", &file).1, to("192.168.1.5:5900"));
        assert_eq!(run("\n\n\n\n\n", &file).1, to("192.168.1.5:5900"));
        // this network, and the internet: no arguments, the way tells the lines
        assert_eq!(run("1", &file), (Way::Here, vec![]));
        assert_eq!(run("2", &file), (Way::Internet, vec![]));
        assert!(std::fs::read_to_string(&file).unwrap().contains("way = 2"));
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn the_token_is_kept() {
        let file = std::env::temp_dir().join(format!("adhoc-remotedesk-token-{}.settings", std::process::id()));
        let _ = std::fs::remove_file(&file);
        // the first start makes it and keeps it; the next ones take it - the menu answered between them keeps it too
        let first = token_in(&file);
        assert_eq!(first.len(), 20);
        assert_eq!(token_in(&file), first);
        assert_eq!(run("2", &file), (Way::Internet, vec![]));
        assert_eq!(token_in(&file), first);
        // Settings, 9: a new one, kept; Enter - back, and the way
        assert_eq!(run("59\n2", &file), (Way::Internet, vec![]));
        let second = token_in(&file);
        assert_ne!(second, first);
        assert_eq!(token_in(&file), second);
        let _ = std::fs::remove_file(&file);
    }
}
