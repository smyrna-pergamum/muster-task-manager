//! State-changing process actions: end task, end process tree, priority.
//! Every action re-checks the target (PID + start time) right before acting
//! so a recycled PID is never hit, and refuses protected system processes.

use crate::model::{ActionResult, PriorityLevel, Snapshot};
use crate::tree::{self, Node};
use serde_json::{json, Value};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System, UpdateKind};

fn live_system(pids: &[u32]) -> System {
    let mut sys = System::new();
    let list: Vec<Pid> = pids.iter().map(|&p| Pid::from_u32(p)).collect();
    sys.refresh_processes_specifics(ProcessesToUpdate::Some(&list), true, ProcessRefreshKind::nothing());
    sys
}

/// End one process, or the process and all of its descendants.
/// `start_time` (from the snapshot the user looked at) guards against PID reuse.
pub fn end_process(snap: &Snapshot, pid: u32, start_time: u64, include_tree: bool, force: bool) -> Result<ActionResult, String> {
    let own = std::process::id();
    let target = snap.procs.iter().find(|p| p.pid == pid).ok_or_else(|| format!("PID {pid} is no longer running"))?;
    if start_time != 0 && target.start_time != 0 && target.start_time != start_time {
        return Err(format!("PID {pid} now belongs to a different process; refresh and try again"));
    }
    let mut order: Vec<u32> = Vec::new();
    if include_tree {
        let nodes: Vec<Node> = snap.procs.iter().map(|p| Node { pid: p.pid, ppid: p.ppid, start_time: p.start_time }).collect();
        order = tree::descendants(pid, &nodes);
    }
    order.push(pid);

    // Refuse the whole operation if anything in it is protected.
    for &p in &order {
        if let Some(info) = snap.procs.iter().find(|x| x.pid == p) {
            if let Some(why) = tree::protected_reason(tree::CURRENT_OS, p, info.ppid, &info.name, own) {
                return Err(why);
            }
        }
    }

    let sys = live_system(&order);
    let mut res = ActionResult::default();
    for &p in &order {
        let expected = snap.procs.iter().find(|x| x.pid == p).map(|x| x.start_time).unwrap_or(0);
        let Some(proc_) = sys.process(Pid::from_u32(p)) else {
            res.done.push(p); // already gone
            continue;
        };
        if expected != 0 && proc_.start_time() != expected {
            res.failed.push(format!("{p}: PID was reused, skipped"));
            continue;
        }
        let ok = if force || cfg!(windows) {
            proc_.kill()
        } else {
            proc_.kill_with(Signal::Term).unwrap_or_else(|| proc_.kill())
        };
        if ok {
            res.done.push(p);
        } else {
            let hint = if crate::platform::is_elevated() { "" } else { " (access denied? try as administrator)" };
            res.failed.push(format!("{} ({p}){hint}", proc_.name().to_string_lossy()));
        }
    }
    res.ok = res.failed.is_empty();
    res.message = match (include_tree, res.ok) {
        (true, true) => format!("Ended {} and {} child process(es)", target.name, order.len() - 1),
        (false, true) => format!("Ended {} (PID {pid})", target.name),
        (_, false) => format!("Could not end: {}", res.failed.join(", ")),
    };
    Ok(res)
}

pub fn set_priority(snap: &Snapshot, pid: u32, level: PriorityLevel) -> Result<ActionResult, String> {
    let target = snap.procs.iter().find(|p| p.pid == pid).ok_or_else(|| format!("PID {pid} is no longer running"))?;
    if let Some(why) = tree::protected_reason(tree::CURRENT_OS, pid, target.ppid, &target.name, u32::MAX) {
        return Err(why);
    }
    crate::platform::set_priority(pid, level)?;
    Ok(ActionResult {
        ok: true,
        message: format!("{} priority set to {}", target.name, serde_json::to_value(level).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default().replace('_', " ")),
        done: vec![pid],
        failed: vec![],
    })
}

/// Extra, on-demand details that are too costly to collect for every process.
pub fn detail(pid: u32) -> Value {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
        true,
        ProcessRefreshKind::nothing().with_cwd(UpdateKind::Always).with_root(UpdateKind::Always).with_environ(UpdateKind::Never),
    );
    let p = sys.process(Pid::from_u32(pid));
    json!({
        "pid": pid,
        "priority": crate::platform::get_priority(pid),
        "cwd": p.and_then(|p| p.cwd()).map(|c| c.display().to_string()),
        "root": p.and_then(|p| p.root()).map(|c| c.display().to_string()),
        "sessionId": p.and_then(|p| p.session_id()).map(|s| s.as_u32()),
        "protected": p.and_then(|x| tree::protected_reason(tree::CURRENT_OS, pid, x.parent().map(|q| q.as_u32()), &x.name().to_string_lossy(), std::process::id())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Proc;
    use std::time::Duration;

    fn snap_with(procs: Vec<Proc>) -> Snapshot {
        Snapshot { procs, ..Default::default() }
    }

    #[test]
    fn refuses_self_and_missing() {
        let me = std::process::id();
        let s = snap_with(vec![Proc { pid: me, name: "muster".into(), ..Default::default() }]);
        assert!(end_process(&s, me, 0, false, false).unwrap_err().contains("Muster itself"));
        assert!(end_process(&s, 999_999, 0, false, false).unwrap_err().contains("no longer running"));
    }

    #[test]
    fn refuses_reused_pid() {
        let s = snap_with(vec![Proc { pid: 4242, start_time: 100, name: "x".into(), ..Default::default() }]);
        assert!(end_process(&s, 4242, 99, false, false).unwrap_err().contains("different process"));
    }

    #[test]
    fn ends_a_real_child_process() {
        let mut child = if cfg!(windows) {
            crate::platform::command("ping").args(["-n", "30", "127.0.0.1"]).spawn().unwrap()
        } else {
            std::process::Command::new("sleep").arg("30").spawn().unwrap()
        };
        std::thread::sleep(Duration::from_millis(300));
        let mut c = crate::sampler::Collector::new();
        let s = c.sample();
        let p = s.procs.iter().find(|p| p.pid == child.id()).expect("child in snapshot").clone();
        let r = end_process(&s, p.pid, p.start_time, true, false).unwrap();
        assert!(r.ok, "{}", r.message);
        let status = child.wait().unwrap();
        assert!(!status.success());
    }

    #[test]
    fn detail_of_self() {
        let d = detail(std::process::id());
        assert_eq!(d["pid"], std::process::id());
        assert!(d["protected"].is_string());
    }
}
