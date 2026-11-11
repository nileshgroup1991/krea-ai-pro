//! Windows registry read helpers for Krea Ai Pro.

pub const APP_KEY: &str = "Software\\Krea\\Krea Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Krea Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Krea Ai Pro") },
        RegValue { name: "Version",     value: String::from("v1.9.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Krea Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Krea") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Krea Ai Pro\\uninstall.exe\"") },
    ]
}
