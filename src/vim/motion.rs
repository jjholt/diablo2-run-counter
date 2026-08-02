use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

// ------------------------------------------------------------------ //
//  VimNavigable trait
// ------------------------------------------------------------------ //

pub trait VimNavigable {
    fn move_down(&mut self, n: usize);
    fn move_up(&mut self, n: usize);
    fn go_to_top(&mut self);
    fn go_to_bottom(&mut self);
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// ------------------------------------------------------------------ //
//  MotionState
// ------------------------------------------------------------------ //

/// Tracks pending count and `g` press for `gg` motion.
/// Embed this in any widget that wants vim navigation.
#[derive(Debug, Default, Clone)]
pub struct MotionState {
    pub pending_count: Option<usize>,
    pub last_was_g: bool,
}

impl MotionState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Accumulates a digit into `pending_count`.
    pub fn push_digit(&mut self, c: char) {
        let digit = c.to_digit(10).unwrap() as usize;
        self.pending_count = Some(self.pending_count.unwrap_or(0) * 10 + digit);
    }

    /// Takes and resets `pending_count`, returning 1 if none was set.
    pub fn take_count(&mut self) -> usize {
        self.pending_count.take().unwrap_or(1)
    }

    pub fn reset(&mut self) {
        self.pending_count = None;
        self.last_was_g = false;
    }
}

// ------------------------------------------------------------------ //
//  Motion key handler
// ------------------------------------------------------------------ //

/// Processes a key event for a `VimNavigable` widget.
/// Returns `true` if the key was consumed.
pub fn handle_motion_key<T: VimNavigable>(
    target: &mut T,
    state: &mut MotionState,
    key: KeyEvent,
) -> bool {
    match (key.modifiers, key.code) {
        // Digit prefix
        (KeyModifiers::NONE, KeyCode::Char(c)) if c.is_ascii_digit() && c != '0' => {
            state.push_digit(c);
            true
        }

        // j — move down
        (KeyModifiers::NONE, KeyCode::Char('j')) => {
            let n = state.take_count();
            target.move_down(n);
            state.last_was_g = false;
            true
        }

        // k — move up
        (KeyModifiers::NONE, KeyCode::Char('k')) => {
            let n = state.take_count();
            target.move_up(n);
            state.last_was_g = false;
            true
        }

        // G — go to bottom
        (KeyModifiers::SHIFT, KeyCode::Char('G')) => {
            state.reset();
            target.go_to_bottom();
            true
        }

        // gg — go to top
        (KeyModifiers::NONE, KeyCode::Char('g')) => {
            if state.last_was_g {
                state.reset();
                target.go_to_top();
            } else {
                state.last_was_g = true;
            }
            true
        }

        _ => {
            // Any unrecognised key resets the g state but not pending_count
            state.last_was_g = false;
            false
        }
    }
}
