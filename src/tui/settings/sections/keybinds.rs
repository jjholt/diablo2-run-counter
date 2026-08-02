use std::collections::HashSet;
use std::time::{Duration, Instant};

use crossterm::event::KeyModifiers;

use crate::config::app_config::{KeyBind, Modifier};

// ------------------------------------------------------------------ //
//  KeybindCapture
// ------------------------------------------------------------------ //

#[derive(Debug, Clone)]
pub struct KeybindCapture {
    pub target: KeybindTarget,
    pub started_at: Instant,
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeybindTarget {
    Next,
    Pause,
}

impl KeybindCapture {
    pub fn new(target: KeybindTarget) -> Self {
        Self {
            target,
            started_at: Instant::now(),
            timeout: Duration::from_secs(5),
        }
    }

    pub fn remaining(&self) -> u64 {
        self.timeout
            .saturating_sub(self.started_at.elapsed())
            .as_secs()
    }

    pub fn timed_out(&self) -> bool {
        self.started_at.elapsed() >= self.timeout
    }
}

// ------------------------------------------------------------------ //
//  Helpers
// ------------------------------------------------------------------ //

pub fn build_keybind(key_name: String, crossterm_modifiers: KeyModifiers) -> KeyBind {
    let mut modifiers = HashSet::new();

    if crossterm_modifiers.contains(KeyModifiers::CONTROL) {
        modifiers.insert(Modifier::Ctrl);
    }
    if crossterm_modifiers.contains(KeyModifiers::SHIFT) {
        modifiers.insert(Modifier::Shift);
    }
    if crossterm_modifiers.contains(KeyModifiers::ALT) {
        modifiers.insert(Modifier::Alt);
    }

    KeyBind {
        key: key_name,
        modifiers,
    }
}

pub fn keycode_to_evdev_name(code: crossterm::event::KeyCode) -> Option<String> {
    use crossterm::event::KeyCode;
    let name = match code {
        KeyCode::Enter => "KEY_ENTER",
        KeyCode::Tab => "KEY_TAB",
        KeyCode::Backspace => "KEY_BACKSPACE",
        KeyCode::Esc => "KEY_ESC",
        KeyCode::Up => "KEY_UP",
        KeyCode::Down => "KEY_DOWN",
        KeyCode::Left => "KEY_LEFT",
        KeyCode::Right => "KEY_RIGHT",
        KeyCode::Home => "KEY_HOME",
        KeyCode::End => "KEY_END",
        KeyCode::PageUp => "KEY_PAGEUP",
        KeyCode::PageDown => "KEY_PAGEDOWN",
        KeyCode::Delete => "KEY_DELETE",
        KeyCode::Insert => "KEY_INSERT",
        KeyCode::F(n) => return Some(format!("KEY_F{}", n)),
        KeyCode::Char(c) => return Some(format!("KEY_{}", c.to_uppercase())),
        _ => return None,
    };
    Some(name.to_string())
}
