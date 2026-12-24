// What is under a point of the screen, for the files a viewer drops there ( src/files.rs ), and what is selected in the window of the
// file manager there.
//
// The window under the point is found as the user's mouse would: `WindowFromPoint` - not ours, the marks and the privacy shade are
// of this program and skipped. The desktop ( `Progman`, `WorkerW` ) is the Desktop folder of the user at the console. A window of
// Explorer ( `CabinetWClass` ) is its folder, asked of the shell through COM - on a thread of its own, in an apartment of its own,
// that answers in 300 ms or is given up. Any other window is a program: its name is shown, the files go to Downloads.
//
// The page sends a point, never a path: the path is found here, and what is not a plain folder of the file system - a virtual folder,
// a link, a junction - is Downloads.
//
// Not verified on a machine with the service: the shell windows belong to the session of the user at the console, and the worker
// of the service, run by the system, asks them with the token of that user ( `Impersonation` ) - the way it is meant to work, not
// tried. Not verified either: windows of Explorer run as administrator, Explorer with several tabs open ( the tab whose view is
// visible is taken ), more than one monitor with different scales.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::OnceLock;
use std::time::Duration;

use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, IServiceProvider, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::{GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IFolderView, IPersistFolder2, IShellBrowser, IShellItemArray, IShellView, IShellWindows, IWebBrowserApp, SHGetPathFromIDListW, ShellWindows, CSIDL_DESKTOP, SIGDN_FILESYSPATH,
    SVGIO_SELECTION, SWC_DESKTOP, SWFO_NEEDDISPATCH, SID_STopLevelBrowser,
};
use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GetClassNameW, GetWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, WindowFromPoint, GA_ROOT, GW_HWNDNEXT};

use crate::files::{label_of, plain_dir, Kind, Target};
use crate::gen::__::FractionalCoordinate;

/// How long the shell is waited for to tell the folder of a window.
const FOLDER_WAIT: Duration = Duration::from_millis(300);
/// How long it is waited for to list what is selected.
const SELECTION_WAIT: Duration = Duration::from_millis(2000);

/// What a window is, by its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Root {
    Desktop,
    Explorer,
    Other,
}

fn classify(class: &str) -> Root {
    match class {
        "Progman" | "WorkerW" => Root::Desktop,
        "CabinetWClass" | "ExploreWClass" => Root::Explorer,
        _ => Root::Other,
    }
}

/// The name of a program for the page: the file of its image without the folder and the extension, as `label_of` leaves it.
fn exe_label(image: &str) -> Option<String> {
    let name = image.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    };
    label_of(stem)
}

/// The label of a folder: its last part, as `label_of` leaves it.
fn folder_label(path: &Path) -> Option<String> { path.file_name().and_then(|n| label_of(&n.to_string_lossy())) }

/// What is under `at` on the screen of the machine.
pub fn probe(at: FractionalCoordinate) -> Target {
    let Some((x, y)) = super::input::pixel_of(at) else {
        crate::filelog::note("📥", crate::console::Tone::Quiet, "", "A drop at a display that is not there: Downloads".into());
        return Target::downloads();
    };
    probe_pixel(x, y)
}

/// What is under the pixel `x`, `y` of the virtual screen.
pub fn probe_pixel(x: i32, y: i32) -> Target {
    let Some(root) = (unsafe { root_at(x, y) }) else {
        return Target::downloads();
    };
    match classify(&class_of(root)) {
        Root::Desktop => match super::files::desktop().filter(|p| plain_dir(p)) {
            Some(path) => Target { kind: Kind::Desktop, label: folder_label(&path), path: Some(path) },
            None => {
                crate::filelog::note("📥", crate::console::Tone::Quiet, "", "The desktop has no folder to write to: Downloads".into());
                Target::downloads()
            }
        },
        Root::Explorer => match ask(Ask::Folder(root.0 as isize), FOLDER_WAIT) {
            Some(Answer::Folder(Some(path))) if plain_dir(&path) => Target { kind: Kind::Folder, label: folder_label(&path), path: Some(path) },
            Some(Answer::Folder(_)) => {
                crate::filelog::note("📥", crate::console::Tone::Quiet, "", "A window of the file manager with no plain folder ( a virtual one, or a link ): Downloads".into());
                Target::downloads()
            }
            _ => {
                crate::filelog::note("📥", crate::console::Tone::Quiet, "", "The file manager did not tell its folder: Downloads".into());
                Target::downloads()
            }
        },
        Root::Other => Target { kind: Kind::App, path: None, label: unsafe { exe_of(root) } },
    }
}

