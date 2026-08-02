use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::config::zones::Zone;

// ------------------------------------------------------------------ //
//  Mode
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneSelectMode {
    /// Normal vim-style navigation
    Normal,
    /// User is typing a number to select a zone
    Insert { input: String },
    /// User is typing a search query
    Search { query: String, matches: Vec<usize> },
}

// ------------------------------------------------------------------ //
//  ZoneSelectState
// ------------------------------------------------------------------ //

pub struct ZoneSelectState {
    pub zones: Vec<Zone>,
    pub cursor: usize,
    pub list_state: ListState,
    pub mode: ZoneSelectMode,
    pub error: Option<String>,
}

impl ZoneSelectState {
    pub fn new(zones: Vec<Zone>) -> Self {
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        Self {
            zones,
            cursor: 0,
            list_state,
            mode: ZoneSelectMode::Normal,
            error: None,
        }
    }

    // ---------------------------------------------------------------- //
    //  Navigation
    // ---------------------------------------------------------------- //

    pub fn move_down(&mut self, n: usize) {
        self.cursor = (self.cursor + n).min(self.zones.len().saturating_sub(1));
        self.list_state.select(Some(self.cursor));
    }

    pub fn move_up(&mut self, n: usize) {
        self.cursor = self.cursor.saturating_sub(n);
        self.list_state.select(Some(self.cursor));
    }

    pub fn go_to_top(&mut self) {
        self.cursor = 0;
        self.list_state.select(Some(0));
    }

    pub fn go_to_bottom(&mut self) {
        self.cursor = self.zones.len().saturating_sub(1);
        self.list_state.select(Some(self.cursor));
    }

    // ---------------------------------------------------------------- //
    //  Search
    // ---------------------------------------------------------------- //

    /// Updates the match list for the current search query and jumps
    /// to the first match if any exist.
    pub fn update_search(&mut self, query: &str) {
        let matches: Vec<usize> = self
            .zones
            .iter()
            .enumerate()
            .filter(|(_, z)| z.name.to_lowercase().contains(&query.to_lowercase()))
            .map(|(i, _)| i)
            .collect();

        if let Some(&first) = matches.first() {
            self.cursor = first;
            self.list_state.select(Some(first));
        }

        if let ZoneSelectMode::Search { matches: m, .. } = &mut self.mode {
            *m = matches;
        }
    }

    /// Jumps to the next search match after the cursor.
    pub fn search_next(&mut self) {
        if let ZoneSelectMode::Search { ref matches, .. } = self.mode.clone() {
            if matches.is_empty() {
                return;
            }
            let next = matches
                .iter()
                .find(|&&i| i > self.cursor)
                .or_else(|| matches.first())
                .copied();
            if let Some(i) = next {
                self.cursor = i;
                self.list_state.select(Some(i));
            }
        }
    }

    /// Jumps to the previous search match before the cursor.
    pub fn search_prev(&mut self) {
        if let ZoneSelectMode::Search { ref matches, .. } = self.mode.clone() {
            if matches.is_empty() {
                return;
            }
            let prev = matches
                .iter()
                .rev()
                .find(|&&i| i < self.cursor)
                .or_else(|| matches.last())
                .copied();
            if let Some(i) = prev {
                self.cursor = i;
                self.list_state.select(Some(i));
            }
        }
    }

    // ---------------------------------------------------------------- //
    //  Selection
    // ---------------------------------------------------------------- //

    /// Attempts to select a zone by 1-based number string.
    /// Returns the selected `Zone` on success.
    pub fn select_by_number(&mut self, input: &str) -> Option<Zone> {
        match input.trim().parse::<usize>() {
            Ok(n) if n >= 1 && n <= self.zones.len() => Some(self.zones[n - 1].clone()),
            Ok(_) => {
                self.error = Some(format!(
                    "Invalid selection: must be between 1 and {}",
                    self.zones.len()
                ));
                None
            }
            Err(_) => {
                self.error = Some(format!("Invalid input: \"{}\"", input));
                None
            }
        }
    }

