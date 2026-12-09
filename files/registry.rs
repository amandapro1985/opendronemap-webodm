//! Windows registry read helpers for Opendronemap Webodm.

pub const APP_KEY: &str = "Software\\Opendronemap\\Opendronemap Webodm";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Opendronemap Webodm";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Opendronemap Webodm") },
        RegValue { name: "Version",     value: String::from("v2.2.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Opendronemap Webodm") },
        RegValue { name: "Publisher",       value: String::from("Opendronemap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Opendronemap Webodm\\uninstall.exe\"") },
    ]
}
