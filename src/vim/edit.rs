use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

// ------------------------------------------------------------------ //
//  VimEditable trait
// ------------------------------------------------------------------ //

pub trait VimEditable {
    /// Insert a new empty item above the cursor and enter insert mode
    fn insert_above(&mut self);
    /// Insert a new empty item below the cursor and enter insert mode
    fn insert_below(&mut self);
    /// Delete the item at the cursor
    fn delete_current(&mut self);
    /// Delete all items from the cursor to the end
    fn delete_from_cursor(&mut self);
    /// Move the current item up one position
    fn move_item_up(&mut self);
    /// Move the current item down one position
    fn move_item_down(&mut self);
}

// ------------------------------------------------------------------ //
//  EditState
// ------------------------------------------------------------------ //

/// Tracks pending `d` press for `dd` motion.
/// Embed this in any widget that wants vim editing.
#[derive(Debug, Default, Clone)]
pub struct EditState {
    pub last_was_d: bool,
}

impl EditState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.last_was_d = false;
    }
}

// ------------------------------------------------------------------ //
//  Edit key handler
// ------------------------------------------------------------------ //

/// Processes a key event for a `VimEditable` widget.
/// Returns `true` if the key was consumed.
pub fn handle_edit_key<T: VimEditable>(
    target: &mut T,
    state: &mut EditState,
    key: KeyEvent,
) -> bool {
    match (key.modifiers, key.code) {
        // i — insert above cursor
        (KeyModifiers::NONE, KeyCode::Char('i')) => {
            state.reset();
            target.insert_above();
            true
        }

        // a — insert below cursor
        (KeyModifiers::NONE, KeyCode::Char('a')) => {
            state.reset();
            target.insert_below();
            true
        }

        // o — insert below cursor (open line below)
        (KeyModifiers::NONE, KeyCode::Char('o')) => {
            state.reset();
            target.insert_below();
            true
        }

        // O — insert above cursor (open line above)
        (KeyModifiers::SHIFT, KeyCode::Char('O')) => {
            state.reset();
            target.insert_above();
            true
        }

        // dd — delete current
        (KeyModifiers::NONE, KeyCode::Char('d')) => {
            if state.last_was_d {
                state.reset();
                target.delete_current();
            } else {
                state.last_was_d = true;
            }
            true
        }

        // D — delete from cursor to end
        (KeyModifiers::SHIFT, KeyCode::Char('D')) => {
            state.reset();
            target.delete_from_cursor();
            true
        }

        // J — move item down (shift+j in visual/normal)
        (KeyModifiers::SHIFT, KeyCode::Char('J')) => {
            state.reset();
            target.move_item_down();
            true
        }

        // K — move item up
        (KeyModifiers::SHIFT, KeyCode::Char('K')) => {
            state.reset();
            target.move_item_up();
            true
        }

        _ => {
            state.last_was_d = false;
            false
        }
    }
}
