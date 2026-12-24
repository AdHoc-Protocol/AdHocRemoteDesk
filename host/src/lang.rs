// The words of the program, in ten languages: what the window says to the person at the computer - the menu, the news, the errors, the
// help. The language: `--lang <code>`, else the one chosen in the menu and kept beside the program ( src/menu.rs ), else the one of the
// system, else English. As the page ( viewer/src/i18n ) takes it: Traditional Chinese for TW, HK, MO and Hant, else Simplified; pt-BR and
// pt-PT are Portuguese; any other language is English.
//
// Not translated, on purpose: the file activity ( src/filelog.rs ), the lines of the diagnostics, the messages of a panic, the names of
// the options, the files and the keys of the settings, and the line of the connection itself.
//
// A text has a key ( `K` ); each language is a file of `lang/` with one `match` over all of the keys, so a key a language lacks does not
// compile. `tr!( Key, a, b )` is the text of the key with {0}, {1} filled; `tsay!( "🔁", Warn, Key, a )` says it to the window.
#![cfg_attr(target_os = "android", allow(dead_code))]

use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod pt;
mod zh_cn;
mod zh_tw;

/// The languages of the program: the same ten as the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    ZhCn,
    ZhTw,
    Ja,
    Ko,
    De,
    Fr,
    Es,
    Pt,
    It,
}

impl Lang {
    pub const ALL: [Lang; 10] = [Lang::En, Lang::ZhCn, Lang::ZhTw, Lang::Ja, Lang::Ko, Lang::De, Lang::Fr, Lang::Es, Lang::Pt, Lang::It];

    /// What `--lang` takes and the settings keep: the codes of the page.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::It => "it",
        }
    }

    /// The language in itself: the menu lists it so.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::It => "Italiano",
        }
    }

    /// The language of a tag as the systems write it - `ja`, `zh_TW.UTF-8`, `pt-BR`, `de_DE@euro`, `zh-Hant`; None - none of ours,
    /// `C` and `POSIX` too. Chinese: Traditional for TW, HK, MO and Hant, else Simplified.
    pub fn of_tag(tag: &str) -> Option<Lang> {
        let tag = tag.trim().split(['.', '@']).next().unwrap_or_default().to_ascii_lowercase();
        let mut parts = tag.split(['-', '_']);
        Some(match parts.next()? {
            "en" => Lang::En,
            "zh" => {
                let rest: Vec<&str> = parts.collect();
                if rest.contains(&"hans") || !rest.iter().any(|p| matches!(*p, "tw" | "hk" | "mo" | "hant")) { Lang::ZhCn } else { Lang::ZhTw }
            }
            "ja" => Lang::Ja,
            "ko" => Lang::Ko,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "es" => Lang::Es,
            "pt" => Lang::Pt,
            "it" => Lang::It,
            _ => return None,
        })
    }

    /// Is `n` the form `one` of the count in this language? ja, ko and zh have one form: never, both texts of a count are the same.
    /// fr and pt: 0 and 1.
    fn one(self, n: u64) -> bool {
        match self {
            Lang::En | Lang::De | Lang::Es | Lang::It => n == 1,
            Lang::Fr | Lang::Pt => n <= 1,
            Lang::ZhCn | Lang::ZhTw | Lang::Ja | Lang::Ko => false,
        }
    }

    fn index(self) -> u8 { Lang::ALL.iter().position(|l| *l == self).unwrap_or(0) as u8 }
}

/// The language now, as the index in `Lang::ALL`; `UNSET` - not looked for yet.
static NOW: AtomicU8 = AtomicU8::new(UNSET);
const UNSET: u8 = u8::MAX;

/// The language the words are in now: found the first time it is asked.
pub fn current() -> Lang {
    let n = NOW.load(Ordering::Relaxed);
    if let Some(lang) = Lang::ALL.get(n as usize) {
        return *lang;
    }
    let found = detect();
    // a thread that was faster keeps its choice
    let _ = NOW.compare_exchange(UNSET, found.index(), Ordering::Relaxed, Ordering::Relaxed);
    Lang::ALL[NOW.load(Ordering::Relaxed) as usize]
}

