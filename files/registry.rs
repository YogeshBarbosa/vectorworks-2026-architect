//! Windows registry read helpers for Vectorworks 2026 Architect.

pub const APP_KEY: &str = "Software\\Vectorworks\\Vectorworks 2026 Architect";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vectorworks 2026 Architect";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vectorworks 2026 Architect") },
        RegValue { name: "Version",     value: String::from("v3.1.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vectorworks 2026 Architect") },
        RegValue { name: "Publisher",       value: String::from("Vectorworks") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vectorworks 2026 Architect\\uninstall.exe\"") },
    ]
}
