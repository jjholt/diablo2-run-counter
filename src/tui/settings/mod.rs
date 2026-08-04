pub mod input;
pub mod render;
pub mod sections;

use std::collections::HashSet;

use crate::config::app_config::{Action, AppConfig};
use crate::config::zones::Zone;
use crate::tui::settings::sections::{
    keybinds::KeybindCapture, output_path::PathEditState, zones::ZoneList,
};

use crate::vim::{EditState, History, MotionState, SearchState, VimNavigable};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Section {
    OutputPath,
    Keybinds,
    Zones,
    SaveButton,
    CancelButton,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMode {
    Normal,
    EditingPath,
    EditingZone,
    CapturingKeybind,
    CommandLine {
        input: String,
    },
    /// Unsaved changes warning — shown when q is pressed with dirty state
    UnsavedWarning,
}

/// A snapshot of all editable settings state.
/// Taken after every confirmed action for undo/redo.
#[derive(Debug, Clone)]
pub struct SettingsSnapshot {
    pub config: AppConfig<Action>,
    pub zones: Vec<Zone>,
}

pub enum SettingsAction {
    None,
    Save,
    Close,
}

pub struct SettingsState {
    pub config: AppConfig<Action>,
    /// Original config — used to detect unsaved changes
    pub original_config: AppConfig<Action>,
    pub zone_list: ZoneList,
    /// Original zones — used to detect unsaved changes
    pub original_zones: Vec<Zone>,
    pub motion: MotionState,
    pub edit: EditState,
    pub search: SearchState,
    pub mode: SettingsMode,
    pub active_section: Section,
    pub keybind_cursor: usize,
    pub capture: Option<KeybindCapture>,
    pub path_edit: Option<PathEditState>,
    pub error: Option<String>,
    pub history: History<SettingsSnapshot>,
}

/// History
impl SettingsState {
    pub fn push_snapshot(&mut self) {
        self.history.push(SettingsSnapshot {
            config: self.config.clone(),
            zones: self.zone_list.zones.clone(),
        });
    }

    /// Restores a snapshot into the current state.
    fn apply_snapshot(&mut self, snapshot: SettingsSnapshot) {
        self.config = snapshot.config;
        self.zone_list.zones = snapshot.zones;
        self.zone_list.cursor = self
            .zone_list
            .cursor
            .min(self.zone_list.zones.len().saturating_sub(1));
        self.zone_list
            .list_state
            .select(Some(self.zone_list.cursor));
    }

    pub fn undo(&mut self) {
        let current = SettingsSnapshot {
            config: self.config.clone(),
            zones: self.zone_list.zones.clone(),
        };
        if let Some(snapshot) = self.history.undo(current) {
            self.apply_snapshot(snapshot);
        }
    }

    pub fn redo(&mut self) {
        let current = SettingsSnapshot {
            config: self.config.clone(),
            zones: self.zone_list.zones.clone(),
        };
        if let Some(snapshot) = self.history.redo(current) {
            self.apply_snapshot(snapshot);
        }
    }
}

///  Section navigation
impl SettingsState {
    pub fn move_down(&mut self, n: usize) {
        match self.active_section {
            Section::OutputPath => self.active_section = Section::Keybinds,
            Section::Keybinds => {
                if self.keybind_cursor + n < 2 {
                    self.keybind_cursor += n;
                } else {
                    self.active_section = Section::Zones;
                }
            }
            Section::Zones => {
                let at_bottom =
                    self.zone_list.cursor >= self.zone_list.zones.len().saturating_sub(1);
                if at_bottom {
                    self.active_section = Section::SaveButton;
                } else {
                    self.zone_list.move_down(n);
                }
            }
            Section::SaveButton => self.active_section = Section::CancelButton,
            Section::CancelButton => {}
        }
    }

    pub fn move_up(&mut self, n: usize) {
        match self.active_section {
            Section::CancelButton => self.active_section = Section::SaveButton,
            Section::SaveButton => {
                self.active_section = Section::Zones;
                self.zone_list.go_to_bottom();
            }
            Section::Zones => {
                if self.zone_list.cursor == 0 {
                    self.active_section = Section::Keybinds;
                    self.keybind_cursor = 1;
                } else {
                    self.zone_list.move_up(n);
                }
            }
            Section::Keybinds => {
                if self.keybind_cursor == 0 {
                    self.active_section = Section::OutputPath;
                } else {
                    self.keybind_cursor = self.keybind_cursor.saturating_sub(n);
                }
            }
            Section::OutputPath => {}
        }
    }

    pub fn prev_section(&mut self) {
        match self.active_section {
            Section::OutputPath => {}
            Section::Keybinds => self.active_section = Section::OutputPath,
            Section::Zones => self.active_section = Section::Keybinds,
            Section::SaveButton => self.active_section = Section::Zones,
            Section::CancelButton => self.active_section = Section::SaveButton,
        }
    }

    pub fn next_section(&mut self) {
        match self.active_section {
            Section::OutputPath => self.active_section = Section::Keybinds,
            Section::Keybinds => self.active_section = Section::Zones,
            Section::Zones => self.active_section = Section::SaveButton,
            Section::SaveButton => self.active_section = Section::CancelButton,
            Section::CancelButton => {}
        }
    }

}

/// Everything else
impl SettingsState {
    pub fn new(config: AppConfig<Action>, zones: Vec<Zone>) -> Self {
        Self {
            original_config: config.clone(),
            original_zones: zones.clone(),
            zone_list: ZoneList::new(zones),
            config,
            mode: SettingsMode::Normal,
            active_section: Section::OutputPath,
            keybind_cursor: 0,
            capture: None,
            path_edit: None,
            error: None,
            motion: MotionState::new(),
            edit: EditState::new(),
            search: SearchState::new(),
            history: History::new(50),
        }
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.config != self.original_config || self.zone_list.zones != self.original_zones
    }

    pub fn validate_keybinds(&self) -> Option<String> {
        let mut seen = HashSet::new();
        let has_duplicate = self.config.keybinds.iter().any(|k| {
            !seen.insert((k.modifiers, k.key))
        });

        if has_duplicate {
            Some("Duplicate keybind: next and pause cannot be the same".to_string())
        } else {
            None
        }
    }

}
