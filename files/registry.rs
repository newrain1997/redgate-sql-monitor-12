//! Windows registry read helpers for Redgate Sql Monitor 12.

pub const APP_KEY: &str = "Software\\Redgate\\Redgate Sql Monitor 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgate Sql Monitor 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgate Sql Monitor 12") },
        RegValue { name: "Version",     value: String::from("v3.6.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgate Sql Monitor 12") },
        RegValue { name: "Publisher",       value: String::from("Redgate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgate Sql Monitor 12\\uninstall.exe\"") },
    ]
}
