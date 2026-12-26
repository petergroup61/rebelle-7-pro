//! Windows registry read helpers for Rebelle 7 Pro.

pub const APP_KEY: &str = "Software\\Rebelle\\Rebelle 7 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rebelle 7 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rebelle 7 Pro") },
        RegValue { name: "Version",     value: String::from("v4.3.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rebelle 7 Pro") },
        RegValue { name: "Publisher",       value: String::from("Rebelle") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rebelle 7 Pro\\uninstall.exe\"") },
    ]
}
