use std::sync::mpsc::Receiver;

use crate::config::app_config::AppConfig;
use crate::config::zones::Zone;
use crate::input::listener::InputEvent;
use crate::session::session::{Session, SessionState};
use crate::writer::csv_writer::CsvWriter;

// ------------------------------------------------------------------ //
//  App
// ------------------------------------------------------------------ //

pub struct App {
    pub session: Session,
    pub config: AppConfig,
    pub csv_writer: CsvWriter,
    pub should_quit: bool,
    pub error_message: Option<String>,
}

impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder::new()
    }

    /// Processes a single `InputEvent` from the listener thread.
    pub fn handle_input(&mut self, event: InputEvent) {
        match event {
            InputEvent::Next => self.handle_next(),
            InputEvent::Pause => self.handle_pause(),
        }
    }

    /// Clears any displayed error message.
    pub fn clear_error(&mut self) {
        self.error_message = None;
    }

    // ---------------------------------------------------------------- //
    //  Handlers
    // ---------------------------------------------------------------- //

    fn handle_next(&mut self) {
        if let Some(completed) = self.session.next() {
            if let Err(e) = self.csv_writer.write_run(completed) {
                self.error_message = Some(format!("Failed to write run: {e}"));
            }
        }
    }

    fn handle_pause(&mut self) {
        self.session.toggle_pause();
    }
}

// ------------------------------------------------------------------ //
//  App Builder
// ------------------------------------------------------------------ //

#[derive(Default)]
pub struct AppBuilder {
    session: Option<Session>,
    config: Option<AppConfig>,
    csv_writer: Option<CsvWriter>,
}

impl AppBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn session(mut self, session: Session) -> Self {
        self.session = Some(session);
        self
    }

    pub fn config(mut self, config: AppConfig) -> Self {
        self.config = Some(config);
        self
    }

    pub fn csv_writer(mut self, csv_writer: CsvWriter) -> Self {
        self.csv_writer = Some(csv_writer);
        self
    }

    pub fn build(self) -> Result<App, String> {
        let session = self
            .session
            .ok_or_else(|| "App requires a session".to_string())?;
        let config = self
            .config
            .ok_or_else(|| "App requires a config".to_string())?;
        let csv_writer = self
            .csv_writer
            .ok_or_else(|| "App requires a csv_writer".to_string())?;

        Ok(App {
            session,
            config,
            csv_writer,
            should_quit: false,
            error_message: None,
        })
    }
}
