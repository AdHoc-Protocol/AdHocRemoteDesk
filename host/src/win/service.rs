// The program as a service of Windows: it starts with the system, before anyone logs in, and comes back by itself after a restart.
//
// `--install` ( as administrator, asked from the menu ): the program, its libraries, its key and its settings are copied into
// Program Files\AdHoc RemoteDesk; the service is made there - started by the system with Windows, restarted when it fails; Windows
// is let take Ctrl+Alt+Del from a service ( SoftwareSASGeneration ). The settings keep a token of their own then: the line stays the
// same from one start to the next, after a restart too.
// The service ( `--service`, run by the system ) owns nothing of a session: it starts the program again as the worker ( `--worker` ),
// run as the system in the session at the console - the one the screen shows - and starts it anew when another session takes the
// console, or the worker ends. The worker can go to the desktop of the login screen and of UAC ( `desktop` ); Ctrl+Alt+Del it asks
// of the service, which alone may make it ( `secure_attention` ). What the worker says goes to adhoc-remotedesk-service.log.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Security::{DuplicateTokenEx, SecurityIdentification, SetTokenInformation, TokenPrimary, TokenSessionId, SECURITY_ATTRIBUTES, TOKEN_ALL_ACCESS};
use windows::Win32::Storage::FileSystem::{CreateFileW, SetFilePointerEx, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_END, FILE_SHARE_READ, OPEN_ALWAYS};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::RemoteDesktop::WTSGetActiveConsoleSessionId;
use windows::Win32::System::Registry::{RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_DWORD, REG_OPTION_NON_VOLATILE};
use windows::Win32::System::Services::{
    ChangeServiceConfig2W, CloseServiceHandle, ControlService, CreateServiceW, DeleteService, OpenSCManagerW, OpenServiceW,
    RegisterServiceCtrlHandlerExW, SetServiceStatus, StartServiceCtrlDispatcherW, StartServiceW, SC_ACTION, SC_ACTION_RESTART,
    SC_MANAGER_ALL_ACCESS, SERVICE_ACCEPT_SESSIONCHANGE, SERVICE_ACCEPT_SHUTDOWN, SERVICE_ACCEPT_STOP, SERVICE_ALL_ACCESS,
    SERVICE_AUTO_START, SERVICE_CONFIG_DESCRIPTION, SERVICE_CONFIG_FAILURE_ACTIONS, SERVICE_CONTROL_SHUTDOWN, SERVICE_CONTROL_STOP,
    SERVICE_DESCRIPTIONW, SERVICE_ERROR_NORMAL, SERVICE_FAILURE_ACTIONSW, SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATUS,
    SERVICE_STATUS_HANDLE, SERVICE_STOPPED, SERVICE_STOP_PENDING, SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateProcessAsUserW, GetCurrentProcess, GetExitCodeProcess, OpenEventW, OpenProcessToken, SetEvent,
    TerminateProcess, WaitForMultipleObjects, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, EVENT_MODIFY_STATE, PROCESS_INFORMATION,
    STARTF_USESTDHANDLES, STARTUPINFOW,
};

const NAME: PCWSTR = w!("AdHocRemoteDesk");
/// The event the worker sets for Ctrl+Alt+Del: the service makes it.
const SAS: PCWSTR = w!("Global\\AdHocRemoteDeskSAS");
/// The log of the worker is begun anew past this many bytes.
const LOG_MOST: u64 = 1 << 20;

/// Where the service runs the program from.
pub fn folder() -> PathBuf {
    let programs = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
    programs.join("AdHoc RemoteDesk")
}

/// The service is there.
pub fn installed() -> bool {
    // SAFETY: handles of the service manager, closed here.
    unsafe {
        let Ok(manager) = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), 0x0001 /* SC_MANAGER_CONNECT */) else { return false };
        let service = OpenServiceW(manager, NAME, 0x0004 /* SERVICE_QUERY_STATUS */);
        if let Ok(s) = service {
            let _ = CloseServiceHandle(s);
        }
        let _ = CloseServiceHandle(manager);
        service.is_ok()
    }
}

