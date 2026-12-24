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
use crate::lang::{self, Lang};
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
    print!("\n {}", paint(tr!(PressEnterClose), Color::Cyan, false));
    let _ = io::stdout().flush();
    let _ = io::stdin().lock().read_line(&mut String::new());
    std::process::exit(1);
}

/// The signs of the ways in the menu; their names and words are in the language ( src/lang ).
const WAY_SIGNS: [&str; 4] = ["🏠", "🌍", "🤝", "⚡"];

/// What the relay of way 3 is a relay to, as the menu offers it: the signs; the names and words are in the language.
const RELAY_SIGNS: [&str; 3] = ["🖥️", "🪟", "🔌"];

/// The name of way `i` ( 0 - 3 ).
fn way_name(i: usize) -> String { [tr!(WayHere), tr!(WayInternet), tr!(WayRelay), tr!(WayDirect)][i].clone() }

/// The name of what the relay goes to, `i` ( 0 - 2 ), and a word on it.
fn relay_to(i: usize) -> (String, String) {
    match i {
        0 => (String::from("AdHoc RemoteDesk"), tr!(RelayAppAbout)),
        1 => (tr!(RelayRdp), tr!(RelayRdpAbout)),
        _ => (tr!(RelayPort), tr!(RelayPortAbout)),
    }
}

