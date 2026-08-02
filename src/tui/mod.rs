pub mod app;
pub mod format;
pub mod settings;
pub mod ui;
pub mod zone_select;

use std::io;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
    },
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::config::zones::Zone;
use crate::error::AppError;
use crate::input::listener::InputEvent;
use crate::tui::app::App;
use crate::tui::zone_select::{draw_zone_select, handle_key as zone_handle_key, ZoneSelectAction, ZoneSelectState};

use crate::tui::settings::{
    input::handle_key as settings_handle_key,
    render::draw_settings,
    SettingsState,
    SettingsAction,
};

const TICK_RATE: Duration = Duration::from_millis(500);

pub fn run(
    mut app: App,
    input_rx: Receiver<InputEvent>,
    zones: Vec<Zone>,
) -> Result<(), AppError> {
    enable_raw_mode().map_err(|e| AppError::Input(e.to_string()))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
        .map_err(|e| AppError::Input(e.to_string()))?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)
        .map_err(|e| AppError::Input(e.to_string()))?;

    let result = run_inner(&mut terminal, &mut app, input_rx, zones);

    disable_raw_mode().map_err(|e| AppError::Input(e.to_string()))?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .map_err(|e| AppError::Input(e.to_string()))?;
    terminal
        .show_cursor()
        .map_err(|e| AppError::Input(e.to_string()))?;

    result
}

fn run_inner(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    input_rx: Receiver<InputEvent>,
    zones: Vec<Zone>,
) -> Result<(), AppError> {
    // Phase 1: zone selection
    let selected_zone = zone_selection_loop(terminal, zones)?;

    // Wire selected zone into app
    app.session = crate::session::session::Session::builder()
        .zone(selected_zone.clone())
        .build()
        .expect("session is valid");

    app.csv_writer = {
        let base_dir = app.config.resolved_output_path();
        let (writer, _handle) = crate::writer::csv_writer::CsvWriter::builder()
            .base_dir(base_dir)
            .zone(selected_zone)
            .build()
            .expect("csv writer is valid");
        writer
    };

    // Phase 2: main event loop
    main_loop(terminal, app, input_rx)
}

fn zone_selection_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    zones: Vec<Zone>,
) -> Result<Zone, AppError> {
    let mut state = ZoneSelectState::new(zones);
    let mut pending_count: Option<usize> = None;

    loop {
        terminal
            .draw(|frame| draw_zone_select(frame, &mut state))
            .map_err(|e| AppError::Input(e.to_string()))?;

        if event::poll(TICK_RATE).map_err(|e| AppError::Input(e.to_string()))? {
            if let Event::Key(key) = event::read().map_err(|e| AppError::Input(e.to_string()))? {
                match zone_handle_key(&mut state, key, &mut pending_count) {
                    ZoneSelectAction::Selected(zone) => return Ok(zone),
                    ZoneSelectAction::None => {}
                }
            }
        }
    }
}

fn main_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    input_rx: Receiver<InputEvent>,
) -> Result<(), AppError> {
    loop {
        terminal
            .draw(|frame| ui::draw(frame, app))
            .map_err(|e| AppError::Input(e.to_string()))?;

        if event::poll(TICK_RATE).map_err(|e| AppError::Input(e.to_string()))? {
            if let Event::Key(key) = event::read().map_err(|e| AppError::Input(e.to_string()))? {
                match (key.modifiers, key.code) {
                    // Open settings
                    (KeyModifiers::NONE, KeyCode::Char('?')) => {
                        settings_loop(terminal, app)?;
                    }
                    // Quit
                    (KeyModifiers::CONTROL, KeyCode::Char('c'))
                    | (KeyModifiers::NONE, KeyCode::Char('q')) => {
                        app.should_quit = true;
                    }
                    _ if app.error_message.is_some() => {
                        app.clear_error();
                    }
                    _ => {}
                }
            }
        }

        for event in input_rx.try_iter() {
            app.handle_input(event);
        }

        if app.should_quit {
            app.csv_writer.shutdown()?;
            return Ok(());
        }
    }
}


fn settings_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), AppError> {
    let zones = crate::config::load_zones_config()
        .map(|z| z.zones)
        .unwrap_or_default();

    let mut state = SettingsState::new(app.config.clone(), zones);

    loop {
        terminal
            .draw(|frame| draw_settings(frame, &mut state))
            .map_err(|e| AppError::Input(e.to_string()))?;

        if event::poll(Duration::from_millis(250))
            .map_err(|e| AppError::Input(e.to_string()))?
        {
            if let Event::Key(key) = event::read()
                .map_err(|e| AppError::Input(e.to_string()))?
            {
                match settings_handle_key(&mut state, key) {
                    SettingsAction::None => {}
                    SettingsAction::Save => {
                        app.config = state.config.clone();
                        crate::config::save_app_config(&app.config)?;

                        let new_zones = crate::config::zones::ZonesConfig::new(
                            state.zone_list.zones.clone(),
                        )
                        .map_err(|e| AppError::Config(e))?;
                        crate::config::save_zones_config(&new_zones)?;

                        let new_path = app.config.resolved_output_path();
                        if let Err(e) = app.csv_writer.move_to(new_path) {
                            app.error_message =
                                Some(format!("Failed to move session file: {e}"));
                        }

                        return Ok(());
                    }
                    SettingsAction::Close => return Ok(()),
                }
            }
        }
    }
}
