//! Serializable data shapes shared by the sampler, the actions and the UI.
//! Field names are camelCase on the wire to match the JavaScript side.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Proc {
    pub pid: u32,
    pub ppid: Option<u32>,
    pub name: String,
    pub exe: Option<String>,
    pub cmd: String,
    pub user: Option<String>,
    pub status: String,
    /// Share of the whole machine (0–100), like Task Manager.
    pub cpu: f32,
    pub mem: u64,
    pub virt: u64,
    pub read_bps: f64,
    pub write_bps: f64,
    pub read_total: u64,
    pub write_total: u64,
    pub start_time: u64,
    pub run_time: u64,
    pub threads: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CpuSnap {
    pub total: f32,
    pub per_core: Vec<f32>,
    pub brand: String,
    pub frequency: u64,
    pub logical: usize,
    pub physical: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MemSnap {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub swap_total: u64,
    pub swap_used: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiskSnap {
    pub name: String,
    pub mount: String,
    pub fs: String,
    pub kind: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
    pub read_bps: f64,
    pub write_bps: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct NetSnap {
    pub name: String,
    pub mac: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub seq: u64,
    pub ts: u64,
    pub uptime: u64,
    pub cpu: CpuSnap,
    pub mem: MemSnap,
    pub disks: Vec<DiskSnap>,
    pub disk_read: f64,
    pub disk_write: f64,
    pub nets: Vec<NetSnap>,
    pub net_rx: f64,
    pub net_tx: f64,
    pub procs: Vec<Proc>,
    pub thread_total: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PriorityLevel {
    Idle,
    BelowNormal,
    Normal,
    AboveNormal,
    High,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
    pub done: Vec<u32>,
    pub failed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    /// Registry key, folder or file the entry comes from.
    pub location: String,
    /// "Registry", "Startup folder", "XDG autostart", "LaunchAgent", "LaunchDaemon".
    pub source: String,
    /// "user" or "system".
    pub scope: String,
    pub enabled: Option<bool>,
    /// File on disk that defines the entry, when there is one.
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub user: String,
    pub processes: usize,
    pub cpu: f32,
    pub mem: u64,
    pub read_bps: f64,
    pub write_bps: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub name: String,
    pub id: String,
    pub groups: Vec<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub pid: Option<u32>,
    pub path: Option<String>,
    pub account: Option<String>,
    pub description: Option<String>,
}
