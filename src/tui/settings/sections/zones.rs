use ratatui::widgets::ListState;

use crate::config::zones::Zone;
use crate::vim::{SearchState, VimEditable, VimNavigable, VimSearchable};

// ------------------------------------------------------------------ //
//  ZoneList
// ------------------------------------------------------------------ //

pub struct ZoneList {
    pub zones: Vec<Zone>,
    pub cursor: usize,
    pub search: SearchState,
    pub matches: Vec<usize>,
    pub list_state: ListState,
    /// If Some, we are currently editing the zone at this index
    pub editing: Option<ZoneEdit>,
}

#[derive(Debug, Clone)]
pub struct ZoneEdit {
    pub index: usize,
    pub input: String,
    pub is_new: bool,
}

impl ZoneList {
    pub fn new(zones: Vec<Zone>) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            zones,
            cursor: 0,
            search: SearchState::new(),
            matches: vec![],
            editing: None,
            list_state,
        }
    }

    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    pub fn is_searching(&self) -> bool {
        self.search.active
    }

    // ---------------------------------------------------------------- //
    //  Editing
    // ---------------------------------------------------------------- //

    pub fn begin_edit(&mut self) {
        if self.zones.is_empty() {
            return;
        }
        let idx = self.cursor;
        let input = self.zones[idx].name.clone();
        self.editing = Some(ZoneEdit {
            index: idx,
            input,
            is_new: false,
        });
    }

    pub fn confirm_edit(&mut self) {
        let Some(edit) = self.editing.take() else {
            return;
        };
        let name = edit.input.trim().to_string();
        if name.is_empty() && edit.is_new {
            self.zones.remove(edit.index);
            self.cursor = edit.index.min(self.zones.len().saturating_sub(1));
        } else if !name.is_empty() {
            self.zones[edit.index] = Zone::new(name);
        }
        self.list_state.select(Some(self.cursor));
    }

    pub fn cancel_edit(&mut self) {
        let Some(edit) = self.editing.take() else {
            return;
        };
        if edit.is_new {
            self.zones.remove(edit.index);
            self.cursor = edit.index.min(self.zones.len().saturating_sub(1));
            self.list_state.select(Some(self.cursor));
        }
    }

    pub fn push_edit_char(&mut self, c: char) {
        if let Some(ref mut edit) = self.editing {
            edit.input.push(c);
            self.zones[edit.index] = Zone::new(edit.input.clone());
        }
    }

    pub fn pop_edit_char(&mut self) {
        if let Some(ref mut edit) = self.editing {
            edit.input.pop();
            self.zones[edit.index] = Zone::new(edit.input.clone());
        }
    }

    // ---------------------------------------------------------------- //
    //  Internal helpers
    // ---------------------------------------------------------------- //

    fn sync_cursor(&mut self) {
        self.list_state.select(Some(self.cursor));
    }
}

// ------------------------------------------------------------------ //
//  VimNavigable
// ------------------------------------------------------------------ //

impl VimNavigable for ZoneList {
    fn move_down(&mut self, n: usize) {
        self.cursor = (self.cursor + n).min(self.zones.len().saturating_sub(1));
        self.sync_cursor();
    }

    fn move_up(&mut self, n: usize) {
        self.cursor = self.cursor.saturating_sub(n);
        self.sync_cursor();
    }

    fn go_to_top(&mut self) {
        self.cursor = 0;
        self.sync_cursor();
    }

    fn go_to_bottom(&mut self) {
        self.cursor = self.zones.len().saturating_sub(1);
        self.sync_cursor();
    }

    fn len(&self) -> usize {
        self.zones.len()
    }
}

// ------------------------------------------------------------------ //
//  VimEditable
// ------------------------------------------------------------------ //

impl VimEditable for ZoneList {
    fn insert_above(&mut self) {
        let idx = self.cursor;
        self.zones.insert(idx, Zone::new(""));
        self.list_state.select(Some(idx));
    }

    fn insert_below(&mut self) {
        let idx = (self.cursor + 1).min(self.zones.len());
        self.zones.insert(idx, Zone::new(""));
        self.cursor = idx;
        self.list_state.select(Some(idx));
    }

    fn delete_current(&mut self) {
        if self.zones.is_empty() {
            return;
        }
        self.zones.remove(self.cursor);
        self.cursor = self.cursor.min(self.zones.len().saturating_sub(1));
        self.sync_cursor();
    }

    fn delete_from_cursor(&mut self) {
        if self.zones.is_empty() {
            return;
        }
        self.zones.truncate(self.cursor);
        self.cursor = self.cursor.min(self.zones.len().saturating_sub(1));
        self.sync_cursor();
    }

    fn move_item_up(&mut self) {
        if self.cursor > 0 {
            self.zones.swap(self.cursor, self.cursor - 1);
            self.cursor -= 1;
            self.sync_cursor();
        }
    }

    fn move_item_down(&mut self) {
        if self.cursor + 1 < self.zones.len() {
            self.zones.swap(self.cursor, self.cursor + 1);
            self.cursor += 1;
            self.sync_cursor();
        }
    }
}

// ------------------------------------------------------------------ //
//  VimSearchable
// ------------------------------------------------------------------ //

impl VimSearchable for ZoneList {
    fn search(&mut self, query: &str) {
        self.matches = self
            .zones
            .iter()
            .enumerate()
            .filter(|(_, z)| z.name.to_lowercase().contains(&query.to_lowercase()))
            .map(|(i, _)| i)
            .collect();

        if let Some(&first) = self.matches.first() {
            self.cursor = first;
            self.sync_cursor();
        }
    }

    fn next_match(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let next = self.matches
            .iter()
            .find(|&&i| i > self.cursor)
            .or_else(|| self.matches.first())
            .copied();
        if let Some(i) = next {
            self.cursor = i;
            self.sync_cursor();
        }
    }

    fn prev_match(&mut self) {
        if self.matches.is_empty() {
            return;
        }
        let prev = self.matches
            .iter()
            .rev()
            .find(|&&i| i < self.cursor)
            .or_else(|| self.matches.last())
            .copied();
        if let Some(i) = prev {
            self.cursor = i;
            self.sync_cursor();
        }
    }

    fn current_query(&self) -> &str {
        &self.search.query
    }

    fn match_count(&self) -> usize {
        self.matches.len()
    }
}
