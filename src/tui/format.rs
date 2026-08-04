use std::time::Duration;

use keyboard_listener::Modifier;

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
