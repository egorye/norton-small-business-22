//! Windows registry read helpers for Norton Small Business 22.

pub const APP_KEY: &str = "Software\\Norton\\Norton Small Business 22";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Norton Small Business 22";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Norton Small Business 22") },
        RegValue { name: "Version",     value: String::from("v3.5.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Norton Small Business 22") },
        RegValue { name: "Publisher",       value: String::from("Norton") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Norton Small Business 22\\uninstall.exe\"") },
    ]
}
