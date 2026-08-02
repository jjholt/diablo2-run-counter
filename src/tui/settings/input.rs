use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::settings::sections::keybinds::{
    KeybindCapture, KeybindTarget, build_keybind, keycode_to_evdev_name,
};
use crate::tui::settings::sections::output_path::PathEditState;
use crate::tui::settings::sections::zones::ZoneEdit;
use crate::tui::settings::{Section, SettingsAction, SettingsMode, SettingsState};
use crate::vim::VimEditable;
use crate::vim::edit::handle_edit_key;
use crate::vim::motion::handle_motion_key;
use crate::vim::search::{handle_search_input, handle_search_normal};

pub fn handle_key(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    // Check keybind capture timeout
    if let Some(ref capture) = state.capture {
        if capture.timed_out() {
            state.capture = None;
            state.mode = SettingsMode::Normal;
            state.error = Some("Keybind capture timed out".to_string());
            return SettingsAction::None;
        }
    }

    match state.mode.clone() {
        SettingsMode::CommandLine { input } => handle_command_line(state, key, input),
        SettingsMode::EditingPath => handle_editing_path(state, key),
        SettingsMode::EditingZone => handle_editing_zone(state, key),
        SettingsMode::CapturingKeybind => handle_capturing_keybind(state, key),
        SettingsMode::UnsavedWarning => handle_unsaved_warning(state, key),
        SettingsMode::Normal => handle_normal(state, key),
    }
}

fn handle_command_line(state: &mut SettingsState, key: KeyEvent, input: String) -> SettingsAction {
    match key.code {
        KeyCode::Esc => {
            state.mode = SettingsMode::Normal;
        }
        KeyCode::Enter => {
            let cmd = input.trim().to_string();
            state.mode = SettingsMode::Normal;
            return match cmd.as_str() {
                "w" => execute_save(state),
                "q" => try_close(state),
                "wq" => {
                    let result = execute_save(state);
                    if matches!(result, SettingsAction::Save) {
                        SettingsAction::Close
                    } else {
                        result
                    }
                }
                _ => {
                    state.error = Some(format!("Unknown command: :{}", cmd));
                    SettingsAction::None
                }
            };
        }
        KeyCode::Backspace => {
            let mut s = input.clone();
            s.pop();
            state.mode = SettingsMode::CommandLine { input: s };
        }
        KeyCode::Char(c) => {
            let mut s = input.clone();
            s.push(c);
            state.mode = SettingsMode::CommandLine { input: s };
        }
        _ => {}
    }
    SettingsAction::None
}

// ------------------------------------------------------------------ //
//  Path editing
// ------------------------------------------------------------------ //

fn handle_editing_path(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    match key.code {
        KeyCode::Esc => {
            state.path_edit = None;
            state.mode = SettingsMode::Normal;
        }
        KeyCode::Enter => {
            if let Some(new_path) = state.path_edit.take().map(|e| e.input) {
                state.push_snapshot();
                state.config.output_path = new_path;
            }
            state.mode = SettingsMode::Normal;
        }
        KeyCode::Tab => {
            if let Some(ref mut edit) = state.path_edit {
                edit.tab_complete();
            }
        }
        KeyCode::Backspace => {
            if let Some(ref mut edit) = state.path_edit {
                edit.pop();
            }
        }
        KeyCode::Char(c) => {
            if let Some(ref mut edit) = state.path_edit {
                edit.push(c);
            }
        }
        _ => {}
    }
    SettingsAction::None
}

fn handle_editing_zone(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    match key.code {
        KeyCode::Esc => {
            state.push_snapshot();
            state.zone_list.confirm_edit();
            state.mode = SettingsMode::Normal;
        }
        KeyCode::Enter => {
            state.push_snapshot();
            state.zone_list.confirm_edit();
            state.zone_list.insert_below();
            let idx = state.zone_list.cursor;
            state.zone_list.editing = Some(ZoneEdit {
                index: idx,
                input: String::new(),
                is_new: true,
            })
        }
        KeyCode::Backspace => {
            state.zone_list.pop_edit_char();
        }
        KeyCode::Char(c) => {
            state.zone_list.push_edit_char(c);
        }
        _ => {}
    }
    SettingsAction::None
}

// ------------------------------------------------------------------ //
//  Keybind capture
// ------------------------------------------------------------------ //

fn handle_capturing_keybind(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    if key.code == KeyCode::Esc {
        state.capture = None;
        state.mode = SettingsMode::Normal;
        return SettingsAction::None;
    }

    let Some(capture) = state.capture.take() else {
        state.mode = SettingsMode::Normal;
        return SettingsAction::None;
    };

    let Some(key_name) = keycode_to_evdev_name(key.code) else {
        state.error = Some("Unrecognised key — try again".to_string());
        state.mode = SettingsMode::Normal;
        return SettingsAction::None;
    };

    let new_bind = build_keybind(key_name, key.modifiers);

    state.push_snapshot();

    match capture.target {
        KeybindTarget::Next => state.config.keybinds.next = new_bind,
        KeybindTarget::Pause => state.config.keybinds.pause = new_bind,
    }

    if let Some(err) = state.validate_keybinds() {
        state.error = Some(err);
    }

    state.mode = SettingsMode::Normal;
    SettingsAction::None
}

