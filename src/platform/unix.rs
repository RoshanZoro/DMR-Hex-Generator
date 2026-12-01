use egui::Color32;

use super::{Protection, State};

pub fn os_name() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| s.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string())))
        .unwrap_or_else(|| std::env::consts::OS.to_string())
}

pub fn harden_process() -> Vec<Protection> {
    let mut out = Vec::new();
    unsafe {
        let core = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        out.push(Protection::check(
            "Core dumps",
            libc::setrlimit(libc::RLIMIT_CORE, &core) == 0,
            "disabled (RLIMIT_CORE 0)",
            "could not lower RLIMIT_CORE",
        ));
        #[cfg(target_os = "linux")]
        out.push(Protection::check(
            "Process memory access",
            libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) == 0,
            "not dumpable: ptrace and /proc/<pid>/mem denied to other processes",
            "PR_SET_DUMPABLE refused",
        ));
        #[cfg(target_os = "linux")]
        out.push(Protection::check(
            "Privilege escalation",
            libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0,
            "no_new_privs set",
            "PR_SET_NO_NEW_PRIVS refused",
        ));
    }
    out
}

pub fn protect_window(_hwnd: isize) -> Protection {
    Protection::new("Screen capture shield", State::Unavailable, "X11 and Wayland offer no per-window capture exclusion; keep keys masked")
}

pub fn style_window(_hwnd: isize, _dark: bool, _caption: Color32, _text: Color32, _border: Color32) {}

pub fn exclude_from_dumps(ptr: *mut u8, len: usize) -> bool {
    #[cfg(target_os = "linux")]
    unsafe {
        libc::madvise(ptr as *mut libc::c_void, len, libc::MADV_DONTDUMP) == 0
            && libc::madvise(ptr as *mut libc::c_void, len, libc::MADV_WIPEONFORK) == 0
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (ptr, len);
        false
    }
}

pub fn sealing_available() -> bool {
    false
}

pub fn seal(_ptr: *mut u8, _len: usize) {}

pub fn unseal(_ptr: *mut u8, _len: usize) {}

pub fn attach_console() {}

pub fn animations_enabled() -> bool {
    true
}

pub const OPERATOR_METHOD: &str = "not available";

pub fn operator_available() -> bool {
    false
}

pub fn verify_operator(_hwnd: isize, _message: &str) -> Result<bool, String> {
    Err("operator verification is not available on this platform".into())
}