/// The words are in `lang` from now on: the menu, and the app of a phone.
pub fn set(lang: Lang) { NOW.store(lang.index(), Ordering::Relaxed) }

/// `--lang <code>` or `--lang=<code>` of `args`: Some(Ok(None)) - `auto`, the system decides; Some(Err(code)) - a code of none of ours.
pub fn option(args: &[String]) -> Option<Result<Option<Lang>, String>> {
    let mut args = args.iter();
    while let Some(a) = args.next() {
        let code = match a.strip_prefix("--lang=") {
            Some(code) => code,
            None if a == "--lang" => args.next()?,
            None => continue,
        };
        return Some(if code.eq_ignore_ascii_case("auto") { Ok(None) } else { Lang::of_tag(code).filter(|_| code.len() <= 7).map(Some).ok_or_else(|| code.to_string()) });
    }
    None
}

/// The language to start in: `--lang`, else the one kept beside the program, else the one of the system, else English. A `--lang` of
/// none of ours is said and ends the program: nothing else is known about what is meant.
fn detect() -> Lang {
    #[cfg(not(target_os = "android"))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        match option(&args) {
            Some(Ok(Some(lang))) => return lang,
            Some(Ok(None)) => return of_system().unwrap_or(Lang::En),
            Some(Err(code)) => {
                let all = Lang::ALL.map(Lang::code).join(", ");
                eprintln!("{}", fmt_in(Lang::En, K::ErrLang, &[&code, &all]));
                std::process::exit(2);
            }
            None => {}
        }
        if let Some(lang) = crate::menu::saved_language() {
            return lang;
        }
        of_system().unwrap_or(Lang::En)
    }
    #[cfg(target_os = "android")]
    Lang::En
}

/// The language of the system the program runs on: Windows - the locale of the user; macOS - the first of the languages the user
/// set; elsewhere - `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`. None - none of ours is there.
#[cfg(not(target_os = "android"))]
pub fn of_system() -> Option<Lang> {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::GetUserDefaultLocaleName;
        let mut name = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
        // SAFETY: the system fills the buffer it is given, up to its length.
        let n = unsafe { GetUserDefaultLocaleName(&mut name) };
        return (n > 1).then(|| String::from_utf16_lossy(&name[..n as usize - 1])).and_then(|tag| Lang::of_tag(&tag));
    }
    #[cfg(not(windows))]
    {
        #[cfg(target_os = "macos")]
        if let Some(lang) = apple_language() {
            return Some(lang);
        }
        let vars = ["LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"].map(|v| std::env::var(v).unwrap_or_default());
        of_variables(&vars)
    }
}

/// The language of the variables of a locale, in the order of their weight: the first that names a language - a list parted by colons
/// ( `LANGUAGE` ) is read in turn; `C`, `POSIX` and empty ones say nothing.
#[cfg(all(not(target_os = "android"), any(not(windows), test)))]
pub fn of_variables(vars: &[String]) -> Option<Lang> {
    for var in vars {
        for tag in var.split(':').map(str::trim).filter(|t| !t.is_empty()) {
            if matches!(tag, "C" | "POSIX") {
                return None; // the variable that rules says no language
            }
            if let Some(lang) = Lang::of_tag(tag) {
                return Some(lang);
            }
        }
    }
    None
}

/// macOS: `defaults read -g AppleLanguages` is a list as `( "ja-JP", "en-JP" )`: the first of ours.
#[cfg(target_os = "macos")]
fn apple_language() -> Option<Lang> {
    let out = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).stdin(std::process::Stdio::null()).output().ok()?;
    String::from_utf8_lossy(&out.stdout).split('"').skip(1).step_by(2).find_map(Lang::of_tag)
}

