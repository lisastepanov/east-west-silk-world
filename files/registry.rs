//! Windows registry read helpers for East West Silk World.

pub const APP_KEY: &str = "Software\\East\\East West Silk World";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\East West Silk World";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\East West Silk World") },
        RegValue { name: "Version",     value: String::from("v3.1.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("East West Silk World") },
        RegValue { name: "Publisher",       value: String::from("East") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\East West Silk World\\uninstall.exe\"") },
    ]
}
