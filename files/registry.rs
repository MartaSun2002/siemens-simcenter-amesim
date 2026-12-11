//! Windows registry read helpers for Siemens Simcenter Amesim.

pub const APP_KEY: &str = "Software\\Siemens\\Siemens Simcenter Amesim";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Siemens Simcenter Amesim";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Siemens Simcenter Amesim") },
        RegValue { name: "Version",     value: String::from("v4.1.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Siemens Simcenter Amesim") },
        RegValue { name: "Publisher",       value: String::from("Siemens") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Siemens Simcenter Amesim\\uninstall.exe\"") },
    ]
}
