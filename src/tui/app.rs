use std::sync::mpsc::Receiver;

use keyboard_listener::InputEvent;

use crate::config::app_config::{Action, AppConfig};
use crate::config::zones::Zone;
use crate::session::session::{Session, SessionState};
use crate::writer::csv_writer::CsvWriter;

pub struct App {
    pub session: Session,
    pub config: AppConfig<Action>,
    pub csv_writer: CsvWriter,
    pub should_quit: bool,
    pub error_message: Option<String>,
}

impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder::new()
    }

    /// Processes a single `InputEvent` from the listener thread.
    pub fn handle_input(&mut self, event: Action) {
        match event {
            Action::Next => {
                if let Some(completed) = self.session.next() {
                    if let Err(e) = self.csv_writer.write_run(completed) {
                        self.error_message = Some(format!("Failed to write run: {e}"));
                    }
                }
            }
            Action::Pause => {
                self.session.toggle_pause();
            }
            Action::None => {}
        }
    }

    /// Clears any displayed error message.
    pub fn clear_error(&mut self) {
        self.error_message = None;
    }

}

#[derive(Default)]
pub struct AppBuilder {
    session: Option<Session>,
    config: Option<AppConfig<Action>>,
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

    pub fn config(mut self, config: AppConfig<Action>) -> Self {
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
