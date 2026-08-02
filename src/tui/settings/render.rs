use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::tui::settings::{Section, SettingsMode, SettingsState};
use crate::tui::format::format_keybind;

use crate::vim::VimSearchable;

pub fn draw_settings(frame: &mut Frame, state: &mut SettingsState) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // body
            Constraint::Length(3), // footer
        ])
        .split(area);

    draw_header(frame, chunks[0]);
    draw_body(frame, state, chunks[1]);
    draw_footer(frame, state, chunks[2]);
}

// ------------------------------------------------------------------ //
//  Header
// ------------------------------------------------------------------ //

fn draw_header(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Settings ")
        .title_alignment(Alignment::Center);

    let paragraph = Paragraph::new(Line::from(Span::styled(
        "  j/k: navigate   Enter: edit   :: command   Tab: buttons   q: quit",
        Style::default().fg(Color::DarkGray),
    )))
    .block(block);

    frame.render_widget(paragraph, area);
}

// ------------------------------------------------------------------ //
//  Body
// ------------------------------------------------------------------ //

fn draw_body(frame: &mut Frame, state: &mut SettingsState, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // output path
            Constraint::Length(4),  // keybinds (border + 2 rows)
            Constraint::Min(0),     // zones
            Constraint::Length(3),  // buttons
        ])
        .split(area);

    draw_output_path(frame, state, chunks[0]);
    draw_keybinds(frame, state, chunks[1]);
    draw_zones(frame, state, chunks[2]);
    draw_buttons(frame, state, chunks[3]);
}

// ------------------------------------------------------------------ //
//  Output path
// ------------------------------------------------------------------ //

fn draw_output_path(frame: &mut Frame, state: &SettingsState, area: Rect) {
    let is_active = state.active_section == Section::OutputPath;
    let is_editing = state.mode == SettingsMode::EditingPath;

    let display = if is_editing {
        if let Some(ref edit) = state.path_edit {
            format!("  {}_", edit.input)
        } else {
            format!("  {}", state.config.output_path)
        }
    } else {
        format!("  {}", state.config.output_path)
    };

    let text_style = if is_editing {
        Style::default().fg(Color::Yellow)
    } else if is_active {
        Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Output Path ")
        .border_style(active_border(is_active));

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(display, text_style))).block(block),
        area,
    );
}

// ------------------------------------------------------------------ //
//  Keybinds
// ------------------------------------------------------------------ //

fn draw_keybinds(frame: &mut Frame, state: &SettingsState, area: Rect) {
    let is_active = state.active_section == Section::Keybinds;
    let is_capturing = state.mode == SettingsMode::CapturingKeybind;

    let keybinds = [
        ("Next", &state.config.keybinds.next, 0usize),
        ("Pause", &state.config.keybinds.pause, 1usize),
    ];

    let items: Vec<ListItem> = keybinds
        .iter()
        .map(|(label, bind, idx)| {
            let selected = is_active && state.keybind_cursor == *idx;
            let capturing_this = is_capturing
                && state.capture.as_ref().map_or(false, |c| {
                    (*idx == 0
                        && c.target == crate::tui::settings::sections::keybinds::KeybindTarget::Next)
                        || (*idx == 1
                            && c.target
                                == crate::tui::settings::sections::keybinds::KeybindTarget::Pause)
                });

            let value = if capturing_this {
                let remaining = state.capture.as_ref().map_or(0, |c| c.remaining());
                format!("Press new keybind... ({}s)", remaining)
            } else {
                format_keybind(bind)
            };

            let label_span = Span::styled(
                format!("  {:<10}", label),
                Style::default().fg(Color::DarkGray),
            );
            let value_span = Span::styled(
                value,
                if capturing_this {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else if selected {
                    Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Cyan)
                },
            );

            ListItem::new(Line::from(vec![label_span, value_span]))
        })
        .collect();

    let mut list_state = ListState::default();
    if is_active {
        list_state.select(Some(state.keybind_cursor));
    }

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Keybinds ")
                .border_style(active_border(is_active)),
        )
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD));

    frame.render_stateful_widget(list, area, &mut list_state);
}

