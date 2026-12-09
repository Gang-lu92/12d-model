//! Windows registry read helpers for 12D Model.

pub const APP_KEY: &str = "Software\\12D\\12D Model";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\12D Model";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\12D Model") },
        RegValue { name: "Version",     value: String::from("v2.8.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("12D Model") },
        RegValue { name: "Publisher",       value: String::from("12D") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\12D Model\\uninstall.exe\"") },
    ]
}
