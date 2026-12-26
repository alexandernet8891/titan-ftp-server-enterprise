//! Windows registry read helpers for Titan Ftp Server Enterprise.

pub const APP_KEY: &str = "Software\\Titan\\Titan Ftp Server Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Titan Ftp Server Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Titan Ftp Server Enterprise") },
        RegValue { name: "Version",     value: String::from("v4.1.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Titan Ftp Server Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Titan") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Titan Ftp Server Enterprise\\uninstall.exe\"") },
    ]
}
