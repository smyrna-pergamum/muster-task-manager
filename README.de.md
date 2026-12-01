# Muster Task Manager

[![build](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml/badge.svg)](https://github.com/smyrna-pergamum/muster-task-manager/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/smyrna-pergamum/muster-task-manager)](https://github.com/smyrna-pergamum/muster-task-manager/releases)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) · [Türkçe](README.tr.md) · **Deutsch**

**Muster Task Manager** ist ein plattformübergreifender Prozess- und Ressourcenmanager für **Windows, Linux und macOS**.
Er zeigt jeden laufenden Prozess mit Live-Werten für CPU, Arbeitsspeicher, Threads und Datenträger-E/A, beendet
einzelne Prozesse oder ganze Prozessbäume sicher und ändert die Priorität. Dazu kommen Live-Leistungsdiagramme,
Autostart-Einträge, Ressourcenverbrauch pro Benutzer und (unter Windows) Dienststeuerung — in einer schnellen, nativen
Desktop-App auf Basis von Tauri 2 und Rust.

![Muster Task Manager — Ansicht „Processes“](docs/screenshots/processes.png)

## Funktionen

| Ansicht | Funktion |
| --- | --- |
| **Processes (Prozesse)** | Jeder Prozess mit CPU-Anteil an der gesamten Maschine, Arbeitsspeicher, Threads, Lesen / Schreiben auf Datenträgern, übergeordneter PID, Benutzer und Status. Sortieren, filtern, CSV-Export. Ein Klick auf eine Zeile öffnet ein Detailpanel (Priorität, Arbeitsverzeichnis, Befehlszeile, Unterprozesse); Rechtsklick für Aktionen. |
| **Performance (Leistung)** | Live-Anzeigen für CPU / Arbeitsspeicher / Datenträger / Netzwerk, 2-Minuten-Verlauf für CPU + Speicher, Last pro Kern, Speicheraufteilung, Auslagerung (Swap), Betriebszeit. |
| **Startup (Autostart)** | Autostart-Einträge mit Quelle und Geltungsbereich: Registry-`Run`-Schlüssel und Autostart-Ordner (Windows), XDG-Autostart (Linux), LaunchAgents / LaunchDaemons (macOS). |
| **Users (Benutzer)** | CPU, Arbeitsspeicher und Datenträger-E/A pro Benutzer summiert, dazu die lokalen Konten des Betriebssystems und ob sie angemeldet sind. |
| **Services (Dienste)** *(Windows)* | Windows-Dienste mit Status, Starttyp, PID und Konto; starten / beenden / neu starten. Unter Linux und macOS wird die Ansicht ausgeblendet. |

Außerdem: **Task beenden / Prozessbaum beenden**, **Prioritätssteuerung** (Idle · Below normal · Normal ·
Above normal · High), **Dateispeicherort öffnen**, Export eines **HTML-Systemberichts**, Befehlspalette (`Strg K`),
helles / dunkles Design und Tastenkürzel (`Alt 1…5` Ansichten, `F5` aktualisieren, `Strg Umschalt L` Design).

> Die Oberfläche ist derzeit auf Englisch; eine deutsche Oberfläche steht auf der [Roadmap](#roadmap).

## Screenshots

| Leistung | Prozessdetails |
| --- | --- |
| ![Ansicht Leistung](docs/screenshots/performance.png) | ![Prozess-Detailpanel](docs/screenshots/process-details.png) |
| **Benutzer** | **Autostart** |
| ![Ansicht Benutzer](docs/screenshots/users.png) | ![Ansicht Autostart](docs/screenshots/startup.png) |

<sub>Die Screenshots zeigen den eingebauten Demo-Datensatz (`npm run dev`), keinen echten Rechner.</sub>

## Sicherheit

- **Erst bestätigen** — das Beenden eines Prozesses oder Prozessbaums sowie das Beenden / Neustarten eines Dienstes
  fragt immer nach.
- **Schutz vor PID-Wiederverwendung** — jede Aktion prüft unmittelbar vor der Ausführung PID *und* Startzeit des Ziels.
- **Geschützte Prozesse** — kritische Systemprozesse (z. B. `csrss.exe`, `lsass.exe`, `System` unter Windows; PID 1 und
  Kernel-Threads unter Linux; `kernel_task`, `launchd`, `WindowServer` unter macOS) und Muster selbst werden abgelehnt.
- **Kinder vor Eltern** — „Prozessbaum beenden“ beendet zuerst die am tiefsten liegenden Unterprozesse.
- **Keine stille Rechteerhöhung** — unter Windows bieten Aktionen, die Administratorrechte brauchen, einen
  ausdrücklichen UAC-Neustart an; unter Linux / macOS starten Sie die App mit `sudo` bzw. einem Administratorkonto.
- **Nur lokal** — Muster baut keine Netzwerkverbindungen auf; Exporte landen im Ordner `Downloads`.

## Installation

Laden Sie das Installationspaket für Ihr System von der
[Releases](https://github.com/smyrna-pergamum/muster-task-manager/releases)-Seite herunter:

| Plattform | Paket |
| --- | --- |
| Windows 10 / 11 (x64) | `.exe` (NSIS) oder `.msi` |
| Linux (x64) | `.deb` oder `.rpm` |
| macOS 11+ (Apple Silicon / Intel) | `.dmg` |

> Die Pakete sind noch nicht code-signiert. Beim ersten Start zeigen Windows SmartScreen („Weitere Informationen →
> Trotzdem ausführen“) und macOS Gatekeeper (Rechtsklick → Öffnen) eine Warnung.

## Entwicklung

Voraussetzungen: [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (stable) und die
[Tauri-2-Voraussetzungen](https://v2.tauri.app/start/prerequisites/) (WebView2 unter Windows, WebKitGTK 4.1 unter Linux).

```bash
npm install
npm run dev          # Browser-Vorschau unter http://127.0.0.1:5173 mit deutlich gekennzeichneten Demodaten
npm run tauri dev    # Desktop-App mit Live-Daten
npm run build        # Produktions-Build des Frontends (dist/)
npm run tauri build  # Installationspakete für die aktuelle Plattform
npm run icons        # Icons aus design/icon-1024.png neu erzeugen
```

Backend-Prüfungen:

```bash
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
```

### Projektstruktur

```
src/                 Frontend (reines JavaScript + Vite, kein Framework)
  main.js            Shell: Navigation, Live-Telemetrie, Befehlspalette, Berichtsexport
  api.js             Tauri-IPC-Brücke (im normalen Browser Rückfall auf demo.js)
  ui.js              Tabellen, Dialoge, Detailpanel, Hinweise und SVG-Diagramme
  pages/             processes · performance · startup · users · services
src-tauri/src/       Rust-Backend
  sampler.rs         Hintergrund-Thread, der alle 2 s einen Snapshot veröffentlicht (sysinfo)
  actions.rs         Task / Baum beenden, Priorität, Prozessdetails
  tree.rs            Durchlauf der Unterprozesse und Regeln für geschützte Prozesse
  startup.rs         Parser für Run-Schlüssel, Autostart-Ordner, XDG-Autostart, launchd
  accounts.rs        Summen pro Benutzer und lokale Konten
  services.rs        Windows-Dienste über PowerShell / CIM
  platform.rs        Rechteerhöhung, Priorität, Thread-Zahlen, „Dateispeicherort öffnen“
```

## Build & Release

GitHub Actions ([`build.yml`](.github/workflows/build.yml)) führt bei jedem Push und Pull Request auf Windows, Linux und
macOS den Frontend-Build, `cargo clippy` und `cargo test` aus. Ein gepushtes `v*.*.*`-Tag baut zusätzlich die
Installationspakete (Windows NSIS / MSI, Linux deb / rpm, macOS dmg für arm64 und x64) und veröffentlicht sie mit
[`.github/release-notes.md`](.github/release-notes.md) als GitHub-Release.

## Roadmap

Geplant — noch nicht umgesetzt. Ideen und Pull Requests sind willkommen.

- [ ] **Baumansicht** für die Prozessliste (aufklappbare Eltern- / Kind-Hierarchie)
- [ ] **GPU**-Auslastung und Videospeicher pro Adapter und pro Prozess
- [ ] **Netzwerkaktivität pro Prozess** (Verbindungen und Durchsatz)
- [ ] **Lokale KI-Dienste**: laufende [Ollama](https://ollama.com)- / [llama.cpp](https://github.com/ggml-org/llama.cpp)-Server
      erkennen und geladene Modelle mit CPU-, RAM- und VRAM-Verbrauch anzeigen
- [ ] **Autostart-Einträge aktivieren / deaktivieren** (mit Sicherung des Originaleintrags)
- [ ] **Ressourcenverlauf**: CPU- / Speicher- / Datenträgerwerte über Stunden aufzeichnen und exportieren
- [ ] **Lokalisierte Oberfläche** (Türkisch und Deutsch)
- [ ] **Code-signierte** Installationspakete für Windows und macOS

## Mitwirken

Beiträge sind willkommen — Fehlerberichte, Ideen und Pull Requests.

1. **Zuerst ein Issue eröffnen** für alles, was über eine kleine Korrektur hinausgeht, damit wir uns über den Ansatz
   einigen können.
2. Repository forken und einen Branch von `main` anlegen (`fix/…`, `feat/…`, `docs/…`).
3. Das Projekt wie unter [Entwicklung](#entwicklung) beschrieben einrichten. Am schnellsten arbeitet man an der
   Oberfläche mit der Browser-Vorschau (`npm run dev`); sie nutzt einen deutlich gekennzeichneten Demo-Datensatz.
4. Vor dem Pull Request sicherstellen, dass Folgendes durchläuft:
   ```bash
   npm run build
   cd src-tauri && cargo clippy --all-targets -- -D warnings && cargo test
   ```
5. Pull Requests fokussiert halten, beschreiben, **was** sich geändert hat und **warum**, und bei UI-Änderungen einen
   Screenshot anhängen.

Grundregeln:

- **Sicherheit zuerst** — alles, was beendet, verändert oder Rechte erhöht, muss nachfragen, das Ziel erneut prüfen und
  darf niemals still Rechte erhöhen. Neue Regeln für geschützte Prozesse kommen mit einem Unit-Test in `tree.rs`.
- **Keine Telemetrie** — Muster darf keine Daten irgendwohin senden.
- **Plattformübergreifend** — plattformspezifischer Code steht in Rust hinter `cfg(...)` und wird in der Oberfläche
  sauber ausgeblendet.
- Commit-Nachrichten folgen [Conventional Commits](https://www.conventionalcommits.org) (`fix:`, `feat:`, `docs:` …).

Ein Sicherheitsproblem gefunden? Bitte nicht als öffentliches Issue, sondern vertraulich über
[GitHub Security Advisories](https://github.com/smyrna-pergamum/muster-task-manager/security/advisories/new) melden.

## Lizenz

[MIT](LICENSE) © 2026 smyrna-pergamum
