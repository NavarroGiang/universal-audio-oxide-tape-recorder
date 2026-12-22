//! Windows registry read helpers for Universal Audio Oxide Tape Recorder.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Oxide Tape Recorder";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Oxide Tape Recorder";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Oxide Tape Recorder") },
        RegValue { name: "Version",     value: String::from("v2.3.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Oxide Tape Recorder") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Oxide Tape Recorder\\uninstall.exe\"") },
    ]
}
