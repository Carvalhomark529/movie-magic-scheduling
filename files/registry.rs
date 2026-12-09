//! Windows registry read helpers for Movie Magic Scheduling.

pub const APP_KEY: &str = "Software\\Movie\\Movie Magic Scheduling";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movie Magic Scheduling";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movie Magic Scheduling") },
        RegValue { name: "Version",     value: String::from("v1.5.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movie Magic Scheduling") },
        RegValue { name: "Publisher",       value: String::from("Movie") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movie Magic Scheduling\\uninstall.exe\"") },
    ]
}
