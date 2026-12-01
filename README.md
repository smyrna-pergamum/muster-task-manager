# Muster Task Manager

**Muster Task Manager** is a process and resource manager for Windows, Linux and macOS — the modern, inspectable replacement for the generic task manager: live process trees, CPU / memory / disk / network telemetry, safe process ending and startup inventory.

It is part of the **PELORUS** family of Windows system tools (see the
[Bridge Computer Management](../computer-management-center-src/bridge/pelorus-bridge) repository for the
umbrella console that aggregates Device Manager, Services, Disks, Events, Tasks, Network, Security, Registry
and Storage).

## Features

- **Process explorer** — every process with CPU share of the whole machine, memory, virtual memory, disk read /
  write, user and status; sorted, searchable, CSV export.
- **Safe process ending** — end a single process or its whole child tree; elevated session required (UAC relaunch).
- **Priority control** — Idle / Below normal / Normal / Above normal / High per process.
- **Performance console** — live CPU / memory / network gauges, per-core utilization charts, memory composition
  donut, disk activity, uptime.
- **Startup inventory** — Registry `Run` keys, Startup folders, XDG autostart, LaunchAgents / LaunchDaemons with
  source and scope.
- **Service control** — Windows services with state, start type, dependencies and start / stop / restart.

## Requirements

- Windows 10/11, Linux or macOS
- Tauri 2 prerequisites (WebView2 on Windows, WebKitGTK on Linux, WebKit on macOS)

## Development

```bash
npm install
npm run dev        # browser preview on http://127.0.0.1:5173 (demo dataset)
npm run build      # production frontend build
npm run tauri dev  # desktop app (Tauri)
npm run tauri build
npm run icons      # regenerate icons from design/icon-1024.png
```

## Build

Releases are built on GitHub Actions for **Windows**, **Linux** and **macOS** (Windows NSIS/MSI, Linux deb/rpm, macOS
app/dmg) and published as `v*.*.*` tags.

## Safety

- Destructive actions (end task, priority change) ask for confirmation and are recorded in the activity log of the
  parent Bridge console.
- Elevated operations go through the explicit administrator relaunch flow — no silent elevation.