/// Copies the program into `folder()` and makes the service there, started now and with every start of Windows. As administrator.
pub fn install() -> Result<PathBuf, String> {
    let to = folder();
    copy_program(&to)?;
    let exe = to.join("adhoc-remotedesk.exe");
    let command = HSTRING::from(format!("\"{}\" --service", exe.display()));
    // SAFETY: handles of the service manager, closed here; the structures live through the calls.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ALL_ACCESS).map_err(|e| format!("the service manager: {e}"))?;
        // one there before - of an older copy - goes first
        if let Ok(old) = OpenServiceW(manager, NAME, SERVICE_ALL_ACCESS) {
            let mut status = SERVICE_STATUS::default();
            let _ = ControlService(old, SERVICE_CONTROL_STOP, &mut status);
            let _ = DeleteService(old);
            let _ = CloseServiceHandle(old);
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
        let service = CreateServiceW(
            manager,
            NAME,
            w!("AdHoc RemoteDesk"),
            SERVICE_ALL_ACCESS,
            SERVICE_WIN32_OWN_PROCESS,
            SERVICE_AUTO_START,
            SERVICE_ERROR_NORMAL,
            &command,
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(), // LocalSystem
            PCWSTR::null(),
        );
        let service = match service {
            Ok(s) => s,
            Err(e) => {
                let _ = CloseServiceHandle(manager);
                return Err(format!("the service: {e}"));
            }
        };
        let mut description: Vec<u16> = "Lets the viewer of AdHoc RemoteDesk in: at the login screen, and after a restart".encode_utf16().chain([0]).collect();
        let info = SERVICE_DESCRIPTIONW { lpDescription: PWSTR(description.as_mut_ptr()) };
        let _ = ChangeServiceConfig2W(service, SERVICE_CONFIG_DESCRIPTION, Some(&info as *const _ as _));
        // failed: started again in 5 seconds, every time
        let mut actions = [SC_ACTION { Type: SC_ACTION_RESTART, Delay: 5_000 }; 3];
        let failure = SERVICE_FAILURE_ACTIONSW { dwResetPeriod: 86_400, cActions: actions.len() as u32, lpsaActions: actions.as_mut_ptr(), ..Default::default() };
        let _ = ChangeServiceConfig2W(service, SERVICE_CONFIG_FAILURE_ACTIONS, Some(&failure as *const _ as _));
        allow_secure_attention();
        let started = StartServiceW(service, None);
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
        started.map_err(|e| format!("the service does not start: {e}"))?;
    }
    Ok(to)
}

/// Stops the service and removes it; the folder of the program stays, with its key and settings. As administrator.
pub fn uninstall() -> Result<(), String> {
    // SAFETY: as in `install`.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ALL_ACCESS).map_err(|e| format!("the service manager: {e}"))?;
        let service = OpenServiceW(manager, NAME, SERVICE_ALL_ACCESS).map_err(|e| format!("the service: {e}"));
        let result = service.and_then(|service| {
            let mut status = SERVICE_STATUS::default();
            let _ = ControlService(service, SERVICE_CONTROL_STOP, &mut status);
            let deleted = DeleteService(service).map_err(|e| format!("the service is not removed: {e}"));
            let _ = CloseServiceHandle(service);
            deleted
        });
        let _ = CloseServiceHandle(manager);
        result
    }
}

/// The program, its libraries, its key and its settings into `to`: the program in use there is moved aside first, it cannot be
/// written over while it runs.
fn copy_program(to: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let from = exe.parent().ok_or("the folder of the program")?.to_path_buf();
    std::fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    if from == to {
        return Ok(());
    }
    for entry in std::fs::read_dir(&from).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let wanted = name == "adhoc-remotedesk.exe" || name.ends_with(".dll") || name == "host.key" || name == "adhoc-remotedesk.settings";
        if !wanted || !path.is_file() {
            continue;
        }
        let target = to.join(entry.file_name());
        if target.exists() && std::fs::copy(&path, &target).is_err() {
            let aside = target.with_extension("old");
            let _ = std::fs::remove_file(&aside);
            std::fs::rename(&target, &aside).map_err(|e| format!("{}: {e}", target.display()))?;
        }
        std::fs::copy(&path, &target).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// Windows takes Ctrl+Alt+Del from a service: SoftwareSASGeneration = 1.
fn allow_secure_attention() {
    // SAFETY: a key of the registry opened and closed here; the value lives through the call.
    unsafe {
        let mut key = HKEY::default();
        let path = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System");
        if RegCreateKeyExW(HKEY_LOCAL_MACHINE, path, None, PCWSTR::null(), REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, None, &mut key, None).is_ok() {
            let one = 1u32.to_le_bytes();
            let _ = RegSetValueExW(key, w!("SoftwareSASGeneration"), None, REG_DWORD, Some(&one));
            let _ = windows::Win32::System::Registry::RegCloseKey(key);
        }
    }
}

/// The worker asks the service for Ctrl+Alt+Del: true - asked.
pub fn secure_attention() -> bool {
    if !crate::session::autostart() {
        return false;
    }
    // SAFETY: an event of the service, opened to be set and closed.
    unsafe {
        let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, SAS) else { return false };
        let set = SetEvent(event).is_ok();
        let _ = CloseHandle(event);
        set
    }
}

