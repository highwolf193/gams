//! Windows registry read helpers for Gams.

pub const APP_KEY: &str = "Software\\Gams\\Gams";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gams";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gams") },
        RegValue { name: "Version",     value: String::from("v4.5.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gams") },
        RegValue { name: "Publisher",       value: String::from("Gams") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gams\\uninstall.exe\"") },
    ]
}
