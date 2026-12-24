// The window of the program: what it says, each kind of news with its sign and colour - the banner at the start, the line to send in
// a frame, who comes and goes - and the keys of its menu, read one by one. Colours only in a console: in a log or a pipe the words go
// plain, the signs stay.

use crossterm::style::{Color, Stylize};
use std::fmt::Display;
use std::io::{self, IsTerminal, Write};
use std::sync::OnceLock;

static COLOUR: OnceLock<bool> = OnceLock::new();

/// Colours: a console that takes them, and no NO_COLOR asked.
fn colour() -> bool {
    *COLOUR.get_or_init(|| {
        if !io::stdout().is_terminal() || std::env::var_os("NO_COLOR").is_some() {
            return false;
        }
        #[cfg(windows)]
        {
            crossterm::ansi_support::supports_ansi() // turns the colours of the console on, where it can
        }
        #[cfg(not(windows))]
        {
            true
        }
    })
}

/// `text` in `color`, bold or not; plain when the output is no console.
pub fn paint(text: impl Display, color: Color, bold: bool) -> String {
    if !colour() {
        return text.to_string();
    }
    let styled = text.to_string().with(color);
    if bold { styled.bold().to_string() } else { styled.to_string() }
}

/// The kinds of news, by their colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// done, in
    Good,
    /// something happened
    News,
    /// waited for
    Wait,
    /// worth a look
    Warn,
    /// failed, refused
    Bad,
    /// by the way
    Quiet,
}

fn tone_style(tone: Tone) -> (Color, bool) {
    match tone {
        Tone::Good => (Color::Green, true),
        Tone::News => (Color::Cyan, false),
        Tone::Wait => (Color::Yellow, false),
        Tone::Warn => (Color::DarkYellow, false),
        Tone::Bad => (Color::Red, true),
        Tone::Quiet => (Color::DarkGrey, false),
    }
}

/// One line to the window. Text of every language goes out as it is: the std of Rust writes to a Windows console with WriteConsoleW ( UTF-16 ),
/// whatever its code page, and to a pipe or a file as UTF-8 - no code page is changed, so none has to be put back. ( The letters of East
/// Asia need a font that has them: the console of Windows Terminal does. ) `println!` panics when the output is gone - a pipe closed, a console detached - and the news come from every
/// thread of the program, the video and the transport too: a line that cannot be written is dropped.
#[cfg(not(target_os = "android"))]
fn put(line: std::fmt::Arguments) { let _ = writeln!(io::stdout().lock(), "{line}"); }

/// One piece of news: its sign, its words in the colour of its kind.
pub fn say(sign: &str, tone: Tone, text: impl Display) {
    let (color, bold) = tone_style(tone);
    #[cfg(target_os = "android")]
    crate::os::tell(sign, tone as i32, &paint(text, color, bold)); // the screen of the app: it has no console, so `paint` adds no colour
    #[cfg(not(target_os = "android"))]
    put(format_args!(" {sign} {}", paint(text, color, bold)));
}

/// `say` with the clock time `HH:MM:SS` at the start of the line: the lines of the file activity ( src/filelog.rs ). The time is dim,
/// the rest as `say` has it.
pub fn say_at(time: &str, sign: &str, tone: Tone, text: impl Display) {
    let (color, bold) = tone_style(tone);
    #[cfg(target_os = "android")]
    crate::os::tell(sign, tone as i32, &format!("{time} {}", paint(text, color, bold)));
    #[cfg(not(target_os = "android"))]
    put(format_args!(" {} {sign} {}", paint(time, Color::DarkGrey, false), paint(text, color, bold)));
}

/// `say` with the words formatted: `say!("👋", Quiet, "{name} left")`.
#[macro_export]
macro_rules! say {
    ($sign:expr, $tone:ident, $($words:tt)*) => {
        $crate::console::say($sign, $crate::console::Tone::$tone, format!($($words)*))
    };
}

// ── the end of the program ──

/// What is done when the program is ended with Ctrl+C or by its window being closed, in the order it was given: ONE handler of the
/// system runs them all - a second `ctrlc::set_handler` would be refused - and then the program ends.
#[cfg(not(target_os = "android"))]
static AT_EXIT: std::sync::Mutex<Vec<Box<dyn Fn() + Send>>> = std::sync::Mutex::new(Vec::new());