// ── the service, run by the system ──

static STATUS: AtomicIsize = AtomicIsize::new(0);
/// Set to stop the service.
static STOP: AtomicIsize = AtomicIsize::new(0);

/// Runs as the service: returns when the system stops it. Err - not started by the service manager.
pub fn run() -> Result<(), String> {
    let mut name: Vec<u16> = "AdHocRemoteDesk".encode_utf16().chain([0]).collect();
    let table = [SERVICE_TABLE_ENTRYW { lpServiceName: PWSTR(name.as_mut_ptr()), lpServiceProc: Some(service_main) }, SERVICE_TABLE_ENTRYW::default()];
    // SAFETY: the table lives until the dispatcher returns, when the service stops.
    unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) }.map_err(|e| format!("not a service: {e}"))
}

fn report(state: windows::Win32::System::Services::SERVICE_STATUS_CURRENT_STATE) {
    let status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: if state == SERVICE_RUNNING { SERVICE_ACCEPT_STOP | SERVICE_ACCEPT_SHUTDOWN | SERVICE_ACCEPT_SESSIONCHANGE } else { 0 },
        dwWaitHint: 10_000,
        ..Default::default()
    };
    // SAFETY: the handle the service manager gave; the status lives through the call.
    unsafe { let _ = SetServiceStatus(SERVICE_STATUS_HANDLE(STATUS.load(Ordering::Acquire) as _), &status); }
}

unsafe extern "system" fn handler(control: u32, _kind: u32, _data: *mut core::ffi::c_void, _context: *mut core::ffi::c_void) -> u32 {
    if control == SERVICE_CONTROL_STOP || control == SERVICE_CONTROL_SHUTDOWN {
        report(SERVICE_STOP_PENDING);
        let stop = STOP.load(Ordering::Acquire);
        if stop != 0 {
            // SAFETY: the event of `service_main`, live while it runs.
            let _ = unsafe { SetEvent(HANDLE(stop as _)) };
        }
    }
    0 // NO_ERROR: a change of the session is looked at by the loop itself
}

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut PWSTR) {
    // SAFETY: calls of the system; the events are closed when the service ends.
    unsafe {
        let Ok(status) = RegisterServiceCtrlHandlerExW(NAME, Some(handler), None) else { return };
        STATUS.store(status.0 as isize, Ordering::Release);
        report(SERVICE_START_PENDING);
        let Ok(stop) = CreateEventW(None, true, false, PCWSTR::null()) else { return report(SERVICE_STOPPED) };
        STOP.store(stop.0 as isize, Ordering::Release);
        let sas = CreateEventW(None, false, false, SAS).ok();
        report(SERVICE_RUNNING);
        supervise(stop, sas);
        if let Some(sas) = sas {
            let _ = CloseHandle(sas);
        }
        STOP.store(0, Ordering::Release);
        let _ = CloseHandle(stop);
        report(SERVICE_STOPPED);
    }
}

/// The worker in the session at the console: started, started again when it ends or another session takes the console, until `stop`.
unsafe fn supervise(stop: HANDLE, sas: Option<HANDLE>) {
    let mut worker: Option<(HANDLE, u32)> = None;
    let mut failures = 0u32;
    loop {
        // SAFETY: calls of the system with handles this loop owns.
        unsafe {
            let session = WTSGetActiveConsoleSessionId();
            let ended = worker.is_some_and(|(process, _)| {
                let mut code = 0u32;
                GetExitCodeProcess(process, &mut code).is_ok() && code != 259 // STILL_ACTIVE
            });
            let moved = worker.is_some_and(|(_, s)| s != session);
            if ended || moved {
                if let Some((process, _)) = worker.take() {
                    let _ = TerminateProcess(process, 0);
                    let _ = CloseHandle(process);
                }
            }
            if worker.is_none() && session != u32::MAX {
                match launch(session) {
                    Ok(process) => {
                        worker = Some((process, session));
                        failures = 0;
                    }
                    Err(e) => {
                        failures += 1;
                        log(&format!("the worker does not start in session {session}: {e}"));
                    }
                }
            }
            let mut waits = vec![stop];
            if let Some(sas) = sas {
                waits.push(sas);
            }
            // a worker that does not start is tried again, later each time: a second, up to half a minute
            let wait = 1_000 * failures.clamp(1, 30);
            let woke = WaitForMultipleObjects(&waits, false, wait);
            if woke == WAIT_OBJECT_0 {
                if let Some((process, _)) = worker.take() {
                    let _ = TerminateProcess(process, 0);
                    let _ = CloseHandle(process);
                }
                return;
            }
            if sas.is_some() && woke.0 == WAIT_OBJECT_0.0 + 1 {
                send_sas();
            }
        }
    }
}

