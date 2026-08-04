mod config;
mod error;
// mod input;
mod session;
mod tui;
mod writer;
mod vim;

use keyboard_listener::*;

use config::{load_app_config, load_zones_config};
use session::session::Session;
use tui::app::App;
use writer::csv_writer::CsvWriter;

pub use config::app_config::Action;

fn main() {
    if let Err(e) = run() {
        eprintln!("\nError: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), error::AppError> {
    let app_config = load_app_config()?;
    let zones_config = load_zones_config()?;

    // Keyboard device selection
    let selected = scan_keyboards()?.select_keyboard()?;

    // Placeholder session and writer — replaced after zone selection
    let placeholder_zone = zones_config.zones[0].clone();
    let session = Session::builder()
        .zone(placeholder_zone.clone())
        .build()
        .expect("session is valid");

    let base_dir = app_config.resolved_output_path();
    let (csv_writer, _writer_handle) = CsvWriter::builder()
        .base_dir(base_dir)
        .zone(placeholder_zone)
        .build()?;

    // Input listener
    let (_listener_handle, input_rx) = keyboard_listener::Listener::builder()
        .device(selected)
        .binds(app_config.keybinds.clone())
        .build()?
        .spawn();

    // Build app
    let app = App::builder()
        .session(session)
        .config(app_config)
        .csv_writer(csv_writer)
        .build()
        .expect("app is valid");

    tui::run(app, input_rx, zones_config.zones)?;

    Ok(())
}
