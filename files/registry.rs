//! Windows registry read helpers for Armory3D Pro.

pub const APP_KEY: &str = "Software\\Armory3D\\Armory3D Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Armory3D Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Armory3D Pro") },
        RegValue { name: "Version",     value: String::from("v3.0.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Armory3D Pro") },
        RegValue { name: "Publisher",       value: String::from("Armory3D") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Armory3D Pro\\uninstall.exe\"") },
    ]
}
