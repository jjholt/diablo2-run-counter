use evdev::KeyCode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use keyboard_listener::prelude::*;
#[derive(Clone, PartialEq, Debug, InputEvent,Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Action{
    Next,
    Pause,
    #[default]
    None,
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AppConfig<A: InputEvent> {
    pub keybinds: Keybinds<A>,
    /// Root directory where session CSVs are written.
    /// Defaults to ~/diablo2-counter
    /// Stored as-is (~ and $HOME are not expanded at serialization time)
    #[serde(default)]
    pub output_path: String,
}

impl Default for AppConfig<Action> {
    fn default() -> Self {
        let keybinds = vec![
            Keybind::new(KeyCode::KEY_A, &[Modifier::Ctrl], Action::Next),
            Keybind::new(KeyCode::KEY_G, &[Modifier::Ctrl], Action::Pause),
        ];
        Self {
            keybinds: Keybinds::from_vec(keybinds),
            output_path: "~/diablo2-counter".to_string(),
        }
    }
}

impl AppConfig<Action> {
    pub fn builder() -> AppConfigBuilder<Action> {
        AppConfigBuilder::new()
    }

    /// Expands ~ in the output path at runtime.
    pub fn resolved_output_path(&self) -> PathBuf {
        if self.output_path.starts_with("~/") {
            if let Some(home) = dirs::home_dir() {
                return home.join(&self.output_path[2..]);
            }
        }
        PathBuf::from(&self.output_path)
    }
}

#[derive(Debug, Default)]
pub struct AppConfigBuilder<A: InputEvent> {
    keybinds: Vec<Keybind<A>>,
    output_path: Option<String>,
}

impl AppConfigBuilder<Action> {
    pub fn new() -> Self {
        Self {
            keybinds: Vec::new(),
            output_path: Some(String::new()),
        }
    }

    pub fn binds(mut self, keybinds: Vec<Keybind<Action>>) -> Self {
        self.keybinds.extend(keybinds);
        self
    }

    pub fn output_path(mut self, path: String) -> Self {
        self.output_path = Some(path);
        self
    }

    /// Consumes the builder and returns an `AppConfig`.
    ///
    /// # Errors
    /// Returns an error string if any field was never set.
    pub fn build(self) -> Result<AppConfig<Action>, crate::Error> {
        if self.keybinds.is_empty() {
            return Err(Error::NoKeybindsSet.into())
        }
        let output_path = self
            .output_path
            .ok_or_else(|| crate::Error::Config("Missing output path".to_string()))?;
        let keybinds = Keybinds::from_vec(self.keybinds);

        Ok(AppConfig {
            keybinds,
            output_path,
        })
    }
}