/// The files selected in the window of the file manager, or on the desktop, under `at`. Empty - nothing, or no such window.
pub fn selection(at: FractionalCoordinate) -> Vec<PathBuf> {
    let Some((x, y)) = super::input::pixel_of(at) else { return Vec::new() };
    let Some(root) = (unsafe { root_at(x, y) }) else { return Vec::new() };
    let ask_for = match classify(&class_of(root)) {
        Root::Desktop => Ask::Selection(0),
        Root::Explorer => Ask::Selection(root.0 as isize),
        Root::Other => return Vec::new(),
    };
    match ask(ask_for, SELECTION_WAIT) {
        Some(Answer::Selection(paths)) => paths,
        _ => Vec::new(),
    }
}

// ── the window under a point ──

fn ours(window: HWND) -> bool {
    let mut pid = 0u32;
    // SAFETY: a call of the system with a pointer to a local.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid == unsafe { GetCurrentProcessId() }
}

fn class_of(window: HWND) -> String {
    let mut name = [0u16; 128];
    // SAFETY: the buffer is as long as said.
    let n = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    String::from_utf16_lossy(&name[..n.min(name.len())])
}

/// The window at the top level under the pixel, not one of this program - its marks, the shade of the privacy are over every other
/// window: the first window of the others below them that holds the point.
///
/// # Safety
/// Calls of the system only.
unsafe fn root_at(x: i32, y: i32) -> Option<HWND> {
    super::desktop::follow_now_and_then(); // the desktop that has the input: the login screen has other windows
    let hit = WindowFromPoint(POINT { x, y });
    if hit.0.is_null() {
        return None;
    }
    let root = GetAncestor(hit, GA_ROOT);
    let root = if root.0.is_null() { hit } else { root };
    if !ours(root) {
        return Some(root);
    }
    let mut below = root;
    for _ in 0..256 {
        below = GetWindow(below, GW_HWNDNEXT).ok()?;
        if !IsWindowVisible(below).as_bool() || ours(below) {
            continue;
        }
        let mut rect = RECT::default();
        if GetWindowRect(below, &mut rect).is_ok() && x >= rect.left && x < rect.right && y >= rect.top && y < rect.bottom {
            return Some(below);
        }
    }
    None
}

/// The name of the program of a window: its image, without the folder and the extension.
///
/// # Safety
/// Calls of the system only.
unsafe fn exe_of(window: HWND) -> Option<String> {
    let mut pid = 0u32;
    GetWindowThreadProcessId(window, Some(&mut pid));
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buffer = [0u16; 1024];
    let mut size = buffer.len() as u32;
    let got = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size);
    let _ = CloseHandle(process);
    got.ok()?;
    exe_label(&String::from_utf16_lossy(&buffer[..size as usize]))
}

// ── the shell: on a thread of its own ──

enum Ask {
    /// The folder of the window of the file manager with this handle.
    Folder(isize),
    /// What is selected in the window with this handle; 0 - on the desktop.
    Selection(isize),
}

enum Answer {
    Folder(Option<PathBuf>),
    Selection(Vec<PathBuf>),
}

struct Job {
    ask:   Ask,
    reply: SyncSender<Answer>,
}

static WORKER: OnceLock<Option<SyncSender<Job>>> = OnceLock::new();

