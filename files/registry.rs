//! Windows registry read helpers for Agno Agents.

pub const APP_KEY: &str = "Software\\Agno\\Agno Agents";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Agno Agents";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Agno Agents") },
        RegValue { name: "Version",     value: String::from("v2.2.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Agno Agents") },
        RegValue { name: "Publisher",       value: String::from("Agno") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Agno Agents\\uninstall.exe\"") },
    ]
}
