use std::collections::HashSet;
use std::sync::mpsc;
use std::thread;

use evdev::KeyCode as Key;
use evdev::{Device, EventSummary, EventType};

use crate::config::app_config::{AppConfig, KeyBind, Modifier};
use crate::error::AppError;
use crate::input::device::DeviceInfo;

// ------------------------------------------------------------------ //
//  Application-level input events
// ------------------------------------------------------------------ //

/// High-level events the rest of the application cares about.
/// Raw evdev events are translated into these before being sent
/// over the channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    Next,
    Pause,
}

// ------------------------------------------------------------------ //
//  Listener
// ------------------------------------------------------------------ //

/// Owns the evdev device handle and translates raw key events into
/// `InputEvent`s, which are sent over a std mpsc channel.
pub struct Listener {
    device: Device,
    config: AppConfig,
}

impl Listener {
    pub fn builder() -> ListenerBuilder {
        ListenerBuilder::new()
    }

    /// Spawns the listener on a background thread.
    /// Returns the `JoinHandle` and the receiving end of the channel.
    /// The thread runs until the receiver is dropped or an error occurs.
    pub fn spawn(
        self,
    ) -> (
        thread::JoinHandle<Result<(), AppError>>,
        mpsc::Receiver<InputEvent>,
    ) {
        let (tx, rx) = mpsc::channel::<InputEvent>();

        let handle = thread::spawn(move || self.run(tx));

        (handle, rx)
    }

    /// Blocking event loop. Runs on its own thread.
    /// Sends `InputEvent`s over `tx` whenever a configured keybind fires.
    fn run(mut self, tx: mpsc::Sender<InputEvent>) -> Result<(), AppError> {
        let mut held_modifiers: HashSet<Modifier> = HashSet::new();
        let config = self.config.clone();

        loop {
            for event in self
                .device
                .fetch_events()
                .map_err(|e| AppError::Input(e.to_string()))?
            {
                match event.destructure() {
                    EventSummary::Key(_, key, value) => {
                        if let Some(modifier) = key_to_modifier(key) {
                            match value {
                                1 => {held_modifiers.insert(modifier);},
                                0 => {held_modifiers.remove(&modifier);},
                                _ => {}
                            }
                            continue;
                        }

                        if value != 1 {
                            continue;
                        }

                        if let Some(input_event) = Self::translate(key, &held_modifiers, &config) {
                            if tx.send(input_event).is_err() {
                                return Ok(());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    /// Translates a raw key + modifier state into an `InputEvent`,
    /// returning `None` if the combination doesn't match any bind.
    fn translate(key: Key, held: &HashSet<Modifier>, config: &AppConfig) -> Option<InputEvent> {
        if Self::matches_bind(key, held, &config.keybinds.next) {
            return Some(InputEvent::Next);
        }
        if Self::matches_bind(key, held, &config.keybinds.pause) {
            return Some(InputEvent::Pause);
        }
        None
    }
    /// Returns true if `key` + `ctrl_held` matches the given `KeyBind`.
    fn matches_bind(key: Key, held: &HashSet<Modifier>, bind: &KeyBind) -> bool {
        key_from_str(&bind.key).map_or(false, |k| k == key && &bind.modifiers == held)
    }
}

// ------------------------------------------------------------------ //
//  Listener Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct ListenerBuilder {
    device_info: Option<DeviceInfo>,
    config: Option<AppConfig>,
}

impl ListenerBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn device(mut self, device_info: DeviceInfo) -> Self {
        self.device_info = Some(device_info);
        self
    }

    pub fn config(mut self, config: AppConfig) -> Self {
        self.config = Some(config);
        self
    }

    pub fn build(self) -> Result<Listener, AppError> {
        let device_info = self
            .device_info
            .ok_or_else(|| AppError::Config("Listener requires a device".to_string()))?;
        let config = self
            .config
            .ok_or_else(|| AppError::Config("Listener requires a config".to_string()))?;

        let device = Device::open(&device_info.path)?;

        Ok(Listener { device, config })
    }
}

// ------------------------------------------------------------------ //
//  Key name parsing
// ------------------------------------------------------------------ //

/// Parses an evdev key name string (e.g. "KEY_ENTER") into a `Key`.
/// Returns `None` if the name is not recognised.
pub fn key_from_str(name: &str) -> Option<Key> {
    name.parse::<Key>().ok()
}

fn key_to_modifier(key: Key) -> Option<Modifier> {
    match key {
        Key::KEY_LEFTCTRL | Key::KEY_RIGHTCTRL => Some(Modifier::Ctrl),
        Key::KEY_LEFTSHIFT | Key::KEY_RIGHTSHIFT => Some(Modifier::Shift),
        Key::KEY_LEFTALT | Key::KEY_RIGHTALT => Some(Modifier::Alt),
        Key::KEY_LEFTMETA | Key::KEY_RIGHTMETA => Some(Modifier::Super),
        _ => None,
    }
}
