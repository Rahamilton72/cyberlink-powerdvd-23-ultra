//! Windows registry read helpers for Cyberlink Powerdvd 23 Ultra.

pub const APP_KEY: &str = "Software\\Cyberlink\\Cyberlink Powerdvd 23 Ultra";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cyberlink Powerdvd 23 Ultra";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cyberlink Powerdvd 23 Ultra") },
        RegValue { name: "Version",     value: String::from("v4.2.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cyberlink Powerdvd 23 Ultra") },
        RegValue { name: "Publisher",       value: String::from("Cyberlink") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cyberlink Powerdvd 23 Ultra\\uninstall.exe\"") },
    ]
}
