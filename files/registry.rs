//! Windows registry read helpers for Line Desktop 9.

pub const APP_KEY: &str = "Software\\Line\\Line Desktop 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Line Desktop 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Line Desktop 9") },
        RegValue { name: "Version",     value: String::from("v1.2.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Line Desktop 9") },
        RegValue { name: "Publisher",       value: String::from("Line") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Line Desktop 9\\uninstall.exe\"") },
    ]
}
