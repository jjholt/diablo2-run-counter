use std::time::{Duration, Instant};

use crossterm::event::KeyModifiers;
use keyboard_listener::{Keybind, Modifier};

use crate::Action;

#[derive(Debug, Clone)]
pub struct KeybindCapture {
    pub target: Action,
    pub started_at: Instant,
    pub timeout: Duration,
}

impl KeybindCapture {
    pub fn new(target: Action) -> Self {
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

pub fn build_keybind(code: crossterm::event::KeyCode, crossterm_modifiers: KeyModifiers) -> Keybind<Action> {
    let mut modifiers = Vec::new();

    if crossterm_modifiers.contains(KeyModifiers::CONTROL) {
        modifiers.push(Modifier::Ctrl);
    }
    if crossterm_modifiers.contains(KeyModifiers::SHIFT) {
        modifiers.push(Modifier::Shift);
    }
    if crossterm_modifiers.contains(KeyModifiers::ALT) {
        modifiers.push(Modifier::Alt);
    }

    let key = keyboard_listener::keys::key_from_str(&keycode_to_evdev_name(code).unwrap()).unwrap();

    Keybind::new(key, &modifiers, Action::None)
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
