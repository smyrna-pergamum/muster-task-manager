# Muster Task Manager

[![build](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml/badge.svg)](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/smyrna-pergamum/muster-task-manager)](https://github.com/smyrna-pergamum/muster-task-manager/releases)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**English** · [Türkçe](README.tr.md) · [Deutsch](README.de.md)

**Muster Task Manager** is a cross-platform process and resource manager for **Windows, Linux and macOS**.
It shows every running process with live CPU, memory, thread and disk I/O figures, ends single processes or whole
process trees safely, changes priority, and gives you live performance graphs, startup entries, per-user resource
use and (on Windows) service control — in one fast, native desktop app built with Tauri 2 and Rust.

![Muster Task Manager — Processes view](docs/screenshots/processes.png)

## Features

| View | What it does |
| --- | --- |
| **Processes** | Every process with CPU share of the whole machine, memory, threads, disk read / write, parent PID, user and status. Sort, filter, CSV export. Click a row for a detail drawer (priority, working directory, command line, child processes); right-click for actions. |
| **Performance** | Live CPU / memory / disk / network gauges, a 2-minute CPU + memory history, per-core load grid, memory composition, swap, uptime. |
| **Startup** | Boot-start entries with source and scope: Registry `Run` keys and Startup folders (Windows), XDG autostart (Linux), LaunchAgents / LaunchDaemons (macOS). |
| **Users** | CPU, memory and disk I/O summed per user, plus the local accounts known to the OS and whether they are signed in. |
| **Services** *(Windows)* | Windows services with state, start type, PID and account; start / stop / restart. The view is hidden on Linux and macOS. |

Also: **End task / End process tree**, **priority control** (Idle · Below normal · Normal · Above normal · High),
**Open file location**, an **HTML system report** export, a command palette (`Ctrl K`), light / dark theme and keyboard
shortcuts (`Alt 1…5` views, `F5` refresh, `Ctrl Shift L` theme).

## Screenshots

| Performance | Process details |
| --- | --- |
| ![Performance view](docs/screenshots/performance.png) | ![Process detail drawer](docs/screenshots/process-details.png) |
| **Users** | **Startup** |
| ![Users view](docs/screenshots/users.png) | ![Startup view](docs/screenshots/startup.png) |

<sub>Screenshots use the built-in demo dataset (`npm run dev`), not a real machine.</sub>

## Safety

- **Confirmation first** — ending a process or tree, and stopping / restarting a service, always asks.
- **No PID-reuse accidents** — every action re-checks the target's PID *and* start time right before acting.
- **Protected processes** — critical system processes (e.g. `csrss.exe`, `lsass.exe`, `System` on Windows; PID 1 and
  kernel threads on Linux; `kernel_task`, `launchd`, `WindowServer` on macOS) and Muster itself are refused.
- **Children before parents** — "End process tree" ends the deepest descendants first.
- **No silent elevation** — on Windows, actions that need administrator rights offer an explicit UAC relaunch; on
  Linux / macOS start the app with `sudo` / an administrator account instead.
- **Local only** — Muster makes no network connections; exports are written to your `Downloads` folder.

## Install

Download the installer for your system from the [Releases](https://github.com/smyrna-pergamum/muster-task-manager/releases) page:

| Platform | Package |
| --- | --- |
| Windows 10 / 11 (x64) | `.exe` (NSIS) or `.msi` |
| Linux (x64) | `.deb` or `.rpm` |
| macOS 11+ (Apple Silicon / Intel) | `.dmg` |

> The builds are not code-signed yet. Windows SmartScreen ("More info → Run anyway") and macOS Gatekeeper
> (right-click → Open) show a warning on first start.

## Development

Requirements: [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable) and the
[Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) (WebView2 on Windows, WebKitGTK 4.1 on Linux).

```bash
npm install
npm run dev          # browser preview on http://127.0.0.1:5173 with a clearly labelled demo dataset
npm run tauri dev    # desktop app with live data
npm run build        # production frontend build (dist/)
npm run tauri build  # installers for the current platform
npm run icons        # regenerate icons from design/icon-1024.png
```

Backend checks:

```bash
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
```

### Project layout

```
src/                 Frontend (plain JavaScript + Vite, no framework)
  main.js            Shell: navigation, live telemetry bus, command palette, report export
  api.js             Tauri IPC bridge (falls back to demo.js in a normal browser)
  ui.js              Tables, dialogs, drawer, toasts and SVG charts
  pages/             processes · performance · startup · users · services
src-tauri/src/       Rust backend
  sampler.rs         Background thread publishing a snapshot every 2 s (sysinfo)
  actions.rs         End task / tree, priority, process details
  tree.rs            Descendant walk and protected-process rules
  startup.rs         Run keys, Startup folders, XDG autostart, launchd parsers
  accounts.rs        Per-user totals and local accounts
  services.rs        Windows services via PowerShell / CIM
  platform.rs        Elevation, priority, thread counts, "open file location"
```

## Build & release

GitHub Actions ([`build.yml`](.github/workflows/build.yml)) runs the frontend build, `cargo clippy` and `cargo test`
on Windows, Linux and macOS for every push and pull request. Pushing a `v*.*.*` tag additionally builds the
installers (Windows NSIS / MSI, Linux deb / rpm, macOS dmg for arm64 and x64) and publishes them as a GitHub release
using [`.github/release-notes.md`](.github/release-notes.md).

## Roadmap

Planned — not yet implemented. Ideas and pull requests are welcome.

- [ ] **Tree view** for the process list (collapsible parent / child hierarchy)
- [ ] **GPU** utilisation and video memory per adapter and per process
- [ ] **Per-process network** activity (connections and throughput)
- [ ] **Local AI services**: detect running [Ollama](https://ollama.com) / [llama.cpp](https://github.com/ggml-org/llama.cpp) servers and show loaded models with their CPU, RAM and VRAM use
- [ ] **Enable / disable startup entries** (with backup of the original entry)
- [ ] **Resource history**: record and export CPU / memory / disk samples over hours
- [ ] **Localised UI** (Turkish and German)
- [ ] **Code-signed** Windows and macOS installers

## Contributing

Contributions are welcome — bug reports, ideas and pull requests.

1. **Open an issue first** for anything bigger than a small fix, so we can agree on the approach.
2. Fork the repository and create a branch from `main` (`fix/…`, `feat/…`, `docs/…`).
3. Set up the project as described in [Development](#development). The browser preview (`npm run dev`) is the fastest way
   to work on the UI; it uses a clearly labelled demo dataset.
4. Before opening a pull request, make sure these pass:
   ```bash
   npm run build
   cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test
   ```
5. Keep pull requests focused, describe **what** changed and **why**, and add a screenshot for UI changes.

Ground rules:

- **Safety first** — anything that ends, changes or elevates must ask for confirmation, re-check the target and never
  elevate silently. New protected-process rules come with a unit test in `tree.rs`.
- **No telemetry** — Muster must not send data anywhere.
- **Cross-platform** — platform-specific code lives behind `cfg(...)` in Rust and degrades gracefully in the UI.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org) (`fix:`, `feat:`, `docs:` …).

Found a security problem? Please report it privately via
[GitHub security advisories](https://github.com/smyrna-pergamum/muster-task-manager/security/advisories/new) instead of
a public issue.

## License

[MIT](LICENSE) © 2026 smyrna-pergamum
