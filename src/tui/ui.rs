use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::session::session::SessionState;
use crate::tui::app::App;
use crate::tui::format::{format_duration, format_duration_or_empty, format_keybind};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(0),    // body
            Constraint::Length(3), // footer
        ])
        .split(area);

    draw_header(frame, app, chunks[0]);
    draw_body(frame, app, chunks[1]);
    draw_footer(frame, app, chunks[2]);

    // Error overlay — drawn last so it appears on top
    if let Some(ref msg) = app.error_message {
        draw_error(frame, msg, area);
    }
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let is_paused = app.session.state == SessionState::Paused;
    let is_idle = app.session.state == SessionState::Idle;

    let status = if is_paused {
        Span::styled(
            " [PAUSED] ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else if is_idle {
        Span::styled(
            " [WAITING] ",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " [RUNNING] ",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };

    let zone_name = app.session.zone.name.clone();

    let line = Line::from(vec![
        Span::styled(
            format!(" Zone: {}", zone_name),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        status,
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Diablo 2 Run Counter ")
        .title_alignment(Alignment::Center);

    let paragraph = Paragraph::new(line).block(block).alignment(Alignment::Left);

    frame.render_widget(paragraph, area);
}

fn draw_body(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default().borders(Borders::LEFT | Borders::RIGHT);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Split body into two columns: labels | values
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(20), // labels
            Constraint::Min(0),     // values
        ])
        .margin(1)
        .split(inner);

    let session = &app.session;
    let is_idle = session.state == SessionState::Idle;

    let labels = Paragraph::new(vec![
        Line::from(Span::styled("Run #", label_style())),
        Line::from(Span::raw("")),
        Line::from(Span::styled("Current Run", label_style())),
        Line::from(Span::styled("Session Time", label_style())),
        Line::from(Span::raw("")),
        Line::from(Span::styled("Average", label_style())),
        Line::from(Span::styled("Best", label_style())),
        Line::from(Span::styled("Worst", label_style())),
    ]);

    let run_number = if is_idle {
        "--".to_string()
    } else {
        format!("{:02}", session.run_count + 1)
    };

    let current_run = if is_idle {
        "--:--:--".to_string()
    } else {
        format_duration(session.current_run_elapsed())
    };

    let session_time = if is_idle {
        "--:--:--".to_string()
    } else {
        format_duration(session.session_elapsed())
    };

    let values = Paragraph::new(vec![
        Line::from(Span::styled(run_number, value_style())),
        Line::from(Span::raw("")),
        Line::from(Span::styled(current_run, value_style())),
        Line::from(Span::styled(session_time, value_style())),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            format_duration_or_empty(session.average()),
            stat_style(),
        )),
        Line::from(Span::styled(
            format_duration_or_empty(session.best()),
            stat_style(),
        )),
        Line::from(Span::styled(
            format_duration_or_empty(session.worst()),
            stat_style(),
        )),
    ]);

    frame.render_widget(labels, columns[0]);
    frame.render_widget(values, columns[1]);
}

// ------------------------------------------------------------------ //
//  Footer
// ------------------------------------------------------------------ //

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let next_bind = format_keybind(&app.config.keybinds.next);
    let next_str = &format!("Next: {}", next_bind);
    let pause_bind = format_keybind(&app.config.keybinds.pause);
    let pause_str = &format!("Pause: {}", pause_bind);

    let line = Line::from(vec![
        Span::raw("  "),
        hint_key(next_str),
        Span::raw("    "),
        hint_key(pause_str),
        Span::raw("    "),
        hint_key("Settings: Ctrl+, or ?"),
    ]);

    let block = Block::default().borders(Borders::ALL);
    let paragraph = Paragraph::new(line).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_error(frame: &mut Frame, message: &str, area: Rect) {
    // Centre a small popup
    let popup_area = centered_rect(60, 20, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Error ")
        .title_alignment(Alignment::Center)
        .style(Style::default().fg(Color::Red));

    let paragraph = Paragraph::new(message)
        .block(block)
        .alignment(Alignment::Center);

    frame.render_widget(Clear, popup_area);
    frame.render_widget(paragraph, popup_area);
}

/// Returns a centred `Rect` of `percent_x` width and `percent_y` height.
fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

fn label_style() -> Style {
    Style::default().fg(Color::DarkGray)
}

fn value_style() -> Style {
    Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

fn stat_style() -> Style {
    Style::default().fg(Color::Cyan)
}

fn hint_key(text: &str) -> Span<'_> {
    Span::styled(text, Style::default().fg(Color::DarkGray))
}
