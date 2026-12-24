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
use windows::Win32::Security::{
    AddAccessAllowedAceEx, CreateWellKnownSid, DuplicateTokenEx, InitializeAcl, InitializeSecurityDescriptor, SecurityIdentification, SetFileSecurityW,
    SetSecurityDescriptorDacl, SetTokenInformation, TokenPrimary, TokenSessionId, WinBuiltinAdministratorsSid, WinBuiltinUsersSid, WinLocalSystemSid, ACE_FLAGS, ACL,
    ACL_REVISION, CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, OBJECT_INHERIT_ACE, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR, TOKEN_ALL_ACCESS, WELL_KNOWN_SID_TYPE,
};
use windows::Win32::System::SystemServices::SECURITY_DESCRIPTOR_REVISION;
use windows::Win32::Storage::FileSystem::{CreateFileW, SetFilePointerEx, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, FILE_END, FILE_SHARE_READ, OPEN_ALWAYS};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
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
/// The file the worker writes its line to, for the menu that made the service: see `hand_over_line`.
const LINE: &str = "adhoc-remotedesk.line";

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
    let origin = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let to = folder();
    copy_program(&to)?;
    let _ = std::fs::remove_file(to.join(LINE)); // the line of the service before this one is of no use
    // the folder of the worker in ProgramData, for what it keeps there for the users - the pastes -: made now, as the administrator, so that no
    // user makes it first
    if let Some(data) = std::env::var_os("ProgramData") {
        let base = PathBuf::from(data).join("AdHoc RemoteDesk");
        if std::fs::create_dir_all(&base).is_ok() {
            let _ = protect_folder(&base);
        }
    }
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
        let mut description: Vec<u16> = tr!(ServiceDescription).encode_utf16().chain([0]).collect();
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
    if let Some(origin) = origin.filter(|o| *o != to) {
        hand_over_line(&to, &origin);
    }
    Ok(to)
}

/// The worker writes its line - the token is in it - where the system and the administrators alone read it, the folder of the service.
/// The menu that made the service runs as the user, not elevated, and reads it beside its own program, with its settings, which hold
/// the same token: this process, which runs elevated, waits for the line of the worker and puts a copy there.
fn hand_over_line(service: &Path, origin: &Path) {
    for _ in 0..80 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        if let Some(line) = std::fs::read_to_string(service.join(LINE)).ok().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()) {
            let _ = crate::session::write_secret(&origin.join(LINE), line.as_bytes());
            return;
        }
    }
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

/// The program, its library of encryption, its key and its settings into `to`: the program in use there is moved aside first, it cannot be
/// written over while it runs. The key and the settings hold the secrets: they are written as `protect` says, not copied.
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
        let secret = name == "host.key" || name == "adhoc-remotedesk.settings";
        // no other library: what lies beside the program of the installer is not all of it to be run by the system
        let wanted = name == "adhoc-remotedesk.exe" || (name.starts_with("libadhoc-crypto-") && name.ends_with(".dll")) || secret;
        if !wanted || !path.is_file() {
            continue;
        }
        let target = to.join(entry.file_name());
        if secret {
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            crate::session::write_secret(&target, &bytes).map_err(|e| format!("{}: {e}", target.display()))?;
            continue;
        }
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

// ── the files of the secrets ──

/// `file` is kept as the service keeps its secrets - the service folder or the worker - or not: then it is as it is, the program of a user.
pub fn protect_if_service(file: &Path) -> std::io::Result<()> {
    if crate::session::autostart() || lies_in(file, &folder()) {
        protect(file)
    } else {
        Ok(())
    }
}

/// `file` is in `folder`, the names without regard to case.
fn lies_in(file: &Path, folder: &Path) -> bool {
    let plain = |p: &Path| std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase();
    let (file, folder) = (plain(file), plain(folder));
    file.strip_prefix(&folder).is_some_and(|rest| rest.starts_with('\\'))
}

/// The files of the secrets: the system and the administrators read and write them, nobody else of the computer, and what the folder
/// above gives - `Users` can read a file of Program Files - is not inherited.
pub fn protect(file: &Path) -> std::io::Result<()> {
    use windows::Win32::Storage::FileSystem::FILE_ALL_ACCESS;
    set_dacl(file, &[(WinLocalSystemSid, FILE_ALL_ACCESS.0, ACE_FLAGS(0)), (WinBuiltinAdministratorsSid, FILE_ALL_ACCESS.0, ACE_FLAGS(0))])
}

/// A folder of the service in `ProgramData`: the system and the administrators write it, the users read and enter it - what the user
/// copies from a paste is there - and no user adds an entry to it. What is made in it inherits that.
pub fn protect_folder(folder: &Path) -> std::io::Result<()> {
    use windows::Win32::Storage::FileSystem::{FILE_ALL_ACCESS, FILE_GENERIC_EXECUTE, FILE_GENERIC_READ};
    let inherit = ACE_FLAGS(CONTAINER_INHERIT_ACE.0 | OBJECT_INHERIT_ACE.0);
    set_dacl(
        folder,
        &[
            (WinLocalSystemSid, FILE_ALL_ACCESS.0, inherit),
            (WinBuiltinAdministratorsSid, FILE_ALL_ACCESS.0, inherit),
            (WinBuiltinUsersSid, FILE_GENERIC_READ.0 | FILE_GENERIC_EXECUTE.0, inherit),
        ],
    )
}

