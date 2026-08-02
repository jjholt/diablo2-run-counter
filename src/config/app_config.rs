use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use std::collections::HashSet;

// ------------------------------------------------------------------ //
//  Modifier
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Super,
}

// ------------------------------------------------------------------ //
//  KeyBind
// ------------------------------------------------------------------ //

/// A single key, stored as its evdev key-name string (e.g. "KEY_ENTER").
/// Using a string keeps the config human-readable and decoupled from
/// evdev types at the serialization layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBind {
    /// The evdev key name, e.g. "KEY_ENTER", "KEY_P"
    pub key: String,
    /// The set of modifiers that must be held, e.g. {Ctrl, Shift}
    /// An empty set means no modifier required
    pub modifiers: HashSet<Modifier>,
}

impl Default for KeyBind {
    fn default() -> Self {
        KeyBind {
            key: String::new(),
            modifiers: HashSet::new(),
        }
    }
}

impl KeyBind {
    pub fn builder() -> KeyBindBuilder {
        KeyBindBuilder::new()
    }
}
// ------------------------------------------------------------------ //
//  KeyBind Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]

pub struct KeyBindBuilder {
    key: Option<String>,
    modifiers: HashSet<Modifier>,
}

impl KeyBindBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn modifiers(mut self, modifiers: &[Modifier]) -> Self {
        self.modifiers.extend(modifiers.iter().cloned());
        self
    }

    pub fn build(self) -> Result<KeyBind, String> {
        let key = self
            .key
            .ok_or_else(|| "KeyBind requires a key".to_string())?;
        Ok(KeyBind {
            key,
            modifiers: self.modifiers,
        })
    }
}

// ------------------------------------------------------------------ //
//  KeyBindsConfig
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KeyBindsConfig {
    pub next: KeyBind,
    pub pause: KeyBind,
}

impl KeyBindsConfig {
    pub fn builder() -> KeyBindsConfigBuilder {
        KeyBindsConfigBuilder::new()
    }
}

impl Default for KeyBindsConfig {
    fn default() -> Self {
        KeyBindsConfig::builder()
            .next(
                KeyBind::builder()
                    .key("KEY_ENTER")
                    .modifiers(&[Modifier::Ctrl])
                    .build()
                    .expect("default next keybind is valid"),
            )
            .pause(
                KeyBind::builder()
                    .key("KEY_P")
                    .modifiers(&[Modifier::Ctrl])
                    .build()
                    .expect("default pause keybind is valid"),
            )
            .build()
            .expect("default keybinds config is valid")
    }
}

// ------------------------------------------------------------------ //
//  KeyBindsConfig Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct KeyBindsConfigBuilder {
    next: Option<KeyBind>,
    pause: Option<KeyBind>,
}

impl KeyBindsConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next(mut self, bind: KeyBind) -> Self {
        self.next = Some(bind);
        self
    }

    pub fn pause(mut self, bind: KeyBind) -> Self {
        self.pause = Some(bind);
        self
    }

    /// Consumes the builder and returns a `KeyBindsConfig`.
    ///
    /// # Errors
    /// Returns an error string if any keybind was never set.
    pub fn build(self) -> Result<KeyBindsConfig, String> {
        let next = self
            .next
            .ok_or_else(|| "KeyBindsConfig requires `next`".to_string())?;
        let pause = self
            .pause
            .ok_or_else(|| "KeyBindsConfig requires `pause`".to_string())?;
        Ok(KeyBindsConfig { next, pause })
    }
}

// ------------------------------------------------------------------ //
//  AppConfig
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    #[serde(default)]
    pub keybinds: KeyBindsConfig,
    /// Root directory where session CSVs are written.
    /// Defaults to ~/diablo2-counter
    /// Stored as-is (~ and $HOME are not expanded at serialization time)
    #[serde(default)]
    pub output_path: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self::default_config()
    }
}

impl AppConfig {
    pub fn builder() -> AppConfigBuilder {
        AppConfigBuilder::new()
    }

    pub fn default_config() -> Self {
        Self {
            keybinds: KeyBindsConfig::default(),
            output_path: "~/diablo2-counter".to_string(),
        }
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




// ------------------------------------------------------------------ //
//  AppConfig Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct AppConfigBuilder {
    keybinds: Option<KeyBindsConfig>,
    output_path: Option<String>,
}

impl AppConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn keybinds(mut self, keybinds: KeyBindsConfig) -> Self {
        self.keybinds = Some(keybinds);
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
    pub fn build(self) -> Result<AppConfig, String> {
        let keybinds = self
            .keybinds
            .ok_or_else(|| "AppConfig requires `keybinds`".to_string())?;
        let output_path = self
            .output_path
            .ok_or_else(|| "AppConfig requires `output_path`".to_string())?;

        Ok(AppConfig {
            keybinds,
            output_path,
        })
    }
}
