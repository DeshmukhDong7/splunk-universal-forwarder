//! Windows registry read helpers for Splunk Universal Forwarder.

pub const APP_KEY: &str = "Software\\Splunk\\Splunk Universal Forwarder";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Splunk Universal Forwarder";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Splunk Universal Forwarder") },
        RegValue { name: "Version",     value: String::from("v1.1.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Splunk Universal Forwarder") },
        RegValue { name: "Publisher",       value: String::from("Splunk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Splunk Universal Forwarder\\uninstall.exe\"") },
    ]
}