/// `f` is done when the program is ended with Ctrl+C or its window is closed - before it ends. The first call sets the handler up.
#[cfg(not(target_os = "android"))]
pub fn at_exit(f: impl Fn() + Send + 'static) {
    static HANDLER: std::sync::Once = std::sync::Once::new();
    AT_EXIT.lock().unwrap().push(Box::new(f));
    HANDLER.call_once(|| {
        let _ = ctrlc::set_handler(|| {
            let todo = std::mem::take(&mut *AT_EXIT.lock().unwrap());
            for f in todo {
                f();
            }
            let _ = io::stdout().flush();
            std::process::exit(0);
        });
    });
}

/// While the program runs, `on` is called with each key pressed - on Windows the key alone, elsewhere the first letter of a line ended
/// with Enter - on a thread of its own. Only in a console, and where nothing else reads the keys. false - none is read.
/// The console is left as it is - not raw: Ctrl+C is the system's, so the handlers of `at_exit` still run.
#[cfg(not(target_os = "android"))]
pub fn watch_keys(on: impl Fn(char) + Send + 'static) -> bool {
    if !io::stdin().is_terminal() {
        return false;
    }
    std::thread::Builder::new()
        .name("keys".into())
        .spawn(move || {
            #[cfg(windows)]
            loop {
                use crossterm::event::{self, Event, KeyEventKind};
                match event::read() {
                    Ok(Event::Key(k)) if k.kind == KeyEventKind::Press => {
                        if let crossterm::event::KeyCode::Char(c) = k.code {
                            on(c);
                        }
                    }
                    Ok(_) => {}
                    Err(_) => return,
                }
            }
            #[cfg(not(windows))]
            while let Some(line) = read_line() {
                if let Some(c) = line.trim().chars().next() {
                    on(c);
                }
            }
        })
        .is_ok()
}

