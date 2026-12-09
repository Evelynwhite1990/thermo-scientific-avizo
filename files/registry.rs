//! Windows registry read helpers for Thermo Scientific Avizo.

pub const APP_KEY: &str = "Software\\Thermo\\Thermo Scientific Avizo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thermo Scientific Avizo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thermo Scientific Avizo") },
        RegValue { name: "Version",     value: String::from("v2.4.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thermo Scientific Avizo") },
        RegValue { name: "Publisher",       value: String::from("Thermo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thermo Scientific Avizo\\uninstall.exe\"") },
    ]
}
