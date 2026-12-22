//! Windows registry read helpers for Github Spark.

pub const APP_KEY: &str = "Software\\Github\\Github Spark";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Github Spark";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Github Spark") },
        RegValue { name: "Version",     value: String::from("v3.3.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Github Spark") },
        RegValue { name: "Publisher",       value: String::from("Github") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Github Spark\\uninstall.exe\"") },
    ]
}
