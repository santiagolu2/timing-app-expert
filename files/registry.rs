//! Windows registry read helpers for Timing App Expert.

pub const APP_KEY: &str = "Software\\Timing\\Timing App Expert";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Timing App Expert";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Timing App Expert") },
        RegValue { name: "Version",     value: String::from("v4.5.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Timing App Expert") },
        RegValue { name: "Publisher",       value: String::from("Timing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Timing App Expert\\uninstall.exe\"") },
    ]
}
