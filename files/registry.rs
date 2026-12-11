//! Windows registry read helpers for Vensim.

pub const APP_KEY: &str = "Software\\Vensim\\Vensim";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vensim";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vensim") },
        RegValue { name: "Version",     value: String::from("v4.1.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vensim") },
        RegValue { name: "Publisher",       value: String::from("Vensim") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vensim\\uninstall.exe\"") },
    ]
}