// ------------------------------------------------------------------ //
//  Zones
// ------------------------------------------------------------------ //

fn draw_zones(frame: &mut Frame, state: &mut SettingsState, area: Rect) {
    let is_active = state.active_section == Section::Zones;

    let items: Vec<ListItem> = state
        .zone_list
        .zones
        .iter()
        .enumerate()
        .map(|(i, zone)| {
            let is_editing = state
                .zone_list
                .editing
                .as_ref()
                .map_or(false, |e| e.index == i);

            let display = if is_editing {
                if let Some(ref edit) = state.zone_list.editing {
                    format!(" {}_", edit.input)
                } else {
                    format!(" {}", zone.name)
                }
            } else {
                format!(" {}", zone.name)
            };

            let is_match = state.zone_list.matches.contains(&i);

            let style = if is_editing {
                Style::default().fg(Color::Yellow)
            } else if is_match {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            ListItem::new(Line::from(Span::styled(display, style)))
        })
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Zones ")
                .border_style(active_border(is_active)),
        )
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
        .highlight_symbol("");

    if is_active {
        frame.render_stateful_widget(list, area, &mut state.zone_list.list_state);
    } else {
        let mut dummy = ListState::default();
        frame.render_stateful_widget(list, area, &mut dummy);
    }
}

// ------------------------------------------------------------------ //
//  Buttons
// ------------------------------------------------------------------ //

fn draw_buttons(frame: &mut Frame, state: &SettingsState, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let save_active = state.active_section == Section::SaveButton;
    let cancel_active = state.active_section == Section::CancelButton;

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "  [ Save ]",
            if save_active {
                Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Green)
            },
        )))
        .block(Block::default().borders(Borders::ALL)),
        chunks[0],
    );

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "  [ Cancel ]",
            if cancel_active {
                Style::default().fg(Color::Black).bg(Color::Red).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Red)
            },
        )))
        .block(Block::default().borders(Borders::ALL)),
        chunks[1],
    );
}

// ------------------------------------------------------------------ //
//  Footer
// ------------------------------------------------------------------ //

fn draw_footer(frame: &mut Frame, state: &SettingsState, area: Rect) {
    let (content, style) = match &state.mode {
        SettingsMode::CommandLine { input } => (
            format!(":{}",  input),
            Style::default().fg(Color::White),
        ),
        SettingsMode::UnsavedWarning => (
            "  Unsaved changes — Enter to discard and quit, Esc to go back".to_string(),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        SettingsMode::EditingPath => (
            "  Tab: complete   Enter: confirm   Esc: cancel".to_string(),
            Style::default().fg(Color::DarkGray),
        ),
        SettingsMode::EditingZone => (
            "  Enter: confirm   Esc: cancel".to_string(),
            Style::default().fg(Color::DarkGray),
        ),
        SettingsMode::CapturingKeybind => (
            "  Press the new key combination...   Esc: cancel".to_string(),
            Style::default().fg(Color::DarkGray),
        ),
        SettingsMode::Normal => {
            if let Some(ref err) = state.error {
                (
                    format!("  Error: {}", err),
                    Style::default().fg(Color::Red),
                )
            } else if state.zone_list.is_searching() {
                (
                    format!(
                        "  /{}_   ({} match{})",
                        state.zone_list.current_query(),
                        state.zone_list.match_count(),
                        if state.zone_list.match_count() == 1 { "" } else { "es" }
                    ),
                    Style::default().fg(Color::Yellow),
                )
            } else {
                (
                    "  j/k: navigate   Enter: edit   :: command   Tab: buttons   q: quit".to_string(),
                    Style::default().fg(Color::DarkGray),
                )
            }
        }
    };

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(content, style)))
            .block(Block::default().borders(Borders::ALL)),
        area,
    );
}

// ------------------------------------------------------------------ //
//  Style helpers
// ------------------------------------------------------------------ //

fn active_border(active: bool) -> Style {
    if active {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    }
}
