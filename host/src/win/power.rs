// The restart of Windows: the right to shut the system down is taken - a user has it, off till asked; the service has it - and the
// system restarts at once, the programs that hang closed by force.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    TOKEN_QUERY,
};
use windows::Win32::System::Shutdown::{
    InitiateSystemShutdownExW, SHTDN_REASON_FLAG_PLANNED, SHTDN_REASON_MAJOR_OTHER, SHTDN_REASON_MINOR_OTHER,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Restarts the system now: Err - it refused.
pub fn restart() -> Result<(), String> {
    // SAFETY: calls of the system with handles of this process, closed here.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).map_err(|e| e.to_string())?;
        let mut luid = LUID::default();
        let looked = LookupPrivilegeValueW(PCWSTR::null(), w!("SeShutdownPrivilege"), &mut luid);
        let privileges = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
        let adjusted = looked.and_then(|_| AdjustTokenPrivileges(token, false, Some(&privileges), 0, None, None));
        let _ = CloseHandle(token);
        adjusted.map_err(|e| e.to_string())?;
        let reason: Vec<u16> = tr!(RestartReason).encode_utf16().chain([0]).collect();
        InitiateSystemShutdownExW(
            PCWSTR::null(),
            PCWSTR(reason.as_ptr()),
            0,
            true, // the programs are closed, unsaved work or not: nobody may be there to answer them
            true, // a restart, not a shutdown
            SHTDN_REASON_MAJOR_OTHER | SHTDN_REASON_MINOR_OTHER | SHTDN_REASON_FLAG_PLANNED,
        )
        .map_err(|e| e.to_string())
    }
}
