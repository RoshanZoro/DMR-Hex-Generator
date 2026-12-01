use std::ffi::c_void;

use egui::Color32;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows_sys::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    DwmSetWindowAttribute,
};
use windows_sys::Win32::Security::Authorization::{SE_KERNEL_OBJECT, SetSecurityInfo};
use windows_sys::Win32::Security::Cryptography::{CRYPTPROTECTMEMORY_SAME_PROCESS, CryptProtectMemory, CryptUnprotectMemory};
use windows_sys::Win32::Security::{
    ACL, ACL_REVISION, AddAccessAllowedAce, DACL_SECURITY_INFORMATION, GetLengthSid, GetTokenInformation, InitializeAcl,
    PROTECTED_DACL_SECURITY_INFORMATION, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode};
use windows_sys::Win32::System::ErrorReporting::{WER_FAULT_REPORTING_FLAG_NOHEAP, WerSetFlags};
use windows_sys::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories, SetDllDirectoryW};
use windows_sys::Win32::System::Memory::{HeapEnableTerminationOnCorruption, HeapSetInformation};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcessToken, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    ProcessExtensionPointDisablePolicy, ProcessImageLoadPolicy, ProcessStrictHandleCheckPolicy, SetProcessMitigationPolicy,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_MONITOR};

use super::{Protection, State};

const SYNCHRONIZE: u32 = 0x0010_0000;

#[repr(C)]
struct OsVersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn RtlGetVersion(info: *mut OsVersionInfo) -> i32;
}

fn version() -> (u32, u32) {
    let mut v = OsVersionInfo { size: size_of::<OsVersionInfo>() as u32, major: 0, minor: 0, build: 0, platform: 0, csd: [0; 128] };
    unsafe { RtlGetVersion(&mut v) };
    (v.major, v.build)
}

pub fn os_name() -> String {
    let (major, build) = version();
    let name = if major >= 10 && build >= 22000 { "Windows 11" } else { "Windows 10" };
    format!("{name} (build {build})")
}

fn mitigation(policy: i32, flags: u32) -> bool {
    unsafe { SetProcessMitigationPolicy(policy, &flags as *const u32 as *const c_void, 4) != 0 }
}

/// Owner gets only query, terminate and synchronize rights on this process,
/// so other non-elevated processes cannot read or write its memory, inject
/// threads or duplicate its handles.
fn restrict_process_dacl() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut len = 0u32;
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut len);
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let ok = GetTokenInformation(token, TokenUser, buf.as_mut_ptr() as *mut c_void, len, &mut len) != 0;
        CloseHandle(token);
        if !ok {
            return false;
        }
        let sid = (*(buf.as_ptr() as *const TOKEN_USER)).User.Sid;
        let acl_len = size_of::<ACL>() as u32 + 16 + GetLengthSid(sid);
        let mut acl = vec![0u64; (acl_len as usize).div_ceil(8)];
        let acl = acl.as_mut_ptr() as *mut ACL;
        if InitializeAcl(acl, acl_len, ACL_REVISION) == 0
            || AddAccessAllowedAce(
                acl,
                ACL_REVISION,
                SYNCHRONIZE | PROCESS_QUERY_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
                sid,
            ) == 0
        {
            return false;
        }
        SetSecurityInfo(
            GetCurrentProcess(),
            SE_KERNEL_OBJECT,
            DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            acl,
            std::ptr::null(),
        ) == 0
    }
}

pub fn harden_process() -> Vec<Protection> {
    let mut out = Vec::new();
    unsafe {
        let dll = SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) != 0 && SetDllDirectoryW([0u16].as_ptr()) != 0;
        out.push(Protection::check(
            "DLL search order",
            dll,
            "System32 only; working directory removed",
            "could not restrict DLL search path",
        ));
        let heap = HeapSetInformation(std::ptr::null_mut(), HeapEnableTerminationOnCorruption, std::ptr::null(), 0) != 0;
        out.push(Protection::check("Heap integrity", heap, "terminate on corruption", "not enabled"));
    }
    out.push(Protection::check(
        "Process memory access",
        restrict_process_dacl(),
        "other processes denied read, write, inject and debug",
        "could not restrict process DACL",
    ));
    let ext = mitigation(ProcessExtensionPointDisablePolicy, 1);
    out.push(Protection::check(
        "Injection points",
        ext,
        "AppInit DLLs, global hooks and legacy IMEs blocked",
        "extension point policy refused",
    ));
    let img = mitigation(ProcessImageLoadPolicy, 0b111);
    out.push(Protection::check(
        "Image load policy",
        img,
        "no remote or low-integrity DLLs; System32 preferred",
        "image load policy refused",
    ));
    let handles = mitigation(ProcessStrictHandleCheckPolicy, 0b11);
    out.push(Protection::check("Strict handle checks", handles, "invalid handle use terminates", "not enabled"));
    unsafe {
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
        let wer = WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP) >= 0;
        out.push(Protection::check(
            "Crash reports",
            wer,
            "heap excluded from error reports; no fault dialog",
            "could not configure error reporting",
        ));
    }
    out
}