/// The questions, answered from `input` - the keys of the console, when `keys`; what is kept, in `file`. The way chosen, and the
/// arguments it makes.
fn ask(input: &mut dyn BufRead, keys: bool, file: &std::path::Path) -> (Way, Vec<String>) {
    let mut kept = Kept::load(file);
    #[cfg(windows)]
    if keys && crate::os::service::installed() {
        tsay!("⚙️", Warn, ServiceRunsHere, crate::os::service::folder().display());
    }
    let show = |kept: &Kept| {
        tsay!("🧭", News, HowReach);
        println!();
        let whens = [tr!(WayHereWhen), tr!(WayInternetWhen), tr!(WayRelayWhen), tr!(WayDirectWhen)];
        let (settings, language) = (tr!(Settings), tr!(Language));
        // the names in a column: as wide as the widest, the letters of East Asia take two places
        let names: Vec<String> = (0..4).map(way_name).collect();
        let width = names.iter().chain([&settings, &language]).map(|n| lang::columns(n)).max().unwrap_or(0).max(18) + 2;
        for (i, (sign, name)) in WAY_SIGNS.iter().zip(&names).enumerate() {
            let when = match (i, &kept.relay) {
                (2, Some(r)) => format!("AdHoc Relay: {}", crate::relay::pretty(r)),
                _ => whens[i].clone(),
            };
            println!("    {}  {sign}  {}{}", paint(i + 1, Color::Yellow, true), paint(lang::pad(name, width), Color::White, true), paint(when, Color::DarkGrey, false));
        }
        println!("    {}  ⚙️  {}{}", paint(5, Color::Yellow, true), paint(lang::pad(&settings, width), Color::White, true), paint(tr!(SettingsWhen), Color::DarkGrey, false));
        println!(
            "    {}  🌐  {}{}",
            paint(6, Color::Yellow, true),
            paint(lang::pad(&language, width), Color::White, true),
            paint(format!("{} · {}", lang::current().name(), tr!(LanguageWhen)), Color::DarkGrey, false)
        );
        println!();
        print!(" {} ", match kept.way {
            Some(w) => paint(tr!(PressWayLast, w as u8 + 1), Color::Cyan, false),
            None => paint(tr!(PressWay), Color::Cyan, false),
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
            Some('6') => {
                println!();
                language(input, keys, &mut kept, file);
                show(&kept);
            }
            Some('\n') if last.is_some() => break last.unwrap(),
            _ => {}
        }
    };
    println!("{}", paint(format!("{}  {} {}", way as u8 + 1, WAY_SIGNS[way as usize], way_name(way as usize)), Color::Green, true));
    let mut args = Vec::new();
    match way {
        Way::Here | Way::Internet => {}
        Way::Direct => args.push(String::from("--direct")),
        Way::Relay => {
            // what the relay is the way to: AdHoc RemoteDesk, Windows Remote Desktop, or a port typed
            tsay!("🤝", News, RelayTo);
            let targets: Vec<(String, String)> = (0..3).map(relay_to).collect();
            let width = targets.iter().map(|(n, _)| lang::columns(n)).max().unwrap_or(0).max(25) + 2;
            for (i, (sign, (name, about))) in RELAY_SIGNS.iter().zip(&targets).enumerate() {
                println!("    {}  {sign}  {}{}", paint(i + 1, Color::Yellow, true), paint(lang::pad(name, width), Color::White, true), paint(about, Color::DarkGrey, false));
            }
            let last = kept.relay_to;
            print!(" {} ", match last {
                Some(r) => paint(tr!(PressRelayLast, r + 1), Color::Cyan, false),
                None => paint(tr!(PressRelay), Color::Cyan, false),
            });
            let to = loop {
                match press(input, keys) {
                    None => std::process::exit(0),
                    Some(c @ '1'..='3') => break c as u8 - b'1',
                    Some('\n') if last.is_some() => break last.unwrap(),
                    _ => {}
                }
            };
            println!("{}", paint(format!("{}  {} {}", to + 1, RELAY_SIGNS[to as usize], targets[to as usize].0), Color::Green, true));
            let mut line = |prompt: &str| line(input, prompt);
            let forward = match to {
                0 => None,
                1 => Some(format!("127.0.0.1:{}", crate::relay::MSTSC)),
                _ => Some(loop {
                    let typed = match &kept.forward {
                        Some(f) => line(&tr!(AskPortLast, f)),
                        None => line(&tr!(AskPort)),
                    };
                    let typed = if typed.is_empty() { kept.forward.clone().unwrap_or_default() } else { typed };
                    if let Some(to) = target(&typed) {
                        break to;
                    }
                    tsay!("💡", Warn, HintPort);
                }),
            };
            tsay!("💤", Warn, StayAwakeShort);
            // the relay and its password or key - of the relay, of a fixed port, of a user -, as its owner gave them: in one line, as the
            // page of AdHoc Relay copies it, or apart: kept, offered on Enter. The relay is kept without its key, from the first 👉 or 🌐
            // on, the ports put in, with its emoji, as it is shown; in memory and in the arguments in the signs of the keyboard - 👉 >, 🌐 @
            let (point, with) = loop {
                let typed = match &kept.relay {
                    Some(r) => line(&tr!(AskRelayLast, crate::relay::pretty(r))),
                    None => line(&tr!(AskRelay)),
                };
                let typed = if typed.is_empty() { kept.relay.clone().unwrap_or_default() } else { typed };
                let (with, rest) = crate::relay::Relay::given(&typed);
                if let Ok(at) = crate::relay::Relay::place(&rest) {
                    break (at.line(), with.filter(|k| crate::relay::Relay::of(k, "router").is_ok()));
                }
                tsay!("💡", Warn, HintRelay);
            };
            let same_point = kept.relay.as_deref() == Some(point.as_str());
            let password = if let Some(p) = with { p } else { loop {
                let typed = match (&kept.relay_password, same_point) {
                    (Some(_), true) => line(&tr!(AskPasswordSame)),
                    _ => line(&tr!(AskPassword)),
                };
                let password = if typed.is_empty() && same_point { kept.relay_password.clone().unwrap_or_default() } else { typed };
                if crate::relay::Relay::of(&password, &point).is_ok() {
                    break password;
                }
                tsay!("💡", Warn, HintPassword);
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
    let granted = kept.allowed.granted();
    if !granted.is_empty() {
        args.extend([String::from("--allow"), granted]);
    }
    println!();
    (way, args)
}

/// What the user of the machine lets the viewers do, and - on Windows - the service: each a number to switch, Enter back.
fn settings(input: &mut dyn BufRead, keys: bool, kept: &mut Kept, file: &std::path::Path) {
    loop {
        let what = [tr!(WhatInput), tr!(WhatClipboard), tr!(WhatFiles), tr!(WhatSound), tr!(WhatMicrophone), tr!(WhatPrivacy), tr!(WhatRestart)];
        tsay!("⚙️", News, WhatMay);
        for (i, what) in what.iter().enumerate() {
            println!("    {}  {}  {what}", paint(i + 1, Color::Yellow, true), if kept.allowed.get(i) { "✅" } else { "⛔" });
        }
        println!("    {}  {}  {}", paint(0, Color::Yellow, true), if kept.allowed.browse { "✅" } else { "⛔" }, tr!(WhatBrowse));
        println!("    {}  {}  {}", paint('m', Color::Yellow, true), if kept.allowed.modify { "✅" } else { "⛔" }, tr!(WhatChange));
        println!("    {}  📜  {}", paint('f', Color::Yellow, true), tr!(WhatFileLog));
        #[cfg(windows)]
        let service = crate::os::service::installed();
        #[cfg(windows)]
        println!("    {}  {}  {}", paint(8, Color::Yellow, true), if service { "✅" } else { "⬜" }, tr!(WhatService));
        println!("    {}  🔑  {}", paint(9, Color::Yellow, true), tr!(WhatToken));
        print!(" {} ", paint(tr!(PressKeyBack), Color::Cyan, false));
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
                println!("{}", paint(format!("{c}  {}", what[i]), Color::Green, true));
                // the service keeps a copy of the settings in its folder: made anew when it is made
                #[cfg(windows)]
                if service {
                    tsay!("💡", Warn, ServiceNext);
                }
            }
            Some('m' | 'M') => {
                kept.allowed.modify = !kept.allowed.modify;
                kept.save(file);
                println!("{}", paint(format!("m  {}", tr!(NameChange)), Color::Green, true));
                if kept.allowed.modify && !kept.allowed.browse {
                    tsay!("💡", Warn, ChangeNeedsBrowse);
                }
                #[cfg(windows)]
                if service {
                    tsay!("💡", Warn, ServiceNext);
                }
            }
            // the lines of the file activity are of the run: the menu comes before it, so none are there yet
            Some('f' | 'F') => {
                println!("{}", paint(format!("f  📜 {}", tr!(NameFileLog)), Color::Green, true));
                crate::filelog::show();
            }
            Some('0') => {
                kept.allowed.browse = !kept.allowed.browse;
                kept.save(file);
                println!("{}", paint(format!("0  {}", tr!(NameBrowse)), Color::Green, true));
                #[cfg(windows)]
                if service {
                    tsay!("💡", Warn, ServiceNext);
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
                println!("{}", paint(format!("9  🔑 {}", tr!(NameToken)), Color::Green, true));
                tsay!("✅", Good, TokenNew);
                // the service keeps a copy of the settings in its folder: made anew when it is made
                #[cfg(windows)]
                if service {
                    tsay!("💡", Warn, ServiceNext);
                }
            }
            _ => println!(),
        }
    }
}

/// The languages, a number each - the tenth is 0: the user picks one, it is kept beside the program and the window speaks it from now on.
fn language(input: &mut dyn BufRead, keys: bool, kept: &mut Kept, file: &std::path::Path) {
    tsay!("🌐", News, LanguagePick);
    for (i, l) in Lang::ALL.iter().enumerate() {
        let key = (i as u8 + 1) % 10;
        println!("    {}  {}  {}", paint(key, Color::Yellow, true), if *l == lang::current() { "✅" } else { "  " }, paint(l.name(), Color::White, true));
    }
    print!(" {} ", paint(tr!(PressKeyBack), Color::Cyan, false));
    loop {
        match press(input, keys) {
            None => std::process::exit(0),
            Some('\n') => break,
            Some(c @ '0'..='9') => {
                let chosen = Lang::ALL[(c as u8 as usize + 9 - b'0' as usize) % 10];
                lang::set(chosen);
                kept.lang = Some(chosen);
                kept.save(file);
                println!("{}", paint(format!("{c}  {}", chosen.name()), Color::Green, true));
                break;
            }
            _ => {}
        }
    }
    println!();
}

/// The language the user chose in the menu, kept beside the program: none - not chosen yet.
#[cfg(not(target_os = "android"))]
pub fn saved_language() -> Option<Lang> { Kept::load(&Kept::file()).lang }

/// The service is made, as administrator: the user confirms it. It takes the token kept, so the line stays the same; this program
/// then ends - the service runs it.
#[cfg(windows)]
fn turn_on_service(kept: &mut Kept, file: &std::path::Path) {
    let Some(way) = kept.way else {
        return tsay!("💡", Warn, ChooseWayFirst);
    };
    if way == Way::Direct {
        tsay!("💡", Warn, ServiceDirect);
    }
    if kept.token.is_none() {
        kept.token = Some(crate::session::fresh_token());
    }
    kept.save(file);
    tsay!("🛡️", Wait, ConfirmInstall);
    // the worker of the service writes its line where the user cannot read it; the installer, run as administrator, puts a copy beside this
    // program, as its settings are
    let line_file = file.with_file_name("adhoc-remotedesk.line");
    let _ = std::fs::remove_file(&line_file);
    match crate::os::rights::relaunch(&[String::from("--install")]) {
        Ok(()) => {
            tsay!("⏳", Wait, ServiceStarting);
            // the worker of the service writes its line once it is out: shown here, in a frame, and in the clipboard
            for _ in 0..100 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if let Some(line) = std::fs::read_to_string(&line_file).ok().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()) {
                    let _ = std::fs::remove_file(&line_file);
                    tsay!("✅", Good, ServiceRunsNow);
                    crate::console::line_to_send(&line);
                    wait_then_exit();
                }
            }
            tsay!("⚠️", Bad, ServiceNoLine, crate::os::service::folder().display());
        }
        Err(crate::os::rights::Refused::Declined) => tsay!("🛡️", Warn, NotConfirmedNoService),
        Err(crate::os::rights::Refused::Failed(e)) => tsay!("🛡️", Bad, ServiceCannotMake, e),
    }
}

#[cfg(windows)]
fn turn_off_service() {
    tsay!("🛡️", Wait, ConfirmRemove);
    match crate::os::rights::relaunch(&[String::from("--uninstall")]) {
        Ok(()) => {
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if !crate::os::service::installed() {
                    return tsay!("✅", Good, ServiceRemoved);
                }
            }
            tsay!("⚠️", Bad, ServiceStillThere, crate::os::service::folder().display());
        }
        Err(crate::os::rights::Refused::Declined) => tsay!("🛡️", Warn, NotConfirmedStays),
        Err(crate::os::rights::Refused::Failed(e)) => tsay!("🛡️", Bad, ServiceCannotRemove, e),
    }
}

#[cfg(windows)]
fn wait_then_exit() -> ! {
    print!("\n {}", paint(tr!(PressEnterService), Color::Cyan, false));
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
fn worker_arguments() -> Vec<String> { worker_arguments_of(&Kept::file()) }

/// The arguments of the worker as the settings in `file` make them.
#[cfg(windows)]
fn worker_arguments_of(file: &std::path::Path) -> Vec<String> {
    let kept = Kept::load(file);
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
    let granted = kept.allowed.granted();
    if !granted.is_empty() {
        args.extend([String::from("--allow"), granted]);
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
    /// The language the user chose in the menu ( 6 ); none - the one of the system.
    lang:           Option<Lang>,
}

impl Kept {
    fn file() -> PathBuf {
        std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("adhoc-remotedesk.settings"))).unwrap_or_else(|| PathBuf::from("adhoc-remotedesk.settings"))
    }

    fn load(file: &std::path::Path) -> Self {
        let mut kept = Kept { way: None, relay: None, relay_password: None, relay_to: None, forward: None, token: None, allowed: crate::session::Allowed::ALL, lang: None };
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
                "lang" => kept.lang = Lang::of_tag(&v),
                "deny" => kept.allowed = crate::session::Allowed { browse: kept.allowed.browse, modify: kept.allowed.modify, ..crate::session::Allowed::but(&v).unwrap_or(crate::session::Allowed::ALL) },
                "allow" => kept.allowed = kept.allowed.but_also(&v).unwrap_or(kept.allowed),
                _ => {}
            }
        }
        kept
    }

    fn save(&self, file: &std::path::Path) {
        let mut s = String::from("# AdHoc RemoteDesk: what the window of the program offers on Enter\n");
        if let Some(l) = self.lang {
            s += &format!("lang = {}\n", l.code());
        }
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
        let granted = self.allowed.granted();
        if !granted.is_empty() {
            s += &format!("allow = {granted}\n");
        }
        // the token and the password of the relay are in it: for its owner alone
        if let Err(e) = crate::session::write_secret(file, s.as_bytes()) {
            tsay!("💾", Quiet, NotKept, e);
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
        assert_eq!(run("31Yk0n6jLeQ2wE4rT6👉relay.example.org👉\n", &file).1, args(">relay.example.org:40000>", "Yk0n6jLeQ2wE4rT6"));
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

    /// Settings, 0: the file panel is let, kept for the next start and passed on as `--allow browse` - with what is denied; 0 again - off.
    /// m: the change of files, the same way: `--allow browse,modify`.
    #[test]
    fn browse_is_let_by_the_menu() {
        let file = std::env::temp_dir().join(format!("adhoc-remotedesk-browse-{}.settings", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let allow = |what: &str| vec![String::from("--allow"), String::from(what)];
        assert_eq!(run("2", &file), (Way::Internet, vec![]));
        assert_eq!(run("50\n2", &file), (Way::Internet, allow("browse")));
        assert!(std::fs::read_to_string(&file).unwrap().contains("allow = browse\n"));
        assert_eq!(run("2", &file), (Way::Internet, allow("browse"))); // kept
        // with something denied: both, and both come back
        assert_eq!(run("53\n2", &file).1, [vec![String::from("--deny"), String::from("files")], allow("browse")].concat());
        let kept = Kept::load(&file);
        assert!(kept.allowed.browse && !kept.allowed.files && !kept.allowed.modify);
        // m: change is let too; the file has both, the arguments have both, and both come back
        assert_eq!(run("5m\n2", &file).1, [vec![String::from("--deny"), String::from("files")], allow("browse,modify")].concat());
        assert!(std::fs::read_to_string(&file).unwrap().contains("allow = browse,modify\n"));
        let kept = Kept::load(&file);
        assert!(kept.allowed.browse && kept.allowed.modify && !kept.allowed.files);
        assert_eq!(run("2", &file).1, [vec![String::from("--deny"), String::from("files")], allow("browse,modify")].concat()); // kept
        // the service gets what the menu keeps
        #[cfg(windows)]
        assert_eq!(worker_arguments_of(&file).windows(2).filter(|w| w[0] == "--allow" && w[1] == "browse,modify").count(), 1);
        // browse off again: change stays as it is, and the page is told by `browse` alone
        assert_eq!(run("50\n2", &file).1, [vec![String::from("--deny"), String::from("files")], allow("modify")].concat());
        // both off
        assert_eq!(run("5m\n2", &file).1, [String::from("--deny"), String::from("files")]);
        assert!(!std::fs::read_to_string(&file).unwrap().contains("allow"));
        let _ = std::fs::remove_file(&file);
    }

    /// The menu: 6 shows the languages, a key picks one - the window speaks it, the file keeps it, the next start finds it.
    #[test]
    fn the_language_is_chosen_and_kept() {
        let file = std::env::temp_dir().join(format!("adhoc-remotedesk-lang-{}.settings", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let before = lang::current();
        // 6, the 4th: Japanese; then the way 2. 6, the 10th ( 0 ): Italian. 6, Enter: back, nothing changed
        assert_eq!(run("642", &file), (Way::Internet, vec![]));
        assert_eq!(lang::current(), Lang::Ja);
        assert!(std::fs::read_to_string(&file).unwrap().contains("lang = ja\n"));
        assert_eq!(Kept::load(&file).lang, Some(Lang::Ja));
        assert_eq!(run("602", &file), (Way::Internet, vec![]));
        assert_eq!(lang::current(), Lang::It);
        assert_eq!(run("6\n2", &file), (Way::Internet, vec![]));
        assert_eq!(lang::current(), Lang::It);
        assert_eq!(Kept::load(&file).lang, Some(Lang::It));
        // the other things of the file are kept with it
        assert_eq!(run("51\n\n", &file).0, Way::Internet);
        assert_eq!(Kept::load(&file).lang, Some(Lang::It));
        lang::set(before);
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