/// The app of a phone is ended by the system, not by Ctrl+C: nothing is done.
#[cfg(target_os = "android")]
pub fn at_exit(_f: impl Fn() + Send + 'static) {}

// ── the banner ──

#[cfg(not(target_os = "android"))]
const BANNER: [&str; 6] = [
    "██████╗ ███████╗███╗   ███╗ ██████╗ ████████╗███████╗██████╗ ███████╗███████╗██╗  ██╗",
    "██╔══██╗██╔════╝████╗ ████║██╔═══██╗╚══██╔══╝██╔════╝██╔══██╗██╔════╝██╔════╝██║ ██╔╝",
    "██████╔╝█████╗  ██╔████╔██║██║   ██║   ██║   █████╗  ██║  ██║█████╗  ███████╗█████╔╝ ",
    "██╔══██╗██╔══╝  ██║╚██╔╝██║██║   ██║   ██║   ██╔══╝  ██║  ██║██╔══╝  ╚════██║██╔═██╗ ",
    "██║  ██║███████╗██║ ╚═╝ ██║╚██████╔╝   ██║   ███████╗██████╔╝███████╗███████║██║  ██╗",
    "╚═╝  ╚═╝╚══════╝╚═╝     ╚═╝ ╚═════╝    ╚═╝   ╚══════╝╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝",
];

/// The colours the banner goes through, left to right: the sky blue of the screen, a violet, the green of a live line.
#[cfg(not(target_os = "android"))]
const GRADIENT: [(u8, u8, u8); 3] = [(79, 195, 247), (149, 117, 255), (92, 194, 126)];

#[cfg(not(target_os = "android"))]
fn blend(at: f32) -> (u8, u8, u8) {
    let at = at.clamp(0.0, 1.0) * (GRADIENT.len() - 1) as f32;
    let i = (at as usize).min(GRADIENT.len() - 2);
    let (a, b, t) = (GRADIENT[i], GRADIENT[i + 1], at - i as f32);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// The name of the program, RemoteDesk in big letters under AdHoc, its colours running from left to right, the shadows darker; a
/// narrow window or no console - the name in one line.
#[cfg(not(target_os = "android"))]
pub fn banner() {
    let wide = BANNER[0].chars().count() + 2;
    let fits = crossterm::terminal::size().map(|(w, _)| w as usize >= wide).unwrap_or(false);
    println!();
    if colour() && fits {
        let (r, g, b) = GRADIENT[0];
        println!(" {}", paint("AdHoc", Color::Rgb { r, g, b }, true));
        for row in BANNER {
            let mut out = String::from(" ");
            let n = row.chars().count().max(1) as f32;
            for (x, c) in row.chars().enumerate() {
                let (r, g, b) = blend(x as f32 / n);
                let shadow = c != '█' && c != ' ';
                let color = if shadow { Color::Rgb { r: r / 2, g: g / 2, b: b / 2 } } else { Color::Rgb { r, g, b } };
                out += &c.to_string().with(color).to_string();
            }
            println!("{out}");
        }
    } else {
        println!(" {}", paint("AdHoc RemoteDesk", Color::Cyan, true));
    }
    println!(" {}", paint(format!("   {}", tr!(BannerTagline)), Color::DarkGrey, false));
    println!();
}

// ── the line to send ──

/// The line for whoever connects, on the screen of the app of the phone.
#[cfg(target_os = "android")]
pub fn line_to_send(line: &str) { crate::os::line(line) } // the app shows it, puts it in the clipboard, offers to share it

/// The line for whoever connects, in a frame, and in the clipboard - said so: pasting it into a message is all that is left.
#[cfg(not(target_os = "android"))]
pub fn line_to_send(line: &str) {
    // the worker of the service: its line goes to a file beside it - the token is in it, for the system and the administrators alone;
    // the menu that made the service shows it - not to the log of the worker, which every user of the computer reads, nor to the
    // clipboard of whoever works at the computer
    if crate::session::autostart() {
        if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf)) {
            let _ = crate::session::write_secret(&dir.join("adhoc-remotedesk.line"), line.as_bytes());
        }
        return;
    }
    println!();
    tsay!("📨", News, SendLine);
    let bar = "─".repeat(line.chars().count() + 4);
    let frame = |s: &str| paint(s, Color::DarkGreen, false);
    println!("    {}", frame(&format!("╭{bar}╮")));
    println!("    {}{}{}", frame("│  "), paint(line, Color::Green, true), frame("  │"));
    println!("    {}", frame(&format!("╰{bar}╯")));
    if crate::clipboard::put_line(line) {
        tsay!("📋", Good, InClipboard);
    } else {
        tsay!("✂️", Warn, NoClipboard);
    }
    qr(line);
    println!();
}

/// The line as a QR code, for a phone beside the computer: the page scans it, 📷 beside its field. Dark on light whatever the colours
/// of the window. Only in a console wide enough: in a log it is no use.
#[cfg(not(target_os = "android"))]
fn qr(line: &str) {
    if !colour() {
        return;
    }
    let Some(rows) = qr_rows(line) else { return };
    if !crossterm::terminal::size().is_ok_and(|(w, _)| w as usize >= rows[0].chars().count() + 4) {
        return;
    }
    tsay!("📷", News, ScanQr);
    for row in rows {
        println!("    {}", row.with(Color::Black).on(Color::White));
    }
}

/// The rows of the QR code of `line`, a light margin around it: two rows of modules in one row of the window - ▀ ▄ █, dark the
/// colour of the letters.
#[cfg(not(target_os = "android"))]
fn qr_rows(line: &str) -> Option<Vec<String>> {
    use qrcode::{Color as Module, EcLevel, QrCode};
    // the light margin a reader needs around the code
    const QUIET: usize = 2;
    let code = QrCode::with_error_correction_level(line.as_bytes(), EcLevel::L).ok()?;
    let side = code.width();
    let full = side + 2 * QUIET;
    let modules = code.to_colors();
    let dark = |x: usize, y: usize| {
        (QUIET..QUIET + side).contains(&x) && (QUIET..QUIET + side).contains(&y) && modules[(y - QUIET) * side + x - QUIET] == Module::Dark
    };
    Some(
        (0..full)
            .step_by(2)
            .map(|y| {
                (0..full)
                    .map(|x| match (dark(x, y), dark(x, y + 1)) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => ' ',
                    })
                    .collect()
            })
            .collect(),
    )
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    /// The rows read back by a reader of QR codes: each character two modules, 4 pixels a module.
    #[test]
    fn qr_reads_back() {
        let line = "router.example.org:41933/K7QM2XHP9RTA4WZD8CNE-24NDRCK9";
        let rows: Vec<Vec<char>> = super::qr_rows(line).unwrap().iter().map(|r| r.chars().collect()).collect();
        let (w, h) = (rows[0].len(), rows.len() * 2);
        let dark = |x: usize, y: usize| match rows[y / 2][x] {
            '█' => true,
            '▀' => y % 2 == 0,
            '▄' => y % 2 == 1,
            _ => false,
        };
        let mut image = rqrr::PreparedImage::prepare_from_greyscale(w * 4, h * 4, |x, y| if dark(x / 4, y / 4) { 0 } else { 255 });
        let grids = image.detect_grids();
        assert_eq!(grids.len(), 1);
        assert_eq!(grids[0].decode().unwrap().1, line);
    }
}

