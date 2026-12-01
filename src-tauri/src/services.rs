//! Windows services (Windows only). Other platforms return a clear error and
//! the UI hides the view.

use crate::model::Service;

/// Service names may only contain these characters (defence in depth: the
/// name is passed as a separate argument, never through a shell string).
#[allow(dead_code)]
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 256
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '$' | '@' | ' ' | '{' | '}'))
}

/// PowerShell's ConvertTo-Json returns an object for one item, an array otherwise.
#[allow(dead_code)]
pub fn parse_cim_json(text: &str) -> Result<Vec<Service>, String> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Raw {
        name: Option<String>,
        display_name: Option<String>,
        state: Option<String>,
        start_mode: Option<String>,
        process_id: Option<u32>,
        path_name: Option<String>,
        start_name: Option<String>,
        description: Option<String>,
    }
    let text = text.trim().trim_start_matches('\u{feff}');
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let raws: Vec<Raw> = if text.starts_with('[') {
        serde_json::from_str(text).map_err(|e| e.to_string())?
    } else {
        vec![serde_json::from_str(text).map_err(|e| e.to_string())?]
    };
    let mut v: Vec<Service> = raws
        .into_iter()
        .filter_map(|r| {
            Some(Service {
                name: r.name?,
                display_name: r.display_name.unwrap_or_default(),
                state: r.state.unwrap_or_else(|| "Unknown".into()),
                start_mode: r.start_mode.unwrap_or_default(),
                pid: r.process_id.filter(|&p| p != 0),
                path: r.path_name.filter(|s| !s.is_empty()),
                account: r.start_name.filter(|s| !s.is_empty()),
                description: r.description.filter(|s| !s.is_empty()),
            })
        })
        .collect();
    v.sort_by_key(|a| a.display_name.to_lowercase());
    Ok(v)
}

#[cfg(windows)]
fn powershell(script: &str, secs: u64) -> Result<String, String> {
    let full = format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ErrorActionPreference='Stop'; {script}");
    let (ok, out, err) = crate::platform::run_capture(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full],
        std::time::Duration::from_secs(secs),
    )?;
    if ok {
        Ok(out)
    } else {
        let first = err.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("PowerShell failed").to_string();
        Err(first)
    }
}

#[cfg(windows)]
pub fn list() -> Result<Vec<Service>, String> {
    let out = powershell(
        "Get-CimInstance Win32_Service | Select-Object Name,DisplayName,State,StartMode,ProcessId,PathName,StartName,Description | ConvertTo-Json -Compress -Depth 2",
        40,
    )?;
    parse_cim_json(&out)
}

#[cfg(windows)]
pub fn control(name: &str, action: &str) -> Result<String, String> {
    if !valid_name(name) {
        return Err("invalid service name".into());
    }
    let quoted = name.replace('\'', "''");
    let cmd = match action {
        "start" => format!("Start-Service -Name '{quoted}'"),
        "stop" => format!("Stop-Service -Name '{quoted}' -Force"),
        "restart" => format!("Restart-Service -Name '{quoted}' -Force"),
        _ => return Err(format!("unknown service action {action}")),
    };
    match powershell(&cmd, 60) {
        Ok(_) => Ok(format!("Service {name}: {action} completed")),
        Err(e) if !crate::platform::is_elevated() => Err(format!("ELEVATION_REQUIRED: {e}")),
        Err(e) => Err(e),
    }
}

#[cfg(not(windows))]
pub fn list() -> Result<Vec<Service>, String> {
    Err("The Services view is available on Windows only.".into())
}

#[cfg(not(windows))]
pub fn control(_name: &str, _action: &str) -> Result<String, String> {
    Err("The Services view is available on Windows only.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_validated() {
        assert!(valid_name("wuauserv") && valid_name("MSSQL$SQLEXPRESS") && valid_name("BcastDVRUserService_3a1f2"));
        assert!(!valid_name("") && !valid_name("x'; Stop-Computer") && !valid_name("a;b"));
    }

    #[test]
    fn parses_single_and_array() {
        let one = r#"{"Name":"Spooler","DisplayName":"Print Spooler","State":"Running","StartMode":"Auto","ProcessId":1234,"PathName":"C:\\Windows\\System32\\spoolsv.exe","StartName":"LocalSystem","Description":null}"#;
        let v = parse_cim_json(one).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].pid, Some(1234));
        assert!(v[0].description.is_none());
        let arr = r#"[{"Name":"b","DisplayName":"Beta","State":"Stopped","StartMode":"Manual","ProcessId":0},{"Name":"a","DisplayName":"alpha"}]"#;
        let v = parse_cim_json(arr).unwrap();
        assert_eq!(v.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(v[1].pid, None);
        assert!(parse_cim_json("").unwrap().is_empty());
        assert!(parse_cim_json("garbage").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn lists_real_services() {
        let v = list().expect("Win32_Service query");
        assert!(v.len() > 20, "expected many services, got {}", v.len());
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_reports_unsupported() {
        assert!(list().is_err());
    }
}
