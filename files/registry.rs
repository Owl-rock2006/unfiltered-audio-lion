//! Windows registry read helpers for Unfiltered Audio Lion.

pub const APP_KEY: &str = "Software\\Unfiltered\\Unfiltered Audio Lion";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unfiltered Audio Lion";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unfiltered Audio Lion") },
        RegValue { name: "Version",     value: String::from("v2.4.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unfiltered Audio Lion") },
        RegValue { name: "Publisher",       value: String::from("Unfiltered") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unfiltered Audio Lion\\uninstall.exe\"") },
    ]
}
