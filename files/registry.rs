//! Windows registry read helpers for Strawberry Music Player.

pub const APP_KEY: &str = "Software\\Strawberry\\Strawberry Music Player";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Strawberry Music Player";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Strawberry Music Player") },
        RegValue { name: "Version",     value: String::from("v1.6.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Strawberry Music Player") },
        RegValue { name: "Publisher",       value: String::from("Strawberry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Strawberry Music Player\\uninstall.exe\"") },
    ]
}