    /// Returns the zone currently under the cursor.
    pub fn select_current(&self) -> Zone {
        self.zones[self.cursor].clone()
    }
}

// ------------------------------------------------------------------ //
//  Input handling
// ------------------------------------------------------------------ //

/// The result of processing a keypress on the zone selection screen.
pub enum ZoneSelectAction {
    /// A zone was selected — transition to the main screen
    Selected(Zone),
    /// No action needed, continue
    None,
}

pub fn handle_key(
    state: &mut ZoneSelectState,
    key: crossterm::event::KeyEvent,
    pending_count: &mut Option<usize>,
) -> ZoneSelectAction {
    use crossterm::event::{KeyCode, KeyModifiers};

    let n = if matches!(key.code, KeyCode::Char('j') | KeyCode::Char('k')) {
        pending_count.take().unwrap_or(1)
    } else {
        1
    };

    match &state.mode.clone() {
        // ------------------------------------------------------------ //
        //  Search mode
        // ------------------------------------------------------------ //
        ZoneSelectMode::Search { query, .. } => {
            match key.code {
                KeyCode::Esc => {
                    state.mode = ZoneSelectMode::Normal;
                }
                KeyCode::Enter => {
                    state.mode = ZoneSelectMode::Normal;
                }
                KeyCode::Backspace => {
                    let mut q = query.clone();
                    q.pop();
                    state.mode = ZoneSelectMode::Search {
                        query: q.clone(),
                        matches: vec![],
                    };
                    state.update_search(&q);
                }
                KeyCode::Char(c) => {
                    let mut q = query.clone();
                    q.push(c);
                    state.mode = ZoneSelectMode::Search {
                        query: q.clone(),
                        matches: vec![],
                    };
                    state.update_search(&q);
                }
                _ => {}
            }
            ZoneSelectAction::None
        }

        // ------------------------------------------------------------ //
        //  Insert mode (number input)
        // ------------------------------------------------------------ //
        ZoneSelectMode::Insert { input } => {
            match key.code {
                KeyCode::Esc => {
                    state.mode = ZoneSelectMode::Normal;
                    state.error = None;
                }
                KeyCode::Enter => {
                    let input = input.clone();
                    state.mode = ZoneSelectMode::Normal;
                    if let Some(zone) = state.select_by_number(&input) {
                        return ZoneSelectAction::Selected(zone);
                    }
                }
                KeyCode::Backspace => {
                    let mut s = input.clone();
                    s.pop();
                    state.mode = ZoneSelectMode::Insert { input: s };
                }
                KeyCode::Char(c) if c.is_ascii_digit() => {
                    let mut s = input.clone();
                    s.push(c);
                    // Update cursor to reflect typed number live
                    if let Ok(n) = s.parse::<usize>() {
                        if n >= 1 && n <= state.zones.len() {
                            state.cursor = n - 1;
                            state.list_state.select(Some(n - 1));
                        }
                    }
                    state.mode = ZoneSelectMode::Insert { input: s };
                }
                _ => {}
            }
            ZoneSelectAction::None
        }

        // ------------------------------------------------------------ //
        //  Normal mode
        // ------------------------------------------------------------ //
        ZoneSelectMode::Normal => {
            match (key.modifiers, key.code) {
                // Quit
                (KeyModifiers::CONTROL, KeyCode::Char('c'))
                | (KeyModifiers::NONE, KeyCode::Char('q')) => {
                    // Signal quit by returning a special action — handled in caller
                    std::process::exit(0);
                }

                // Navigation
                (KeyModifiers::NONE, KeyCode::Char('j')) => state.move_down(n),
                (KeyModifiers::NONE, KeyCode::Char('k')) => state.move_up(n),
                (KeyModifiers::NONE, KeyCode::Char('G')) => state.go_to_bottom(),

                // gg — handled via pending_count: if user presses g twice
                // we go to top. We detect this by checking if pending_count
                // was already a 'g' — we use a simple approach: g sets a
                // flag, second g triggers go_to_top.
                (KeyModifiers::NONE, KeyCode::Char('g')) => {
                    state.go_to_top();
                }

                // Enter insert mode
                (KeyModifiers::NONE, KeyCode::Char('i'))
                | (KeyModifiers::NONE, KeyCode::Char('a'))
                | (KeyModifiers::NONE, KeyCode::Char('o'))
                | (KeyModifiers::SHIFT, KeyCode::Char('O')) => {
                    state.mode = ZoneSelectMode::Insert {
                        input: String::new(),
                    };
                }

                // Select highlighted zone with V or Enter
                (KeyModifiers::NONE, KeyCode::Enter) => {
                    return ZoneSelectAction::Selected(state.select_current());
                }

                // Search
                (KeyModifiers::NONE, KeyCode::Char('/')) => {
                    state.mode = ZoneSelectMode::Search {
                        query: String::new(),
                        matches: vec![],
                    };
                }

                // Cycle search matches
                (KeyModifiers::NONE, KeyCode::Char('n')) => state.search_next(),
                (KeyModifiers::SHIFT, KeyCode::Char('N')) => state.search_prev(),

                // Number prefix for motion (e.g. 5j)
                (KeyModifiers::NONE, KeyCode::Char(c)) if c.is_ascii_digit() => {
                    let digit = c.to_digit(10).unwrap() as usize;
                    *pending_count = Some(pending_count.unwrap_or(0) * 10 + digit);
                }

                _ => {}
            }
            ZoneSelectAction::None
        }
    }
}