/// The worker in `session`: this program run as the system there, on the desktop of that session, `--worker`, saying into the log.
unsafe fn launch(session: u32) -> Result<HANDLE, String> {
    // SAFETY: the token and the handles are closed here; the structures live through the calls.
    unsafe {
        let mut own = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &mut own).map_err(|e| e.to_string())?;
        let mut token = HANDLE::default();
        let duplicated = DuplicateTokenEx(own, TOKEN_ALL_ACCESS, None, SecurityIdentification, TokenPrimary, &mut token);
        let _ = CloseHandle(own);
        duplicated.map_err(|e| e.to_string())?;
        let placed = SetTokenInformation(token, TokenSessionId, &session as *const u32 as _, 4);
        if let Err(e) = placed {
            let _ = CloseHandle(token);
            return Err(e.to_string());
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
        let log = log_handle(&dir.join("adhoc-remotedesk-service.log"));
        let mut command: Vec<u16> = format!("\"{}\" --worker", exe.display()).encode_utf16().chain([0]).collect();
        let mut desktop: Vec<u16> = "winsta0\\default".encode_utf16().chain([0]).collect();
        let info = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(desktop.as_mut_ptr()),
            dwFlags: if log.is_some() { STARTF_USESTDHANDLES } else { Default::default() },
            hStdOutput: log.unwrap_or_default(),
            hStdError: log.unwrap_or_default(),
            ..Default::default()
        };
        let mut process = PROCESS_INFORMATION::default();
        let created = CreateProcessAsUserW(
            Some(token),
            PCWSTR::null(),
            Some(PWSTR(command.as_mut_ptr())),
            None,
            None,
            log.is_some(), // the log, to the worker
            CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
            None,
            &HSTRING::from(dir.as_os_str()),
            &info,
            &mut process,
        );
        let _ = CloseHandle(token);
        if let Some(log) = log {
            let _ = CloseHandle(log);
        }
        created.map_err(|e| e.to_string())?;
        let _ = CloseHandle(process.hThread);
        Ok(process.hProcess)
    }
}

/// The log of the worker, to append to - begun anew past `LOG_MOST` - as a handle the worker inherits.
unsafe fn log_handle(path: &Path) -> Option<HANDLE> {
    let fresh = std::fs::metadata(path).is_ok_and(|m| m.len() > LOG_MOST);
    let inherit = SECURITY_ATTRIBUTES { nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32, bInheritHandle: true.into(), ..Default::default() };
    // SAFETY: the path and the attributes live through the call.
    unsafe {
        let file = CreateFileW(
            &HSTRING::from(path.as_os_str()),
            GENERIC_WRITE.0,
            FILE_SHARE_READ,
            Some(&inherit),
            if fresh { CREATE_ALWAYS } else { OPEN_ALWAYS },
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
        .ok()?;
        let _ = SetFilePointerEx(file, 0, None, FILE_END);
        Some(file)
    }
}

/// A line of the service itself, into the log of the worker.
fn log(text: &str) {
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("adhoc-remotedesk-service.log")) {
            let _ = writeln!(f, "service: {text}");
        }
    }
}

/// Ctrl+Alt+Del, made by the service: SendSAS of sas.dll.
fn send_sas() {
    // SAFETY: the function of the library, as the system documents it: `void SendSAS(BOOL AsUser)`.
    unsafe {
        let Ok(library) = LoadLibraryW(w!("sas.dll")) else { return log("no sas.dll") };
        let Some(send) = GetProcAddress(library, windows::core::s!("SendSAS")) else { return log("no SendSAS") };
        let send: unsafe extern "system" fn(i32) = std::mem::transmute(send);
        send(0);
    }
}
