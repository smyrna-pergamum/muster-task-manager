//! Background collector. One thread owns the sysinfo handles and publishes
//! an immutable `Snapshot` every interval; commands only clone the Arc.

use crate::model::*;
use crate::platform;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::{Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};

pub struct Shared {
    snap: Mutex<Arc<Snapshot>>,
    pub interval_ms: AtomicU64,
}

impl Shared {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { snap: Mutex::new(Arc::new(Snapshot::default())), interval_ms: AtomicU64::new(1500) })
    }
    pub fn latest(&self) -> Arc<Snapshot> {
        self.snap.lock().map(|s| s.clone()).unwrap_or_default()
    }
    fn publish(&self, s: Snapshot) {
        if let Ok(mut g) = self.snap.lock() {
            *g = Arc::new(s);
        }
    }
}

pub fn spawn(shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("muster-sampler".into())
        .spawn(move || run(shared))
        .expect("spawn sampler thread");
}

fn process_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing()
        .with_cpu()
        .with_memory()
        .with_disk_usage()
        .with_exe(UpdateKind::OnlyIfNotSet)
        .with_cmd(UpdateKind::OnlyIfNotSet)
        .with_user(UpdateKind::OnlyIfNotSet)
        .with_tasks()
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Collector state that survives between ticks.
pub struct Collector {
    sys: System,
    disks: Disks,
    nets: Networks,
    users: Users,
    seq: u64,
    last: Instant,
}

impl Collector {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, process_kind());
        Self {
            sys,
            disks: Disks::new_with_refreshed_list(),
            nets: Networks::new_with_refreshed_list(),
            users: Users::new_with_refreshed_list(),
            seq: 0,
            last: Instant::now(),
        }
    }

    pub fn sample(&mut self) -> Snapshot {
        let dt = self.last.elapsed().as_secs_f64().max(0.05);
        self.last = Instant::now();
        self.seq += 1;
        let sys = &mut self.sys;
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, process_kind());
        self.disks.refresh(true);
        self.nets.refresh(true);
        if self.seq % 40 == 0 {
            self.users.refresh();
        }

        let logical = sys.cpus().len().max(1);
        let threads = platform::thread_counts();
        let users = &self.users;
        let mut procs = Vec::with_capacity(sys.processes().len());
        for (pid, p) in sys.processes() {
            if p.thread_kind() == Some(sysinfo::ThreadKind::Userland) {
                continue;
            }
            let pid = pid.as_u32();
            let du = p.disk_usage();
            let cmd = p.cmd().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>().join(" ");
            procs.push(Proc {
                pid,
                ppid: p.parent().map(|x| x.as_u32()),
                name: p.name().to_string_lossy().into_owned(),
                exe: p.exe().map(|e| e.to_string_lossy().into_owned()).filter(|s| !s.is_empty()),
                cmd,
                user: p.user_id().and_then(|u| users.get_user_by_id(u)).map(|u| u.name().to_string()),
                status: p.status().to_string(),
                cpu: (p.cpu_usage() / logical as f32).clamp(0.0, 100.0),
                mem: p.memory(),
                virt: p.virtual_memory(),
                read_bps: du.read_bytes as f64 / dt,
                write_bps: du.written_bytes as f64 / dt,
                read_total: du.total_read_bytes,
                write_total: du.total_written_bytes,
                start_time: p.start_time(),
                run_time: p.run_time(),
                threads: threads.get(&pid).copied().or_else(|| p.tasks().map(|t| t.len() as u32 + 1)),
            });
        }
        let thread_total = procs.iter().map(|p| p.threads.map(u64::from)).sum::<Option<u64>>();

        let (mut dr, mut dw) = (0.0, 0.0);
        let disks = self
            .disks
            .iter()
            .map(|d| {
                let u = d.usage();
                let (r, w) = (u.read_bytes as f64 / dt, u.written_bytes as f64 / dt);
                dr += r;
                dw += w;
                DiskSnap {
                    name: d.name().to_string_lossy().into_owned(),
                    mount: d.mount_point().to_string_lossy().into_owned(),
                    fs: d.file_system().to_string_lossy().into_owned(),
                    kind: d.kind().to_string(),
                    total: d.total_space(),
                    available: d.available_space(),
                    removable: d.is_removable(),
                    read_bps: r,
                    write_bps: w,
                }
            })
            .collect();

        let (mut rx, mut tx) = (0.0, 0.0);
        let mut nets: Vec<NetSnap> = self
            .nets
            .iter()
            .map(|(name, n)| {
                let (r, t) = (n.received() as f64 / dt, n.transmitted() as f64 / dt);
                if !is_loopback(name) {
                    rx += r;
                    tx += t;
                }
                NetSnap {
                    name: name.clone(),
                    mac: n.mac_address().to_string(),
                    rx_bps: r,
                    tx_bps: t,
                    rx_total: n.total_received(),
                    tx_total: n.total_transmitted(),
                }
            })
            .collect();
        nets.sort_by(|a, b| (b.rx_total + b.tx_total).cmp(&(a.rx_total + a.tx_total)));

        let cpus = sys.cpus();
        Snapshot {
            seq: self.seq,
            ts: now_secs(),
            uptime: System::uptime(),
            cpu: CpuSnap {
                total: sys.global_cpu_usage(),
                per_core: cpus.iter().map(|c| c.cpu_usage()).collect(),
                brand: cpus.first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
                frequency: cpus.first().map(|c| c.frequency()).unwrap_or(0),
                logical,
                physical: System::physical_core_count(),
            },
            mem: MemSnap {
                total: sys.total_memory(),
                used: sys.used_memory(),
                available: sys.available_memory(),
                swap_total: sys.total_swap(),
                swap_used: sys.used_swap(),
            },
            disks,
            disk_read: dr,
            disk_write: dw,
            nets,
            net_rx: rx,
            net_tx: tx,
            procs,
            thread_total,
        }
    }
}

fn is_loopback(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n == "lo" || n.starts_with("lo0") || n.contains("loopback")
}

fn run(shared: Arc<Shared>) {
    let mut c = Collector::new();
    std::thread::sleep(Duration::from_millis(400));
    loop {
        let t = Instant::now();
        let snap = c.sample();
        shared.publish(snap);
        let interval = shared.interval_ms.load(Ordering::Relaxed).clamp(500, 10_000);
        let spent = t.elapsed();
        std::thread::sleep(Duration::from_millis(interval).saturating_sub(spent).max(Duration::from_millis(100)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_sees_this_process() {
        let mut c = Collector::new();
        std::thread::sleep(Duration::from_millis(250));
        let s = c.sample();
        assert!(s.cpu.logical >= 1);
        assert_eq!(s.cpu.per_core.len(), s.cpu.logical);
        assert!(s.mem.total > 0 && s.mem.used <= s.mem.total);
        let me = s.procs.iter().find(|p| p.pid == std::process::id()).expect("own process listed");
        assert!(me.mem > 0);
        assert!(s.procs.iter().all(|p| (0.0..=100.0).contains(&p.cpu)));
        let json = serde_json::to_value(&s).unwrap();
        assert!(json.get("procs").is_some() && json["cpu"].get("perCore").is_some());
    }

    #[test]
    fn loopback_names() {
        assert!(is_loopback("lo") && is_loopback("lo0") && is_loopback("Loopback Pseudo-Interface 1"));
        assert!(!is_loopback("eth0") && !is_loopback("Wi-Fi"));
    }
}