/// Where the program waits for whoever connects: a line used later, hours or days on, finds the machine only awake. The program keeps
/// the system from sleeping by itself while it runs - once, however many ways call it; the screen may still go dark. A sleep asked by
/// hand, or a lid closed, it cannot stop.
pub fn stay_awake() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if keep_awake() {
            tsay!("☕", Good, StaysAwake);
        } else {
            #[cfg(target_os = "android")]
            let how = tr!(NoSleepPhone);
            #[cfg(not(target_os = "android"))]
            let how = tr!(NoSleepComputer);
            tsay!("💤", Warn, NoSleep, how);
        }
    });
}

/// The system does not sleep by itself while the program runs: true - it is so.
#[cfg(windows)]
fn keep_awake() -> bool {
    use windows::Win32::System::Power::{SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED};
    // the state belongs to the thread that set it: a thread of its own keeps it as long as the program lives
    let (tx, rx) = std::sync::mpsc::channel();
    let spawned = std::thread::Builder::new().name("awake".into()).spawn(move || {
        // SAFETY: a plain call of the system with flags; no memory passes.
        let _ = tx.send(unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) }.0 != 0);
        loop {
            std::thread::park();
        }
    });
    spawned.is_ok() && rx.recv().unwrap_or(false)
}

/// macOS: `caffeinate` holds the system awake as long as this process lives ( `-w` ); Linux: `systemd-inhibit` holds a lock of idle
/// and sleep as long as `tail` waits for this process.
#[cfg(all(unix, not(target_os = "android")))]
fn keep_awake() -> bool {
    use std::process::{Command, Stdio};
    let pid = std::process::id().to_string();
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = Command::new("caffeinate");
        c.args(["-i", "-w", &pid]);
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut command = {
        let mut c = Command::new("systemd-inhibit");
        c.args(["--what=idle:sleep", "--who=AdHoc RemoteDesk", "--why=waits for whoever connects", "--mode=block", "tail", "--pid", &pid, "-f", "/dev/null"]);
        c
    };
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}

#[cfg(target_os = "android")]
fn keep_awake() -> bool { false }

// ── keys ──

/// One line the user typed, without its end; None - the input is over. The app on a phone gives what its user typed or pressed there.
pub fn read_line() -> Option<String> {
    #[cfg(target_os = "android")]
    {
        crate::os::answer()
    }
    #[cfg(not(target_os = "android"))]
    {
        use std::io::BufRead;
        let mut line = String::new();
        match io::stdin().lock().read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_string()),
        }
    }
}

/// The key pressed, as it is: a character, or '\n' for Enter; None - the input is over, or Ctrl+C.
pub fn key() -> Option<char> {
    use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
    let _ = io::stdout().flush();
    crossterm::terminal::enable_raw_mode().ok()?;
    let pressed = loop {
        match event::read() {
            Ok(Event::Key(k)) if k.kind == KeyEventKind::Press => match k.code {
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break None,
                KeyCode::Char(c) => break Some(c),
                KeyCode::Enter => break Some('\n'),
                _ => {}
            },
            Ok(_) => {}
            Err(_) => break None,
        }
    };
    let _ = crossterm::terminal::disable_raw_mode();
    pressed
}