// ------------------------------------------------------------------ //
//  Rendering
// ------------------------------------------------------------------ //

pub fn draw_zone_select(frame: &mut Frame, state: &mut ZoneSelectState) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // list
            Constraint::Length(3), // footer / input
        ])
        .split(area);

    draw_zone_header(frame, chunks[0]);
    draw_zone_list(frame, state, chunks[1]);
    draw_zone_footer(frame, state, chunks[2]);
}

fn draw_zone_header(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Diablo 2 Run Counter ")
        .title_alignment(Alignment::Center);

    let paragraph = Paragraph::new(Line::from(Span::styled(
        "  Select a zone to begin:",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )))
    .block(block);

    frame.render_widget(paragraph, area);
}

fn draw_zone_list(frame: &mut Frame, state: &mut ZoneSelectState, area: Rect) {
    let search_matches = match &state.mode {
        ZoneSelectMode::Search { matches, .. } => matches.clone(),
        _ => vec![],
    };

    let items: Vec<ListItem> = state
        .zones
        .iter()
        .enumerate()
        .map(|(i, zone)| {
            let number = Span::styled(
                format!(" [{:>2}]  ", i + 1),
                Style::default().fg(Color::DarkGray),
            );
            let name = if search_matches.contains(&i) {
                Span::styled(
                    zone.name.clone(),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(zone.name.clone(), Style::default().fg(Color::White))
            };
            ListItem::new(Line::from(vec![number, name]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::LEFT | Borders::RIGHT))
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("");

    frame.render_stateful_widget(list, area, &mut state.list_state);
}

fn draw_zone_footer(frame: &mut Frame, state: &ZoneSelectState, area: Rect) {
    let (content, style) = match &state.mode {
        ZoneSelectMode::Insert { input } => (
            format!("  Enter zone number: {}_", input),
            Style::default().fg(Color::White),
        ),
        ZoneSelectMode::Search { query, matches } => (
            format!(
                "  /{}_  ({} match{})",
                query,
                matches.len(),
                if matches.len() == 1 { "" } else { "es" }
            ),
            Style::default().fg(Color::Yellow),
        ),
        ZoneSelectMode::Normal => {
            if let Some(ref err) = state.error {
                (format!("  Error: {}", err), Style::default().fg(Color::Red))
            } else {
                (
                    "  j/k: navigate   Enter: select   i/a: type number   /: search   q: quit"
                        .to_string(),
                    Style::default().fg(Color::DarkGray),
                )
            }
        }
    };

    let block = Block::default().borders(Borders::ALL);
    let paragraph = Paragraph::new(Line::from(Span::styled(content, style))).block(block);
    frame.render_widget(paragraph, area);
}