/// A text of the program: the key, the words of the language, the placeholders {0}, {1}... filled.
macro_rules! keys {
    ($($(#[$m:meta])* $k:ident,)*) => {
        /// The texts of the program.
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[allow(dead_code)] // each system uses its own
        pub enum K { $($k,)* }

        /// Every key, and its name.
        #[allow(dead_code)]
        pub const ALL: &[(K, &str)] = &[$((K::$k, stringify!($k)),)*];
    };
}

keys! {
    BannerTagline,
    SendLine,
    InClipboard,
    NoClipboard,
    ScanQr,
    StaysAwake,
    NoSleep,
    NoSleepPhone,
    NoSleepComputer,
    Waiting,
    ServiceRunsHere,
    PressEnterClose,
    HowReach,
    WayHere,
    WayHereWhen,
    WayInternet,
    WayInternetWhen,
    WayRelay,
    WayRelayWhen,
    WayDirect,
    WayDirectWhen,
    Settings,
    SettingsWhen,
    Language,
    LanguageWhen,
    PressWayLast,
    PressWay,
    RelayTo,
    RelayAppAbout,
    RelayRdp,
    RelayRdpAbout,
    RelayPort,
    RelayPortAbout,
    PressRelayLast,
    PressRelay,
    AskPortLast,
    AskPort,
    HintPort,
    StayAwakeShort,
    AskRelayLast,
    AskRelay,
    HintRelay,
    AskPasswordSame,
    AskPassword,
    HintPassword,
    WhatMay,
    WhatInput,
    WhatClipboard,
    WhatFiles,
    WhatSound,
    WhatMicrophone,
    WhatPrivacy,
    WhatRestart,
    WhatBrowse,
    WhatChange,
    WhatFileLog,
    WhatService,
    WhatToken,
    NameChange,
    NameBrowse,
    NameFileLog,
    NameToken,
    PressKeyBack,
    ServiceNext,
    ChangeNeedsBrowse,
    TokenNew,
    LanguagePick,
    ChooseWayFirst,
    ServiceDirect,
    ConfirmInstall,
    ServiceStarting,
    ServiceRunsNow,
    ServiceNoLine,
    NotConfirmedNoService,
    ServiceCannotMake,
    ConfirmRemove,
    ServiceRemoved,
    ServiceStillThere,
    NotConfirmedStays,
    ServiceCannotRemove,
    PressEnterService,
    ServiceDescription,
    NotKept,
    GdiIgnored,
    NoneOf,
    ErrDirectRelay,
    ErrRelay,
    ErrForward,
    ErrLang,
    HelpDeny,
    HelpAllow,
    HelpToken,
    HelpSoftware,
    HelpGdi,
    HelpRelay,
    HelpForward,
    HelpDirect,
    HelpLang,
    AsAdministrator,
    FillAddress,
    SendOneOf,
    LineNetwork,
    LineInternet,
    RefusedLocked,
    RefusedTokenOne,
    RefusedTokenOther,
    RefusedFull,
    InControlsOne,
    InControlsOther,
    TakesControl,
    LeftOne,
    LeftOther,
    RelayErrShape,
    RelayErrReadPort,
    RelayErrReadPart,
    RelayErrReadKey,
    RelayErrKeeper,
    RelayErrPoint,
    RelayErrKey,
    RelayNewAddress,
    LineIsNew,
    RelayHttps,
    RelayChanges,
    RelayMayChange,
    RelayBetween,
    RelayError,
    PortAnswers,
    PortNothingRdp,
    PortNothingYet,
    RdpGuess,
    RdpPassword,
    ReachRdp,
    ReachProgram,
    CameFailed,
    CameJoined,
    CameGone,
    DirectPasteAgain,
    DirectPaste,
    DirectHint,
    NotPageLine,
    RouterNewPort,
    AnswerReady,
    NoStunAnswered,
    PagePicky,
    PageStrict,
    NoDirectWay,
    PageTriesDirect,
    DirectWayError,
    PageGone,
    PageSilent,
    PageBack,
    MetPage,
    LossyOn,
    LossyOff,
    PageLeft,
    PageDidNotCome,
    StunNone,
    RouterSymmetric,
    RouterPicky,
    RouterOpen,
    AdminAsk,
    AdminConfirmed,
    AdminDeclined,
    AdminPromptFailed,
    RightsLinux,
    RightsMac,
    RestartsComputer,
    RestartsComputerBack,
    RestartFailed,
    RestartPhone,
    RestartReason,
    WakeNone,
    WakeSentOne,
    WakeSentOther,
    PrivacyOff,
    PrivacyFailed,
    PrivacyOn,
    PrivacyOffControl,
    PrivacyScreen,
    SoundOff,
    MicOff,
    MicCannotPlay,
    MicOn,
    SoundNoEncoder,
    SoundOn,
    SoundCannotCapture,
    ClipPictureFailed,
    ClipTextFailed,
    ClipNoThread,
    ClipTooBig,
    MarksNotShown,
    WaylandAsk,
    NoXServer,
    MacScreenRecording,
    MacAccessibility,
    PortalNotKept,
    PortalSharedOne,
    PortalSharedOther,
    ModeRestored,
    ModeChanged,
    ModeNotTaken,
    ModeNotTakenWhy,
    ModeWayland,
    PhoneNoViewerText,
    PhoneTextWent,
    PhoneNoViewerPicture,
    PhonePictureWent,
    PhoneNoInput,
    PhoneHostStopped,
    VideoNoStart,
    NoDisplay,
    DisplayShown,
    DisplayNotShown,
    NoH265,
    NoGpuEncoder,
    SavingPower,
    PassedOver,
    VideoSilent,
    DisplayChanged,
    // file activity and the browser of files
    FileLogNone,
    FileLogLast,
    FileLogAllOne,
    FileLogAllOther,
    FileLogEndOne,
    FileLogEndOther,
    PressFileLog,
    PressFileLogEnter,
    BrowseListNotTaken,
    BrowseChangeNotTaken,
    BrowseNoThread,
    BrowseNoThreadLabel,
}

/// The text of `k` in `lang`, the placeholders as they are.
pub fn text_in(lang: Lang, k: K) -> &'static str {
    match lang {
        Lang::En => en::text(k),
        Lang::ZhCn => zh_cn::text(k),
        Lang::ZhTw => zh_tw::text(k),
        Lang::Ja => ja::text(k),
        Lang::Ko => ko::text(k),
        Lang::De => de::text(k),
        Lang::Fr => fr::text(k),
        Lang::Es => es::text(k),
        Lang::Pt => pt::text(k),
        Lang::It => it::text(k),
    }
}

/// The text of `k` in the language now.
pub fn text(k: K) -> &'static str { text_in(current(), k) }

/// `k` in `lang` with {0}, {1}... replaced by `args`.
pub fn fmt_in(lang: Lang, k: K, args: &[&dyn Display]) -> String { fill(text_in(lang, k), args) }

/// `k` in the language now with {0}, {1}... replaced by `args`.
pub fn fmt(k: K, args: &[&dyn Display]) -> String { fill(text(k), args) }

/// The one of two texts of a count that the language says for `n`.
pub fn count(n: u64, one: K, other: K) -> K { if current().one(n) { one } else { other } }

fn fill(template: &str, args: &[&dyn Display]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find('}').and_then(|end| Some((after[..end].parse::<usize>().ok()?, end))) {
            Some((i, end)) if i < args.len() => {
                let _ = write!(out, "{}", args[i]);
                rest = &after[end + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The text of a key with its placeholders filled: `tr!( Settings )`, `tr!( NoneOf, name, list )`.
#[macro_export]
macro_rules! tr {
    ($k:ident $(, $a:expr)* $(,)?) => { $crate::lang::fmt($crate::lang::K::$k, &[$(&$a as &dyn std::fmt::Display),*]) };
}

/// The text of a count: `trn!( n, LeftOne, LeftOther, name, n )` - the key of the form `n` has in the language.
#[macro_export]
macro_rules! trn {
    ($n:expr, $one:ident, $other:ident $(, $a:expr)* $(,)?) => {
        $crate::lang::fmt($crate::lang::count(($n) as u64, $crate::lang::K::$one, $crate::lang::K::$other), &[$(&$a as &dyn std::fmt::Display),*])
    };
}

/// `say!` of a text of a key: `tsay!( "👋", Quiet, Left, name )`.
#[macro_export]
macro_rules! tsay {
    ($sign:expr, $tone:ident, $k:ident $(, $a:expr)* $(,)?) => { $crate::console::say($sign, $crate::console::Tone::$tone, $crate::tr!($k $(, $a)*)) };
}

/// `tsay!` of a count: `tsayn!( "👋", Quiet, n, LeftOne, LeftOther, name, n )`.
#[macro_export]
macro_rules! tsayn {
    ($sign:expr, $tone:ident, $n:expr, $one:ident, $other:ident $(, $a:expr)* $(,)?) => {
        $crate::console::say($sign, $crate::console::Tone::$tone, $crate::trn!($n, $one, $other $(, $a)*))
    };
}

// ── the width of text in the window ──

/// The columns `text` takes in a console: the letters of East Asia and the emoji take two, the marks that combine none.
pub fn columns(text: &str) -> usize {
    text.chars()
        .map(|c| match c as u32 {
            0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F => 0,
            0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xA000..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF
            | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1F64F | 0x1F900..=0x1F9FF | 0x20000..=0x3FFFD => 2,
            _ => 1,
        })
        .sum()
}

/// `text`, spaces after it up to `width` columns.
pub fn pad(text: &str, width: usize) -> String { format!("{text}{}", " ".repeat(width.saturating_sub(columns(text)))) }

#[cfg(test)]
mod tests {
    use super::*;

    /// The placeholders of a text, {0} {1}..., in order of appearance; a brace that is no placeholder fails.
    fn placeholders(text: &str) -> Vec<usize> {
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find(['{', '}']) {
            assert!(rest[at..].starts_with('{'), "a lone }} in {text:?}");
            let end = rest[at..].find('}').unwrap_or_else(|| panic!("a {{ without }} in {text:?}")) + at;
            found.push(rest[at + 1..end].parse::<usize>().unwrap_or_else(|_| panic!("a placeholder that is no number in {text:?}")));
            rest = &rest[end + 1..];
        }
        found.sort_unstable();
        found
    }

    /// Every language has every key ( the compiler sees to that ), none is empty, the placeholders of each are the ones of English, and
    /// no text has a character the program does not write: Russian is not one of the languages.
    #[test]
    fn every_language_has_every_key() {
        for (k, name) in ALL {
            let english = text_in(Lang::En, *k);
            assert!(!english.is_empty(), "{name} is empty in English");
            assert!(!english.contains('—'), "{name}: no em dash in English");
            let wanted = placeholders(english);
            for lang in Lang::ALL {
                let t = text_in(lang, *k);
                assert!(!t.trim().is_empty(), "{name} is empty in {}", lang.code());
                assert_eq!(placeholders(t), wanted, "{name} has other placeholders in {}: {t}", lang.code());
                assert!(!t.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c)), "{name} has Cyrillic in {}", lang.code());
                assert!(!t.starts_with(' '), "{name} in {}: no space at the start", lang.code());
            }
        }
        assert_eq!(ALL.len(), ALL.iter().map(|(_, n)| *n).collect::<std::collections::HashSet<_>>().len());
    }

    /// A text that asks for the answer ends with `: ` or `›` in English, and so it does in every language: the cursor stands after it.
    #[test]
    fn the_prompts_keep_their_tail() {
        for (k, name) in ALL {
            let english = text_in(Lang::En, *k);
            if english.ends_with(' ') {
                for lang in Lang::ALL {
                    assert!(text_in(lang, *k).ends_with(' '), "{name} in {} must end with a space: the answer is typed after it", lang.code());
                }
            }
        }
    }

    /// The signs and the options in a text stay as they are in English: the line of the relay, the names of the options.
    #[test]
    fn what_is_not_translated_stays() {
        let keep = |k: K, words: &[&str]| {
            for lang in Lang::ALL {
                for w in words {
                    assert!(text_in(lang, k).contains(w), "{k:?} in {} lost {w}", lang.code());
                }
            }
        };
        keep(K::HelpDeny, &["input", "clipboard", "files", "sound", "microphone", "privacy", "restart"]);
        keep(K::HelpAllow, &["browse", "modify"]);
        keep(K::HelpToken, &["--token", "RDP_TOKEN", "adhoc-remotedesk.settings"]);
        keep(K::HelpRelay, &["--relay-password", "RDP_RELAY_PASSWORD", "👉", "🌐", "40000"]);
        keep(K::HelpLang, &["en", "zh-CN", "zh-TW", "ja", "ko", "de", "fr", "es", "pt", "it", "auto"]);
        keep(K::HelpForward, &["--relay", "3389"]);
        keep(K::HintRelay, &["Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉", "198.51.100.9:40000🌐40000👉"]);
        keep(K::ErrRelay, &["--relay", "--relay-password", "RDP_RELAY_PASSWORD", "👉", "🌐"]);
        keep(K::ErrForward, &["--forward", "--relay"]);
        keep(K::ErrDirectRelay, &["--direct", "--relay"]);
        keep(K::ErrLang, &["--lang"]);
        keep(K::GdiIgnored, &["--gdi"]);
        keep(K::DirectPaste, &["rd1o."]);
        keep(K::DirectPasteAgain, &["rd1o."]);
        keep(K::NotPageLine, &["rd1o."]);
        keep(K::ServiceNoLine, &["adhoc-remotedesk-service.log"]);
        keep(K::ServiceStillThere, &["adhoc-remotedesk-service.log"]);
        keep(K::PressWay, &["1", "2", "3", "4"]);
        keep(K::PressWayLast, &["1", "2", "3", "4"]);
        keep(K::ChangeNeedsBrowse, &["0"]);
        keep(K::ServiceNext, &["8"]);
        keep(K::ServiceRunsHere, &["5"]);
        keep(K::HelpToken, &["5", "9"]);
        keep(K::WhatFileLog, &["F"]);
        keep(K::PressFileLog, &["F"]);
        keep(K::PressFileLogEnter, &["F", "Enter"]);
        keep(K::FileLogEndOne, &["F"]);
        keep(K::FileLogEndOther, &["F"]);
        keep(K::RelayMayChange, &["🌐", "👉"]);
        keep(K::RelayBetween, &["🌐✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐"]);
    }

    /// The count has the one of its two texts the language says, and the languages with one form have the same text in both.
    #[test]
    fn the_counts_follow_the_language() {
        let pairs: Vec<(K, K)> = ALL.iter().filter_map(|(k, n)| n.strip_suffix("One").map(|base| (*k, ALL.iter().find(|(_, o)| *o == format!("{base}Other")).unwrap_or_else(|| panic!("{n} has no Other")).0))).collect();
        assert!(!pairs.is_empty());
        for (one, other) in pairs {
            for lang in [Lang::ZhCn, Lang::ZhTw, Lang::Ja, Lang::Ko] {
                assert_eq!(text_in(lang, one), text_in(lang, other), "{one:?} in {}: one form", lang.code());
            }
        }
        for (lang, n, one) in [(Lang::En, 0, false), (Lang::En, 1, true), (Lang::En, 2, false), (Lang::Fr, 0, true), (Lang::Fr, 1, true), (Lang::Fr, 2, false), (Lang::Pt, 0, true), (Lang::De, 0, false), (Lang::It, 1, true), (Lang::Es, 5, false), (Lang::Ja, 1, false), (Lang::Ko, 1, false), (Lang::ZhCn, 1, false)] {
            assert_eq!(lang.one(n), one, "{lang:?} {n}");
        }
    }

    /// Every key is used by the code: the source is read - the words of a key that nobody says are dead weight in ten languages.
    #[test]
    fn every_key_is_used() {
        fn walk(dir: &std::path::Path, out: &mut String) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().is_some_and(|n| n != "lang") {
                        walk(&path, out);
                    }
                } else if path.extension().is_some_and(|e| e == "rs") && path.file_name().is_some_and(|n| n != "lang.rs") {
                    out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
                }
            }
        }
        let mut code = String::new();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        walk(&src, &mut code);
        // lang.rs itself says a key or two ( the wrong `--lang` ): its code, not the list of the keys nor its tests
        let own = std::fs::read_to_string(src.join("lang.rs")).unwrap();
        let (list, rest) = (own.find("keys! {").unwrap(), own.find("/// The text of `k` in `lang`").unwrap());
        code.push_str(&own[..list]);
        code.push_str(&own[rest..own.find("#[cfg(test)]").unwrap()]);
        let words: std::collections::HashSet<&str> = code.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
        for (_, name) in ALL {
            assert!(words.contains(name), "the key {name} is used nowhere");
        }
    }

    #[test]
    fn the_language_of_a_tag() {
        for (tag, lang) in [
            ("en", Some(Lang::En)), ("en_US.UTF-8", Some(Lang::En)), ("zh-CN", Some(Lang::ZhCn)), ("zh_CN.UTF-8", Some(Lang::ZhCn)), ("zh-SG", Some(Lang::ZhCn)),
            ("zh-Hans-CN", Some(Lang::ZhCn)), ("zh", Some(Lang::ZhCn)), ("zh-TW", Some(Lang::ZhTw)), ("zh_HK", Some(Lang::ZhTw)), ("zh-MO", Some(Lang::ZhTw)),
            ("zh-Hant", Some(Lang::ZhTw)), ("zh-Hant-TW", Some(Lang::ZhTw)), ("ja-JP", Some(Lang::Ja)), ("ja_JP.eucJP", Some(Lang::Ja)), ("ko", Some(Lang::Ko)),
            ("de-AT", Some(Lang::De)), ("de_DE@euro", Some(Lang::De)), ("fr-CA", Some(Lang::Fr)), ("es-419", Some(Lang::Es)), ("pt-BR", Some(Lang::Pt)),
            ("pt_PT", Some(Lang::Pt)), ("it-CH", Some(Lang::It)), ("IT", Some(Lang::It)), ("ru-RU", None), ("C", None), ("POSIX", None), ("", None), ("xx", None),
        ] {
            assert_eq!(Lang::of_tag(tag), lang, "{tag}");
        }
        for lang in Lang::ALL {
            assert_eq!(Lang::of_tag(lang.code()), Some(lang));
        }
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    fn the_language_of_the_variables() {
        let vars = |v: [&str; 4]| v.map(String::from);
        assert_eq!(of_variables(&vars(["", "", "", "de_DE.UTF-8"])), Some(Lang::De));
        assert_eq!(of_variables(&vars(["", "fr_FR.UTF-8", "", "de_DE.UTF-8"])), Some(Lang::Fr));
        assert_eq!(of_variables(&vars(["ru:ja:en", "", "", ""])), Some(Lang::Ja));
        assert_eq!(of_variables(&vars(["", "C", "", "de_DE.UTF-8"])), None); // LC_ALL=C is the one that rules
        assert_eq!(of_variables(&vars(["", "", "", "ru_RU.UTF-8"])), None);
        assert_eq!(of_variables(&vars(["", "", "", ""])), None);
    }

    #[test]
    fn the_option() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(option(&args(&["--direct"])), None);
        assert_eq!(option(&args(&["--lang", "ja"])), Some(Ok(Some(Lang::Ja))));
        assert_eq!(option(&args(&["--token", "x", "--lang=zh-TW"])), Some(Ok(Some(Lang::ZhTw))));
        assert_eq!(option(&args(&["--lang", "auto"])), Some(Ok(None)));
        assert_eq!(option(&args(&["--lang", "ru"])), Some(Err("ru".into())));
        assert_eq!(option(&args(&["--lang"])), None);
    }

    #[test]
    fn the_words_are_filled() {
        assert_eq!(fill("{1} before {0}, {0} again, {2}", &[&"a", &7]), "7 before a, a again, {2}");
        assert_eq!(fill("{0}", &[&"…"]), "…");
        assert_eq!(fill("no placeholder {x} here {", &[]), "no placeholder {x} here {");
    }

    #[test]
    fn the_width_of_the_names() {
        assert_eq!(columns("English"), 7);
        assert_eq!(columns("简体中文"), 8);
        assert_eq!(columns("日本語"), 6);
        assert_eq!(columns("한국어"), 6);
        assert_eq!(columns("Français"), 8);
        assert_eq!(pad("日本語", 10), "日本語    ");
        assert_eq!(pad("abc", 2), "abc");
        for lang in Lang::ALL {
            assert!(columns(lang.name()) > 0);
        }
    }
}