/// Asks the thread of the shell, waiting `wait` at most: None - it is busy ( a shell that hangs ), or late. Its answer, late, is dropped.
fn ask(ask: Ask, wait: Duration) -> Option<Answer> {
    let jobs = WORKER.get_or_init(|| {
        let (jobs, queue) = sync_channel::<Job>(4);
        let spawned = std::thread::Builder::new()
            .name("drop target".into())
            .spawn(move || {
                // SAFETY: a call of the system on the thread that lives as long as the program.
                let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
                for job in queue {
                    // as the user of the console under the service: it is the shell of that user that is asked
                    let answer = match super::files::Impersonation::begin() {
                        Ok(_as) => unsafe { run(&job.ask) },
                        Err(_) => empty(&job.ask),
                    };
                    let _ = job.reply.try_send(answer);
                }
            })
            .is_ok();
        spawned.then_some(jobs)
    });
    let jobs = jobs.as_ref()?;
    let (reply, answer) = sync_channel(1);
    jobs.try_send(Job { ask, reply }).ok()?;
    answer.recv_timeout(wait).ok()
}

fn empty(ask: &Ask) -> Answer {
    match ask {
        Ask::Folder(_) => Answer::Folder(None),
        Ask::Selection(_) => Answer::Selection(Vec::new()),
    }
}

/// # Safety
/// COM is initialised on this thread.
unsafe fn run(ask: &Ask) -> Answer {
    let Ok(windows) = CoCreateInstance::<_, IShellWindows>(&ShellWindows, None, CLSCTX_ALL) else { return empty(ask) };
    match *ask {
        Ask::Folder(root) => Answer::Folder(view_of(&windows, root).and_then(|v| folder_of(&v))),
        Ask::Selection(root) => Answer::Selection(view_of(&windows, root).map(|v| selected_in(&v)).unwrap_or_default()),
    }
}

/// The view of the folder shown in the window `root` of the file manager - the desktop, for 0. With tabs, the one that is shown.
unsafe fn view_of(windows: &IShellWindows, root: isize) -> Option<IShellView> {
    let service = |disp: windows::Win32::System::Com::IDispatch| -> Option<IShellView> {
        let provider: IServiceProvider = disp.cast().ok()?;
        let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser).ok()?;
        browser.QueryActiveShellView().ok()
    };
    if root == 0 {
        let (place, empty) = (VARIANT::from(CSIDL_DESKTOP as i32), VARIANT::default());
        let mut found = 0i32;
        let disp = windows.FindWindowSW(&place, &empty, SWC_DESKTOP, &mut found, SWFO_NEEDDISPATCH).ok()?;
        return service(disp);
    }
    let mut hidden = None;
    for i in 0..windows.Count().ok()? {
        let Ok(disp) = windows.Item(&VARIANT::from(i)) else { continue };
        let Ok(app) = disp.cast::<IWebBrowserApp>() else { continue };
        if app.HWND().map(|h| h.0) != Ok(root) {
            continue;
        }
        let Some(view) = service(disp) else { continue };
        // the views of the tabs not shown are hidden
        match view.GetWindow() {
            Ok(w) if !IsWindowVisible(w).as_bool() => hidden = hidden.or(Some(view)),
            _ => return Some(view),
        }
    }
    hidden
}

/// The folder a view shows, as a path of the file system; None - a virtual folder.
unsafe fn folder_of(view: &IShellView) -> Option<PathBuf> {
    let folder: IFolderView = view.cast().ok()?;
    let persist: IPersistFolder2 = folder.GetFolder().ok()?;
    let id = persist.GetCurFolder().ok()?;
    let mut path = [0u16; 260];
    let got = SHGetPathFromIDListW(id, &mut path).as_bool();
    CoTaskMemFree(Some(id as _));
    if !got {
        return None;
    }
    let n = path.iter().position(|&u| u == 0).unwrap_or(path.len());
    Some(PathBuf::from(String::from_utf16_lossy(&path[..n])))
}

