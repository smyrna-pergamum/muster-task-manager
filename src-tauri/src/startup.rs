//! Startup applications: Windows Run keys + Startup folders, XDG autostart
//! `.desktop` files on Linux, LaunchAgents / LaunchDaemons on macOS.
//! The parsers are platform-neutral so they are unit-tested everywhere.

use crate::model::StartupItem;
#[allow(unused_imports)]
use std::path::{Path, PathBuf};

/// Fields Muster needs from a freedesktop `.desktop` file.
#[allow(dead_code)]
#[derive(Debug, Default, PartialEq)]
pub struct DesktopEntry {
    pub name: String,
    pub exec: String,
    pub hidden: bool,
    pub enabled: bool,
}

/// Parse the `[Desktop Entry]` group. Localised keys (`Name[de]`) are ignored.
#[allow(dead_code)]
pub fn parse_desktop_entry(text: &str) -> Option<DesktopEntry> {
    let mut in_group = false;
    let mut e = DesktopEntry { enabled: true, ..Default::default() };
    let mut seen = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_group = line == "[Desktop Entry]";
            seen |= in_group;
            continue;
        }
        if !in_group {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let truthy = v.eq_ignore_ascii_case("true");
        match k {
            "Name" => e.name = v.to_string(),
            "Exec" => e.exec = v.to_string(),
            "Hidden" => e.hidden = truthy,
            "X-GNOME-Autostart-enabled" => e.enabled = truthy,
            _ => {}
        }
    }
    seen.then_some(e)
}

/// Fields Muster needs from a launchd property list.
#[allow(dead_code)]
#[derive(Debug, Default, PartialEq)]
pub struct LaunchJob {
    pub label: String,
    pub program: String,
    pub run_at_load: bool,
    pub keep_alive: bool,
    pub disabled: bool,
}

/// Parse an XML or binary launchd plist.
#[allow(dead_code)]
pub fn parse_launchd(bytes: &[u8]) -> Option<LaunchJob> {
    let v = plist::Value::from_reader(std::io::Cursor::new(bytes)).ok()?;
    let d = v.as_dictionary()?;
    let label = d.get("Label")?.as_string()?.to_string();
    let program = d
        .get("ProgramArguments")
        .and_then(|a| a.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_string()).collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .or_else(|| d.get("Program").and_then(|p| p.as_string()).map(String::from))
        .unwrap_or_default();
    let flag = |k: &str| d.get(k).and_then(|x| x.as_boolean()).unwrap_or(false);
    let keep_alive = match d.get("KeepAlive") {
        Some(plist::Value::Boolean(b)) => *b,
        Some(plist::Value::Dictionary(_)) => true,
        _ => false,
    };
    Some(LaunchJob { label, program, run_at_load: flag("RunAtLoad"), keep_alive, disabled: flag("Disabled") })
}

/// Windows `StartupApproved` value: first byte even = enabled, odd = disabled.
#[allow(dead_code)]
pub fn startup_approved(bytes: &[u8]) -> Option<bool> {
    bytes.first().map(|b| b & 1 == 0)
}

#[allow(dead_code)]
fn read_dir_files(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext)))
        .collect();
    v.sort();
    v
}

pub fn list() -> Result<Vec<StartupItem>, String> {
    let mut v = collect();
    v.sort_by_key(|a| a.name.to_lowercase());
    Ok(v)
}

#[cfg(target_os = "linux")]
fn collect() -> Vec<StartupItem> {
    use std::collections::HashSet;
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let user_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
        .join("autostart");
    let mut sys_dirs: Vec<PathBuf> = std::env::var("XDG_CONFIG_DIRS")
        .unwrap_or_else(|_| "/etc/xdg".into())
        .split(':')
        .filter(|s| !s.is_empty())
        .map(|s| PathBuf::from(s).join("autostart"))
        .collect();
    sys_dirs.dedup();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    // A user file with the same name overrides the system one.
    for (dir, scope) in std::iter::once((user_dir, "user")).chain(sys_dirs.into_iter().map(|d| (d, "system"))) {
        for f in read_dir_files(&dir, "desktop") {
            let file = f.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            if !seen.insert(file.clone()) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&f) else { continue };
            let Some(e) = parse_desktop_entry(&text) else { continue };
            out.push(StartupItem {
                name: if e.name.is_empty() { file } else { e.name },
                command: e.exec,
                location: dir.display().to_string(),
                source: "XDG autostart".into(),
                scope: scope.into(),
                enabled: Some(!e.hidden && e.enabled),
                path: Some(f.display().to_string()),
            });
        }
    }
    out
}

#[cfg(target_os = "macos")]
fn collect() -> Vec<StartupItem> {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let dirs = [
        (home.join("Library/LaunchAgents"), "user", "LaunchAgent"),
        (PathBuf::from("/Library/LaunchAgents"), "system", "LaunchAgent"),
        (PathBuf::from("/Library/LaunchDaemons"), "system", "LaunchDaemon"),
    ];
    let mut out = Vec::new();
    for (dir, scope, source) in dirs {
        for f in read_dir_files(&dir, "plist") {
            let Ok(bytes) = std::fs::read(&f) else { continue };
            let Some(j) = parse_launchd(&bytes) else { continue };
            let starts = j.run_at_load || j.keep_alive;
            out.push(StartupItem {
                name: j.label,
                command: j.program,
                location: dir.display().to_string(),
                source: source.into(),
                scope: scope.into(),
                enabled: Some(!j.disabled && starts),
                path: Some(f.display().to_string()),
            });
        }
    }
    out
}

