//! Pure process-tree logic: descendants for "End process tree" and the
//! protection rules that keep the user from killing the operating system.

use std::collections::{HashMap, HashSet};

/// Minimal view of a process used for tree walks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub pid: u32,
    pub ppid: Option<u32>,
    pub start_time: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum Os {
    Windows,
    Linux,
    MacOs,
}

pub const CURRENT_OS: Os = if cfg!(windows) {
    Os::Windows
} else if cfg!(target_os = "macos") {
    Os::MacOs
} else {
    Os::Linux
};

/// Every descendant of `root`, deepest first, so children are ended before
/// their parents. A child that started before its "parent" is a PID-reuse
/// artefact (common on Windows) and is not followed. Cycles are ignored.
pub fn descendants(root: u32, nodes: &[Node]) -> Vec<u32> {
    let by_pid: HashMap<u32, &Node> = nodes.iter().map(|n| (n.pid, n)).collect();
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for n in nodes {
        let Some(pp) = n.ppid else { continue };
        if pp == n.pid {
            continue;
        }
        let Some(parent) = by_pid.get(&pp) else { continue };
        if n.start_time != 0 && parent.start_time != 0 && n.start_time < parent.start_time {
            continue;
        }
        children.entry(pp).or_default().push(n.pid);
    }
    for v in children.values_mut() {
        v.sort_unstable();
    }
    let mut seen = HashSet::from([root]);
    let mut out = Vec::new();
    walk(root, &children, &mut seen, &mut out);
    out
}

fn walk(pid: u32, children: &HashMap<u32, Vec<u32>>, seen: &mut HashSet<u32>, out: &mut Vec<u32>) {
    if let Some(kids) = children.get(&pid) {
        for &k in kids {
            if seen.insert(k) {
                walk(k, children, seen, out);
                out.push(k);
            }
        }
    }
}

const WINDOWS_CRITICAL: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
];
const MAC_CRITICAL: &[&str] = &["kernel_task", "launchd", "windowserver", "loginwindow"];

/// Why a process must not be ended, or `None` when it may be.
pub fn protected_reason(os: Os, pid: u32, ppid: Option<u32>, name: &str, own_pid: u32) -> Option<String> {
    if pid == own_pid {
        return Some("This is Muster itself. Close the window instead.".into());
    }
    let lname = name.to_ascii_lowercase();
    match os {
        Os::Windows => {
            if pid == 0 || pid == 4 || WINDOWS_CRITICAL.contains(&lname.as_str()) {
                return Some(format!("{name} is a critical Windows process. Ending it crashes or logs off the system."));
            }
        }
        Os::Linux => {
            if pid <= 2 {
                return Some(format!("{name} (PID {pid}) is the init system or the kernel thread daemon."));
            }
            if ppid == Some(2) {
                return Some(format!("{name} is a kernel thread and cannot be ended from user space."));
            }
        }
        Os::MacOs => {
            if pid <= 1 || MAC_CRITICAL.contains(&lname.as_str()) {
                return Some(format!("{name} is a core macOS process. Ending it crashes or logs off the system."));
            }
        }
    }
    None
}

/// Unix nice value for a priority level.
#[allow(dead_code)]
pub fn nice_for(level: crate::model::PriorityLevel) -> i32 {
    use crate::model::PriorityLevel::*;
    match level {
        Idle => 19,
        BelowNormal => 10,
        Normal => 0,
        AboveNormal => -5,
        High => -10,
    }
}

/// Priority level name for a Unix nice value.
#[allow(dead_code)]
pub fn level_for_nice(n: i32) -> &'static str {
    match n {
        i32::MIN..=-8 => "high",
        -7..=-1 => "above_normal",
        0 => "normal",
        1..=14 => "below_normal",
        _ => "idle",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PriorityLevel;

    fn n(pid: u32, ppid: Option<u32>, start: u64) -> Node {
        Node { pid, ppid, start_time: start }
    }

    #[test]
    fn descendants_are_deepest_first() {
        let nodes = [n(1, None, 1), n(10, Some(1), 5), n(11, Some(10), 6), n(12, Some(10), 7), n(13, Some(11), 8), n(20, Some(1), 9)];
        let d = descendants(10, &nodes);
        assert_eq!(d, vec![13, 11, 12]);
        assert!(d.iter().position(|&p| p == 13) < d.iter().position(|&p| p == 11));
        assert!(!d.contains(&10) && !d.contains(&20));
    }

    #[test]
    fn descendants_skip_pid_reuse_and_cycles() {
        // 30 claims parent 10 but started earlier: stale parent PID.
        let nodes = [n(10, Some(1), 50), n(30, Some(10), 40), n(31, Some(10), 60)];
        assert_eq!(descendants(10, &nodes), vec![31]);
        let cyc = [n(5, Some(6), 0), n(6, Some(5), 0)];
        assert_eq!(descendants(5, &cyc), vec![6]);
        assert_eq!(descendants(99, &cyc), Vec::<u32>::new());
    }

    #[test]
    fn protects_critical_processes() {
        assert!(protected_reason(Os::Windows, 4, Some(0), "System", 1).is_some());
        assert!(protected_reason(Os::Windows, 700, Some(600), "LSASS.EXE", 1).is_some());
        assert!(protected_reason(Os::Windows, 900, Some(600), "notepad.exe", 1).is_none());
        assert!(protected_reason(Os::Linux, 1, None, "systemd", 5).is_some());
        assert!(protected_reason(Os::Linux, 77, Some(2), "kworker/0:1", 5).is_some());
        assert!(protected_reason(Os::Linux, 4000, Some(1), "firefox", 5).is_none());
        assert!(protected_reason(Os::MacOs, 300, Some(1), "WindowServer", 5).is_some());
        assert!(protected_reason(Os::MacOs, 900, Some(1), "Safari", 5).is_none());
        assert!(protected_reason(Os::Linux, 5, Some(1), "muster", 5).is_some());
    }

    #[test]
    fn nice_round_trip() {
        for l in [PriorityLevel::Idle, PriorityLevel::BelowNormal, PriorityLevel::Normal, PriorityLevel::AboveNormal, PriorityLevel::High] {
            let name = level_for_nice(nice_for(l));
            let back: PriorityLevel = serde_json::from_value(serde_json::json!(name)).unwrap();
            assert_eq!(back, l);
        }
    }
}