// ------------------------------------------------------------------ //
//  Unsaved warning
// ------------------------------------------------------------------ //

fn handle_unsaved_warning(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    match key.code {
        KeyCode::Enter => {
            // Confirmed — discard changes and exit
            state.mode = SettingsMode::Normal;
            SettingsAction::Close
        }
        KeyCode::Esc => {
            // Cancelled — go back to normal mode
            state.mode = SettingsMode::Normal;
            SettingsAction::None
        }
        _ => SettingsAction::None,
    }
}

// ------------------------------------------------------------------ //
//  Normal mode
// ------------------------------------------------------------------ //

fn handle_normal(state: &mut SettingsState, key: KeyEvent) -> SettingsAction {
    if state.zone_list.is_searching() {
        let mut search = state.search.clone();
        handle_search_input(&mut state.zone_list, &mut search, key);
        state.search = search;
        return SettingsAction::None;
    }

    match (key.modifiers, key.code) {
        // Command line
        (KeyModifiers::NONE, KeyCode::Char(':')) => {
            state.mode = SettingsMode::CommandLine {
                input: String::new(),
            };
        }

        // Quit
        (KeyModifiers::NONE, KeyCode::Char('q')) => {
            return try_close(state);
        }

        // Tab — jump to Save/Cancel buttons
        (KeyModifiers::NONE, KeyCode::Tab) => {
            state.active_section = Section::SaveButton;
        }

        // Enter
        (KeyModifiers::NONE, KeyCode::Enter) => {
            return handle_enter(state);
        }

        // j/k — navigate within section
        (KeyModifiers::NONE, KeyCode::Char('j')) => {
            let n = state.motion.take_count();
            state.move_down(n);
        }
        (KeyModifiers::NONE, KeyCode::Char('k')) => {
            let n = state.motion.take_count();
            state.move_up(n);
        }

        // h/l — jump between sections
        (KeyModifiers::NONE, KeyCode::Char('h')) => {
            state.prev_section();
        }
        (KeyModifiers::NONE, KeyCode::Char('l')) => {
            state.next_section();
        }

        // u — undo
        (KeyModifiers::NONE, KeyCode::Char('u')) => {
            state.undo();
        }

        // Ctrl+r — redo
        (KeyModifiers::CONTROL, KeyCode::Char('r')) => {
            state.redo();
        }

        // Digit prefix
        (KeyModifiers::NONE, KeyCode::Char(c)) if c.is_ascii_digit() => {
            state.motion.push_digit(c);
            return SettingsAction::None;
        }

        // Zone-specific vim motions
        _ if state.active_section == Section::Zones => {
            // Search
            let mut search = state.search.clone();
            if handle_search_normal(&mut state.zone_list, &mut search, key) {
                state.search = search;
                return SettingsAction::None;
            }

            // Edit motions — snapshot before edit
            let mut edit_state = state.edit.clone();
            if handle_edit_key(&mut state.zone_list, &mut edit_state, key) {
                state.edit = edit_state;
                if state.zone_list.editing.is_none()
                    && matches!(
                        key.code,
                        KeyCode::Char('i') | KeyCode::Char('a') | KeyCode::Char('o')
                    )
                    || matches!(key.modifiers, KeyModifiers::SHIFT)
                        && matches!(key.code, KeyCode::Char('O'))
                {
                    let idx = state.zone_list.cursor;
                    state.zone_list.editing = Some(ZoneEdit {
                        index: idx,
                        input: String::new(),
                        is_new: true,
                    });
                    state.mode = SettingsMode::EditingZone;
                } else if !state.zone_list.is_editing() {
                    state.push_snapshot();
                }
                return SettingsAction::None;
            }

            // Motion within zones (gg/G)
            let mut motion = state.motion.clone();
            handle_motion_key(&mut state.zone_list, &mut motion, key);
            state.motion = motion;
        }

        _ => {}
    }

    SettingsAction::None
}

fn handle_enter(state: &mut SettingsState) -> SettingsAction {
    match state.active_section {
        Section::OutputPath => {
            state.path_edit = Some(PathEditState::new(&state.config.output_path.clone()));
            state.mode = SettingsMode::EditingPath;
        }
        Section::Keybinds => {
            let target = match state.keybind_cursor {
                0 => KeybindTarget::Next,
                _ => KeybindTarget::Pause,
            };
            state.capture = Some(KeybindCapture::new(target));
            state.mode = SettingsMode::CapturingKeybind;
        }
        Section::Zones => {
            state.zone_list.begin_edit();
            state.mode = SettingsMode::EditingZone;
        }
        Section::SaveButton => return execute_save(state),
        Section::CancelButton => return try_close(state),
    }
    SettingsAction::None
}

// ------------------------------------------------------------------ //
//  Save / Cancel helpers
// ------------------------------------------------------------------ //

fn execute_save(state: &mut SettingsState) -> SettingsAction {
    if let Some(err) = state.validate_keybinds() {
        state.error = Some(err);
        return SettingsAction::None;
    }
    SettingsAction::Save
}

fn try_close(state: &mut SettingsState) -> SettingsAction {
    if state.has_unsaved_changes() {
        state.mode = SettingsMode::UnsavedWarning;
        SettingsAction::None
    } else {
        SettingsAction::Close
    }
}
