//! Windows registry read helpers for Magix Samplitude Pro X.

pub const APP_KEY: &str = "Software\\Magix\\Magix Samplitude Pro X";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magix Samplitude Pro X";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magix Samplitude Pro X") },
        RegValue { name: "Version",     value: String::from("v2.2.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magix Samplitude Pro X") },
        RegValue { name: "Publisher",       value: String::from("Magix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magix Samplitude Pro X\\uninstall.exe\"") },
    ]
}
