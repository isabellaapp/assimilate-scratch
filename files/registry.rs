//! Windows registry read helpers for Assimilate Scratch.

pub const APP_KEY: &str = "Software\\Assimilate\\Assimilate Scratch";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Assimilate Scratch";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Assimilate Scratch") },
        RegValue { name: "Version",     value: String::from("v1.1.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Assimilate Scratch") },
        RegValue { name: "Publisher",       value: String::from("Assimilate") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Assimilate Scratch\\uninstall.exe\"") },
    ]
}
