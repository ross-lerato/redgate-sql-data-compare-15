//! Windows registry read helpers for Redgate Sql Data Compare 15.

pub const APP_KEY: &str = "Software\\Redgate\\Redgate Sql Data Compare 15";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgate Sql Data Compare 15";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgate Sql Data Compare 15") },
        RegValue { name: "Version",     value: String::from("v2.0.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgate Sql Data Compare 15") },
        RegValue { name: "Publisher",       value: String::from("Redgate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgate Sql Data Compare 15\\uninstall.exe\"") },
    ]
}