/// The DACL of `path` set to what `grants` say - a well known account, the rights, the inheritance - and protected: what the folder
/// above gives is not inherited.
fn set_dacl(path: &Path, grants: &[(WELL_KNOWN_SID_TYPE, u32, ACE_FLAGS)]) -> std::io::Result<()> {
    let fail = |e: windows::core::Error| std::io::Error::from_raw_os_error(e.code().0 & 0xFFFF);
    // SAFETY: calls of the system on buffers that live through them: the accounts, the list of rights, the descriptor that holds it.
    unsafe {
        let mut sids = vec![[0u8; 68]; grants.len()]; // SECURITY_MAX_SID_SIZE
        for ((kind, _, _), sid) in grants.iter().zip(sids.iter_mut()) {
            let mut size = sid.len() as u32;
            CreateWellKnownSid(*kind, None, Some(PSID(sid.as_mut_ptr() as _)), &mut size).map_err(fail)?;
        }
        let mut list = [0u32; 128]; // 512 bytes, aligned for ACL: three accounts take 240 at the most
        let acl = list.as_mut_ptr() as *mut ACL;
        InitializeAcl(acl, std::mem::size_of_val(&list) as u32, ACL_REVISION).map_err(fail)?;
        for ((_, rights, flags), sid) in grants.iter().zip(sids.iter_mut()) {
            AddAccessAllowedAceEx(acl, ACL_REVISION, *flags, *rights, PSID(sid.as_mut_ptr() as _)).map_err(fail)?;
        }
        let mut descriptor = SECURITY_DESCRIPTOR::default();
        let at = PSECURITY_DESCRIPTOR(&mut descriptor as *mut _ as _);
        InitializeSecurityDescriptor(at, SECURITY_DESCRIPTOR_REVISION).map_err(fail)?;
        SetSecurityDescriptorDacl(at, true, Some(acl), false).map_err(fail)?;
        SetFileSecurityW(&HSTRING::from(path.as_os_str()), DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION, at).ok().map_err(fail)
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
        // the name is of this service alone: an event that is there already was made by another, which could set it at will
        let sas = CreateEventW(None, false, false, SAS).ok().filter(|event| {
            let squatted = windows::Win32::Foundation::GetLastError() == windows::Win32::Foundation::ERROR_ALREADY_EXISTS;
            if squatted {
                let _ = CloseHandle(*event);
                log("the event of Ctrl+Alt+Del is made by another program: no Ctrl+Alt+Del for the viewers");
            }
            !squatted
        });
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
        // from the system folder alone: the folder of the program, and the ones of the path, are not looked in
        let Ok(library) = LoadLibraryExW(w!("sas.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return log("no sas.dll") };
        let Some(send) = GetProcAddress(library, windows::core::s!("SendSAS")) else { return log("no SendSAS") };
        let send: unsafe extern "system" fn(i32) = std::mem::transmute(send);
        send(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The DACL of `path` as SDDL, as PowerShell reads it - the same on every language of Windows. None - there is no PowerShell.
    fn sddl(path: &Path) -> Option<String> {
        let out = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", "(Get-Acl -LiteralPath $env:ACL_OF).Sddl"])
            .env("ACL_OF", path)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        out.status.success().then_some(text)
    }

    /// The `D:` part of an SDDL: its flags and its entries.
    fn dacl(sddl: &str) -> &str { sddl.split_once("D:").map_or("", |(_, d)| d.split("S:").next().unwrap_or(d)) }

    /// A file of the secrets is for the system and the administrators alone and takes nothing from its folder - no `Users` in it, no
    /// inherited entry - and the user of the profile ( the owner ) still can remove it. A file the user made before is protected the same.
    #[test]
    fn a_file_of_secrets_is_for_the_system_and_the_administrators() {
        let dir = crate::os::TestDir::new("secrets-acl");
        let file = dir.join("host.key");
        std::fs::write(&file, b"secret").unwrap();
        protect(&file).unwrap();
        let Some(all) = sddl(&file) else { return println!("no PowerShell: the entries are not read") };
        let d = dacl(&all);
        assert!(d.starts_with('P'), "the DACL is not protected: {all}");
        assert_eq!(d.matches('(').count(), 2, "{all}");
        assert!(d.contains("(A;;FA;;;SY)") && d.contains("(A;;FA;;;BA)"), "{all}");
        assert!(!d.contains(";;;BU)") && !d.contains(";;;AU)") && !d.contains(";;;WD)"), "{all}");
        // protected again, on a file that is there and has content: no change
        protect(&file).unwrap();
        assert_eq!(dacl(&sddl(&file).unwrap()), d);
        // the owner may take its rights back ( it cannot read the file, or remove it, as it is )
        assert!(std::process::Command::new("icacls").arg(&file).args(["/reset", "/Q"]).output().is_ok_and(|r| r.status.success()));
        std::fs::remove_file(&file).unwrap();
    }

    /// The folder of the service: the system and the administrators write it, the users read it, all that is made in it inherits that.
    #[test]
    fn the_folder_of_the_service_is_read_by_the_users() {
        let dir = crate::os::TestDir::new("service-folder-acl");
        let folder = dir.join("AdHoc RemoteDesk");
        std::fs::create_dir(&folder).unwrap();
        protect_folder(&folder).unwrap();
        let all = sddl(&folder);
        // the owner takes its rights back, or the folder cannot be removed: the entries are read first
        let reset = std::process::Command::new("icacls").arg(&folder).args(["/reset", "/Q"]).output();
        let Some(all) = all else { return println!("no PowerShell: the entries are not read") };
        assert!(reset.is_ok_and(|r| r.status.success()));
        let d = dacl(&all);
        assert!(d.starts_with('P'), "{all}");
        assert_eq!(d.matches('(').count(), 3, "{all}");
        assert!(d.contains("(A;OICI;FA;;;SY)") && d.contains("(A;OICI;FA;;;BA)") && d.contains(";;;BU)"), "{all}");
        assert!(!d.contains("(A;OICI;FA;;;BU)"), "{all}");
    }
}