#[cfg(windows)]
fn collect() -> Vec<StartupItem> {
    use winreg::enums::*;
    use winreg::RegKey;
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
    let approved = |hive: &RegKey, sub: &str, name: &str| -> Option<bool> {
        let k = hive.open_subkey(format!(r"{APPROVED}\{sub}")).ok()?;
        let v = k.get_raw_value(name).ok()?;
        startup_approved(&v.bytes)
    };
    let mut out = Vec::new();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let keys = [
        (&hkcu, r"Software\Microsoft\Windows\CurrentVersion\Run", "user", "HKCU", "Run"),
        (&hkcu, r"Software\Microsoft\Windows\CurrentVersion\RunOnce", "user", "HKCU", ""),
        (&hklm, r"Software\Microsoft\Windows\CurrentVersion\Run", "system", "HKLM", "Run"),
        (&hklm, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "system", "HKLM", "Run32"),
        (&hklm, r"Software\Microsoft\Windows\CurrentVersion\RunOnce", "system", "HKLM", ""),
    ];
    for (root, path, scope, short, approved_sub) in keys {
        let Ok(k) = root.open_subkey_with_flags(path, KEY_READ) else { continue };
        for (name, _) in k.enum_values().flatten() {
            if name.trim().is_empty() {
                continue; // unnamed default value, not a startup entry
            }
            let Ok(cmd) = k.get_value::<String, _>(&name) else { continue };
            let enabled = if approved_sub.is_empty() { Some(true) } else { approved(root, approved_sub, &name).or(Some(true)) };
            out.push(StartupItem {
                name: name.clone(),
                command: cmd,
                location: format!(r"{short}\{path}"),
                source: "Registry".into(),
                scope: scope.into(),
                enabled,
                path: None,
            });
        }
    }
    let folders = [
        (std::env::var_os("APPDATA").map(PathBuf::from), "user", &hkcu),
        (std::env::var_os("ProgramData").map(PathBuf::from), "system", &hklm),
    ];
    for (base, scope, root) in folders {
        let Some(base) = base else { continue };
        let dir = base.join(r"Microsoft\Windows\Start Menu\Programs\Startup");
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let file = e.file_name().to_string_lossy().into_owned();
            if !p.is_file() || file.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or(file.clone());
            out.push(StartupItem {
                name,
                command: p.display().to_string(),
                location: dir.display().to_string(),
                source: "Startup folder".into(),
                scope: scope.into(),
                enabled: approved(root, "StartupFolder", &file).or(Some(true)),
                path: Some(p.display().to_string()),
            });
        }
    }
    out
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn collect() -> Vec<StartupItem> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_parsing() {
        let t = "# c\n[Desktop Entry]\nType=Application\nName=Syncthing\nName[de]=Synchro\nExec=/usr/bin/syncthing serve\nX-GNOME-Autostart-enabled=false\n[Desktop Action x]\nName=Other\n";
        let e = parse_desktop_entry(t).unwrap();
        assert_eq!(e, DesktopEntry { name: "Syncthing".into(), exec: "/usr/bin/syncthing serve".into(), hidden: false, enabled: false });
        let h = parse_desktop_entry("[Desktop Entry]\nName=A\nHidden=true\n").unwrap();
        assert!(h.hidden && h.enabled);
        assert!(parse_desktop_entry("Name=x").is_none());
    }

    #[test]
    fn launchd_parsing() {
        let xml = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>com.example.agent</string>
<key>ProgramArguments</key><array><string>/usr/local/bin/agent</string><string>--quiet</string></array>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>
</dict></plist>"#;
        let j = parse_launchd(xml).unwrap();
        assert_eq!(j.label, "com.example.agent");
        assert_eq!(j.program, "/usr/local/bin/agent --quiet");
        assert!(j.run_at_load && j.keep_alive && !j.disabled);
        let p = br#"<plist version="1.0"><dict><key>Label</key><string>x</string><key>Program</key><string>/bin/x</string><key>Disabled</key><true/></dict></plist>"#;
        let j = parse_launchd(p).unwrap();
        assert_eq!(j.program, "/bin/x");
        assert!(j.disabled && !j.run_at_load);
        assert!(parse_launchd(b"not a plist").is_none());
    }

    #[test]
    fn approved_flag() {
        assert_eq!(startup_approved(&[2, 0, 0]), Some(true));
        assert_eq!(startup_approved(&[6]), Some(true));
        assert_eq!(startup_approved(&[3, 1]), Some(false));
        assert_eq!(startup_approved(&[]), None);
    }

    #[test]
    fn listing_does_not_fail() {
        let v = list().unwrap();
        assert!(v.iter().all(|i| !i.name.is_empty() && (i.scope == "user" || i.scope == "system")));
    }
}