pub fn protect_window(hwnd: isize) -> Protection {
    let hwnd = hwnd as HWND;
    unsafe {
        if SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) != 0 {
            Protection::new("Screen capture shield", State::Active, "window excluded from screenshots, recording and screen sharing")
        } else if SetWindowDisplayAffinity(hwnd, WDA_MONITOR) != 0 {
            Protection::new("Screen capture shield", State::Partial, "window blacked out in captures (pre-2004 Windows)")
        } else {
            Protection::new("Screen capture shield", State::Failed, "display affinity refused")
        }
    }
}

fn colorref(c: Color32) -> u32 {
    c.r() as u32 | (c.g() as u32) << 8 | (c.b() as u32) << 16
}

pub fn style_window(hwnd: isize, dark: bool, caption: Color32, text: Color32, border: Color32) {
    let hwnd = hwnd as HWND;
    let set = |attr: i32, v: u32| unsafe {
        DwmSetWindowAttribute(hwnd, attr as u32, &v as *const u32 as *const c_void, 4);
    };
    set(DWMWA_USE_IMMERSIVE_DARK_MODE, dark as u32);
    if version().1 >= 22000 {
        set(DWMWA_CAPTION_COLOR, colorref(caption));
        set(DWMWA_TEXT_COLOR, colorref(text));
        set(DWMWA_BORDER_COLOR, colorref(border));
        set(DWMWA_WINDOW_CORNER_PREFERENCE, 3);
    }
}

pub fn exclude_from_dumps(_ptr: *mut u8, _len: usize) -> bool {
    false
}

pub fn sealing_available() -> bool {
    let mut probe = [0u8; 16];
    unsafe {
        CryptProtectMemory(probe.as_mut_ptr() as *mut c_void, 16, CRYPTPROTECTMEMORY_SAME_PROCESS) != 0
            && CryptUnprotectMemory(probe.as_mut_ptr() as *mut c_void, 16, CRYPTPROTECTMEMORY_SAME_PROCESS) != 0
            && probe == [0u8; 16]
    }
}

pub fn seal(ptr: *mut u8, len: usize) {
    let ok = unsafe { CryptProtectMemory(ptr as *mut c_void, len as u32, CRYPTPROTECTMEMORY_SAME_PROCESS) != 0 };
    assert!(ok, "memory sealing failed");
}

pub fn unseal(ptr: *mut u8, len: usize) {
    let ok = unsafe { CryptUnprotectMemory(ptr as *mut c_void, len as u32, CRYPTPROTECTMEMORY_SAME_PROCESS) != 0 };
    assert!(ok, "memory unsealing failed");
}

/// Lets a GUI-subsystem build print to the console it was started from.
pub fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE};
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if h.is_null() || h == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

/// The "Show animations in Windows" accessibility setting.
pub fn animations_enabled() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as *mut c_void, 0) };
    on != 0
}

pub const OPERATOR_METHOD: &str = "Windows Hello";

pub fn operator_available() -> bool {
    use windows::Security::Credentials::UI::{UserConsentVerifier, UserConsentVerifierAvailability};
    UserConsentVerifier::CheckAvailabilityAsync()
        .and_then(|op| op.join())
        .map(|a| a == UserConsentVerifierAvailability::Available)
        .unwrap_or(false)
}

pub fn verify_operator(hwnd: isize, message: &str) -> Result<bool, String> {
    use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows::core::HSTRING;
    use windows_future::IAsyncOperation;

    let interop = windows::core::factory::<UserConsentVerifier, IUserConsentVerifierInterop>().map_err(|e| e.message())?;
    let op: IAsyncOperation<UserConsentVerificationResult> = unsafe {
        interop.RequestVerificationForWindowAsync(windows::Win32::Foundation::HWND(hwnd as *mut c_void), &HSTRING::from(message))
    }
    .map_err(|e| e.message())?;
    match op.join().map_err(|e| e.message())? {
        UserConsentVerificationResult::Verified => Ok(true),
        UserConsentVerificationResult::Canceled => Ok(false),
        other => Err(format!("verification refused ({})", other.0)),
    }
}
