# Muster Task Manager — release notes

## v{{VERSION}}

Muster Task Manager v{{VERSION}} — process and resource manager for Windows, Linux and macOS.

- Live process table: CPU, memory, virtual memory, disk read/write and user state
- Safe end-task with child process tree control
- Process priority control (Idle … High)
- Live performance console: CPU / memory / network gauges, per-core charts, disk activity
- Startup entry inventory (Registry Run, Startup folders, XDG, LaunchAgents)
- Windows service control: start / stop / restart
- Browser preview with demo dataset (`npm run dev`)

### Highlights

- Tauri 2 desktop shell on Windows (NSIS / MSI), Linux (deb / rpm) and macOS (app / dmg)
- Rust backend (`src-tauri`) with sysinfo-based sampler, tree walker and action safety checks
- Frontend (`src/`) shares one design system with the rest of the PELORUS tool family

### Known limitations

- Process end / priority actions run elevated via the UAC relaunch flow on Windows
- Linux / macOS process trees come from the OS package manager views
