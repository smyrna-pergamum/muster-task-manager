#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Muster Task Manager: processes and resources for Windows, Linux and macOS.

mod accounts;
mod actions;
mod model;
mod platform;
mod sampler;
mod services;
mod startup;
mod tree;

use model::{ActionResult, PriorityLevel, Snapshot};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::State;

type Shared = Arc<sampler::Shared>;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

#[tauri::command]
fn app_info(app: tauri::AppHandle) -> Value {
    json!({
        "name": "Muster Task Manager",
        "version": app.package_info().version.to_string(),
        "platform": platform::PLATFORM,
        "elevated": platform::is_elevated(),
        "hostname": sysinfo::System::host_name().unwrap_or_default(),
        "os": sysinfo::System::long_os_version().unwrap_or_else(|| platform::PLATFORM.into()),
        "kernel": sysinfo::System::kernel_version().unwrap_or_default(),
        "arch": sysinfo::System::cpu_arch(),
        "bootTime": sysinfo::System::boot_time(),
        "user": std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default(),
        "pid": std::process::id(),
    })
}

#[tauri::command]
fn snapshot(state: State<'_, Shared>) -> Snapshot {
    (*state.latest()).clone()
}

#[tauri::command]
fn set_interval(state: State<'_, Shared>, ms: u64) -> u64 {
    let v = ms.clamp(500, 10_000);
    state.interval_ms.store(v, Ordering::Relaxed);
    v
}

#[tauri::command]
async fn process_detail(pid: u32) -> Result<Value, String> {
    blocking(move || actions::detail(pid)).await
}

#[tauri::command]
async fn end_process(state: State<'_, Shared>, pid: u32, start_time: u64, tree: bool, force: bool) -> Result<ActionResult, String> {
    let snap = state.latest();
    blocking(move || actions::end_process(&snap, pid, start_time, tree, force)).await?
}

#[tauri::command]
async fn set_priority(state: State<'_, Shared>, pid: u32, level: PriorityLevel) -> Result<ActionResult, String> {
    let snap = state.latest();
    blocking(move || actions::set_priority(&snap, pid, level)).await?
}

#[tauri::command]
async fn startup_items() -> Result<Vec<model::StartupItem>, String> {
    blocking(startup::list).await?
}

#[tauri::command]
async fn users(state: State<'_, Shared>) -> Result<Value, String> {
    let snap = state.latest();
    blocking(move || {
        json!({
            "sessions": accounts::sessions(&snap.procs),
            "accounts": accounts::accounts(&snap.procs),
        })
    })
    .await
}

#[tauri::command]
async fn services() -> Result<Vec<model::Service>, String> {
    blocking(services::list).await?
}

#[tauri::command]
async fn service_control(name: String, action: String) -> Result<ActionResult, String> {
    let msg = blocking(move || services::control(&name, &action)).await??;
    Ok(ActionResult { ok: true, message: msg, ..Default::default() })
}

#[tauri::command]
fn open_location(path: String) -> Result<(), String> {
    platform::open_location(&path)
}

#[tauri::command]
fn save_file(name: String, content: String) -> Result<String, String> {
    let path = platform::downloads_dir().join(platform::safe_file_name(&name));
    std::fs::write(&path, content).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn relaunch_elevated(app: tauri::AppHandle) -> Result<(), String> {
    if platform::relaunch_elevated()? {
        app.exit(0);
    }
    Ok(())
}

fn main() {
    let shared = sampler::Shared::new();
    sampler::spawn(shared.clone());
    tauri::Builder::default()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![
            app_info,
            snapshot,
            set_interval,
            process_detail,
            end_process,
            set_priority,
            startup_items,
            users,
            services,
            service_control,
            open_location,
            save_file,
            relaunch_elevated
        ])
        .run(tauri::generate_context!())
        .expect("error while running Muster Task Manager");
}
