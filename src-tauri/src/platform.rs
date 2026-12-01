//! Thin OS layer: helper processes, elevation, priority, thread counts and
//! "open file location". Windows-only code lives behind `cfg(windows)`.

use crate::model::PriorityLevel;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const PLATFORM: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "macos"
} else {
    "linux"
};

/// A command that never flashes a console window on Windows.
pub fn command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Run a helper with a hard timeout. Returns (success, stdout, stderr).
#[allow(dead_code)]
pub fn run_capture(program: &str, args: &[&str], timeout: Duration) -> Result<(bool, String, String), String> {
    let mut child = command(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut so = child.stdout.take().ok_or("no stdout")?;
    let mut se = child.stderr.take().ok_or("no stderr")?;
    let ro = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        b
    });
    let re = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        b
    });
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(st)) => {
                let o = String::from_utf8_lossy(&ro.join().unwrap_or_default()).into_owned();
                let e = String::from_utf8_lossy(&re.join().unwrap_or_default()).into_owned();
                return Ok((st.success(), o, e));
            }
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{program} timed out after {}s", timeout.as_secs()));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Folder where exported CSV / reports are written.
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let d = home.join("Downloads");
    if d.is_dir() {
        d
    } else {
        home
    }
}

/// Keep only characters that are safe in a file name.
pub fn safe_file_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' })
        .collect();
    let s = s.trim_matches(|c| c == '.' || c == ' ').to_string();
    if s.is_empty() {
        "export.txt".into()
    } else {
        s.chars().take(120).collect()
    }
}

/// Reveal a file in Explorer / Finder, or open its folder on Linux.
pub fn open_location(path: &str) -> Result<(), String> {
    let p = Path::new(path);
    if !p.exists() {
        return Err(format!("{path} does not exist"));
    }
    let res = if cfg!(windows) {
        command("explorer").arg(format!("/select,{}", p.display())).spawn()
    } else if cfg!(target_os = "macos") {
        command("open").arg("-R").arg(p).spawn()
    } else {
        let dir = if p.is_dir() { p } else { p.parent().unwrap_or(p) };
        command("xdg-open").arg(dir).spawn()
    };
    res.map(|_| ()).map_err(|e| e.to_string())
}

// ── Unix ───────────────────────────────────────────────────────────────
#[cfg(unix)]
pub fn is_elevated() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(unix)]
pub fn get_priority(pid: u32) -> Option<String> {
    unsafe {
        #[cfg(target_os = "linux")]
        {
            *libc::__errno_location() = 0;
        }
        #[cfg(target_os = "macos")]
        {
            *libc::__error() = 0;
        }
        let v = libc::getpriority(libc::PRIO_PROCESS, pid as libc::id_t);
        let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        if v == -1 && err != 0 {
            None
        } else {
            Some(format!("{} (nice {v})", crate::tree::level_for_nice(v)))
        }
    }
}

#[cfg(unix)]
pub fn set_priority(pid: u32, level: PriorityLevel) -> Result<(), String> {
    let nice = crate::tree::nice_for(level);
    // SAFETY: plain libc call with validated integer arguments.
    let r = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as libc::id_t, nice) };
    if r == 0 {
        Ok(())
    } else {
        Err(format!(
            "setpriority failed: {} (raising priority or changing another user's process needs root)",
            std::io::Error::last_os_error()
        ))
    }
}

#[cfg(unix)]
pub fn thread_counts() -> HashMap<u32, u32> {
    HashMap::new()
}

#[cfg(unix)]
pub fn relaunch_elevated() -> Result<bool, String> {
    Err("Start Muster with sudo (Linux) or from an administrator account to manage other users' processes.".into())
}

// ── Windows ────────────────────────────────────────────────────────────
#[cfg(windows)]
mod win {
    use super::*;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::*;

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    fn open(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Result<Handle, String> {
        let h = unsafe { OpenProcess(access, 0, pid) };
        if h.is_null() {
            Err(format!(
                "OpenProcess({pid}) failed: {} (protected or another user's process: run as administrator)",
                std::io::Error::last_os_error()
            ))
        } else {
            Ok(Handle(h))
        }
    }

    pub fn is_elevated() -> bool {
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let token = Handle(token);
            let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret = 0u32;
            let ok = GetTokenInformation(
                token.0,
                TokenElevation,
                &mut elev as *mut _ as *mut core::ffi::c_void,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret,
            );
            ok != 0 && elev.TokenIsElevated != 0
        }
    }

    pub fn get_priority(pid: u32) -> Option<String> {
        let h = open(pid, PROCESS_QUERY_LIMITED_INFORMATION).ok()?;
        let c = unsafe { GetPriorityClass(h.0) };
        Some(
            match c {
                x if x == IDLE_PRIORITY_CLASS => "idle",
                x if x == BELOW_NORMAL_PRIORITY_CLASS => "below_normal",
                x if x == NORMAL_PRIORITY_CLASS => "normal",
                x if x == ABOVE_NORMAL_PRIORITY_CLASS => "above_normal",
                x if x == HIGH_PRIORITY_CLASS => "high",
                x if x == REALTIME_PRIORITY_CLASS => "realtime",
                _ => return None,
            }
            .to_string(),
        )
    }

    pub fn set_priority(pid: u32, level: PriorityLevel) -> Result<(), String> {
        let class = match level {
            PriorityLevel::Idle => IDLE_PRIORITY_CLASS,
            PriorityLevel::BelowNormal => BELOW_NORMAL_PRIORITY_CLASS,
            PriorityLevel::Normal => NORMAL_PRIORITY_CLASS,
            PriorityLevel::AboveNormal => ABOVE_NORMAL_PRIORITY_CLASS,
            PriorityLevel::High => HIGH_PRIORITY_CLASS,
        };
        let h = open(pid, PROCESS_SET_INFORMATION)?;
        if unsafe { SetPriorityClass(h.0, class) } == 0 {
            return Err(format!("SetPriorityClass: {}", std::io::Error::last_os_error()));
        }
        Ok(())
    }

    pub fn thread_counts() -> HashMap<u32, u32> {
        let mut out = HashMap::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE {
                return out;
            }
            let snap = Handle(snap);
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap.0, &mut e) != 0 {
                loop {
                    out.insert(e.th32ProcessID, e.cntThreads);
                    if Process32NextW(snap.0, &mut e) == 0 {
                        break;
                    }
                }
            }
        }
        out
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Relaunch through UAC ("runas"). Ok(true) means the caller should exit.
    pub fn relaunch_elevated() -> Result<bool, String> {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        if is_elevated() {
            return Ok(false);
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let verb = wide("runas");
        let file = wide(&exe.to_string_lossy());
        let r = unsafe {
            ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
        };
        if (r as isize) > 32 {
            Ok(true)
        } else {
            Err("UAC elevation was cancelled or failed".into())
        }
    }
}
#[cfg(windows)]
pub use win::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_sanitised() {
        assert_eq!(safe_file_name("../../etc/passwd"), "_.._etc_passwd");
        assert_eq!(safe_file_name("muster processes.csv"), "muster processes.csv");
        assert_eq!(safe_file_name("..."), "export.txt");
        assert!(!safe_file_name("a\\b:c*?.csv").contains(['\\', ':', '*', '?']));
    }

    #[test]
    fn capture_reports_missing_program() {
        assert!(run_capture("muster-no-such-binary-xyz", &[], Duration::from_secs(2)).is_err());
    }

    #[test]
    fn current_process_priority_is_readable() {
        let p = get_priority(std::process::id());
        assert!(p.is_some(), "priority of own process should be readable");
    }
}
