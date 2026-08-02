use std::time::Duration;

use crate::config::app_config::{KeyBind, Modifier};

/// Formats a `Duration` as `HH:MM:SS`.
pub fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

/// Formats a `Duration` or returns `"--:--:--"` if `None`.
pub fn format_duration_or_empty(d: Option<Duration>) -> String {
    d.map(format_duration).unwrap_or_else(|| "--:--:--".to_string())
}

/// Formats a `KeyBind` as a human-readable string e.g. `"Ctrl+Enter"`.
pub fn format_keybind(bind: &KeyBind) -> String {
    let mut parts: Vec<String> = bind
        .modifiers
        .iter()
        .map(format_modifier)
        .collect();

    // Sort for consistent display order
    parts.sort();

    // Strip KEY_ prefix and title-case the key name
    let key = bind
        .key
        .strip_prefix("KEY_")
        .unwrap_or(&bind.key)
        .to_string();
    let key = title_case(&key);

    parts.push(key);
    parts.join("+")
}

fn format_modifier(m: &Modifier) -> String {
    match m {
        Modifier::Ctrl => "Ctrl".to_string(),
        Modifier::Shift => "Shift".to_string(),
        Modifier::Alt => "Alt".to_string(),
        Modifier::Super => "Super".to_string(),
    }
}

fn title_case(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().to_string() + &chars.as_str().to_lowercase(),
    }
}
