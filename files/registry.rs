//! Windows registry read helpers for Facebook Clone.

pub const APP_KEY: &str = "Software\\Facebook\\Facebook Clone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Facebook Clone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Facebook Clone") },
        RegValue { name: "Version",     value: String::from("v2.8.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Facebook Clone") },
        RegValue { name: "Publisher",       value: String::from("Facebook") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Facebook Clone\\uninstall.exe\"") },
    ]
}