/// The files and folders selected in a view, as paths of the file system.
unsafe fn selected_in(view: &IShellView) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let Ok(folder) = view.cast::<IFolderView>() else { return paths };
    let Ok(items) = folder.Items::<IShellItemArray>(SVGIO_SELECTION) else { return paths };
    for i in 0..items.GetCount().unwrap_or(0) {
        let Ok(item) = items.GetItemAt(i) else { continue };
        let Ok(name) = item.GetDisplayName(SIGDN_FILESYSPATH) else { continue };
        if let Ok(path) = name.to_string() {
            paths.push(PathBuf::from(path));
        }
        CoTaskMemFree(Some(name.0 as _));
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_by_their_classes() {
        assert_eq!(classify("Progman"), Root::Desktop);
        assert_eq!(classify("WorkerW"), Root::Desktop);
        assert_eq!(classify("CabinetWClass"), Root::Explorer);
        assert_eq!(classify("Notepad"), Root::Other);
        assert_eq!(classify("Shell_TrayWnd"), Root::Other);
    }

    #[test]
    fn labels_of_programs_and_folders() {
        assert_eq!(exe_label(r"C:\Program Files\Notepad++\notepad++.exe").as_deref(), Some("notepad++"));
        assert_eq!(exe_label("code.exe").as_deref(), Some("code"));
        assert_eq!(exe_label("noextension").as_deref(), Some("noextension"));
        assert_eq!(exe_label(""), None);
        assert_eq!(exe_label("a\u{202e}b\u{7}c.exe").as_deref(), Some("abc"));
        assert_eq!(exe_label(&format!("{}.exe", "x".repeat(100))).unwrap().chars().count(), 64);
        assert_eq!(folder_label(Path::new(r"C:\Users\me\Desktop")).as_deref(), Some("Desktop"));
        assert_eq!(folder_label(Path::new(r"C:\")), None);
    }

    /// By hand, on a desktop that may be disturbed for a moment: opens a window of Explorer on a folder of the temp directory, asks
    /// what is at the centre of the window, closes it. `cargo test --lib explorer_window -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn explorer_window() {
        use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowTextW, PostMessageW, WM_CLOSE};
        use windows::core::BOOL;
        use windows::Win32::Foundation::{LPARAM, WPARAM};

        let folder = std::env::temp_dir().join(format!("adhoc-drop-probe-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let title = folder.file_name().unwrap().to_string_lossy().into_owned();
        std::process::Command::new("explorer.exe").arg(&folder).spawn().unwrap();

        struct Search {
            title: String,
            found: Option<HWND>,
        }
        unsafe extern "system" fn each(window: HWND, lparam: LPARAM) -> BOOL {
            let search = &mut *(lparam.0 as *mut Search);
            let mut text = [0u16; 256];
            let n = GetWindowTextW(window, &mut text).max(0) as usize;
            if class_of(window) == "CabinetWClass" && String::from_utf16_lossy(&text[..n]).contains(&search.title) {
                search.found = Some(window);
                return BOOL(0);
            }
            BOOL(1)
        }
        let mut search = Search { title, found: None };
        for _ in 0..50 {
            unsafe {
                let _ = EnumWindows(Some(each), LPARAM(&mut search as *mut Search as isize));
            }
            if search.found.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let window = search.found.expect("the window of Explorer did not come");
        std::thread::sleep(Duration::from_millis(1500)); // it paints, and the shell registers it
        let mut rect = RECT::default();
        unsafe { GetWindowRect(window, &mut rect).unwrap() };
        let (x, y) = ((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
        let under = unsafe { root_at(x, y) };
        let target = probe_pixel(x, y);
        let nothing = selection_at_pixel(x, y);
        unsafe {
            let _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        println!("window {:?} at ({x}, {y}), the window there {:?}: {target:?}; selected {nothing:?}", window.0, under.map(|w| w.0));
        let _ = std::fs::remove_dir_all(&folder);
        if under == Some(window) {
            assert_eq!(target.kind, Kind::Folder);
            assert_eq!(target.path.as_deref().map(|p| p.to_string_lossy().to_lowercase()), Some(folder.to_string_lossy().to_lowercase()));
        } else {
            println!("another window is over the middle of the new one: not checked");
        }
    }

    fn selection_at_pixel(x: i32, y: i32) -> Vec<PathBuf> {
        let Some(root) = (unsafe { root_at(x, y) }) else { return Vec::new() };
        match ask(Ask::Selection(root.0 as isize), SELECTION_WAIT) {
            Some(Answer::Selection(paths)) => paths,
            _ => Vec::new(),
        }
    }
}
