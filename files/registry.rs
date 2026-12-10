//! Windows registry read helpers for Casparcg.

pub const APP_KEY: &str = "Software\\Casparcg\\Casparcg";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Casparcg";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Casparcg") },
        RegValue { name: "Version",     value: String::from("v4.6.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Casparcg") },
        RegValue { name: "Publisher",       value: String::from("Casparcg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Casparcg\\uninstall.exe\"") },
    ]
}
