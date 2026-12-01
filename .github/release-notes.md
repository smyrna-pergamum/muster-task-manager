# Muster Task Manager — release notes

## v{{VERSION}}

Muster Task Manager v{{VERSION}} — process and resource manager for Windows, Linux and macOS.

- Live process table: CPU, memory, threads, disk read/write, parent PID, user and status, with a detail drawer
- Safe end-task and end-process-tree (PID-reuse check, protected system processes refused)
- Process priority control (Idle … High)
- Live performance console: CPU / memory / network gauges, per-core charts, disk activity
- Startup entry inventory (Registry Run, Startup folders, XDG autostart, LaunchAgents / LaunchDaemons)
- Users view: resource use per user and local accounts
- Windows service control: start / stop / restart
- Browser preview with demo dataset (`npm run dev`)

### Highlights

- Tauri 2 desktop shell on Windows (NSIS / MSI), Linux (deb / rpm) and macOS (app / dmg)
- Rust backend (`src-tauri`) with sysinfo-based sampler, tree walker and action safety checks
- Plain JavaScript + Vite frontend (`src/`) with no UI framework

### Known limitations

- Ending or re-prioritising other users' / system processes needs an elevated session (UAC relaunch on Windows, `sudo` on Linux)
- The Services view is Windows-only
- Builds are not code-signed yet: Windows SmartScreen and macOS Gatekeeper show a warning on first start
