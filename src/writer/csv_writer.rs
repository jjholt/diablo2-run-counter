use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use chrono::Local;

use crate::config::zones::Zone;
use crate::error::AppError;
use crate::session::session::CompletedRun;

// ------------------------------------------------------------------ //
//  Writer command
// ------------------------------------------------------------------ //

pub enum WriterCommand {
    WriteRun(CompletedRun),
    MoveTo(PathBuf),
    Shutdown,
}

// ------------------------------------------------------------------ //
//  CsvWriter
// ------------------------------------------------------------------ //

pub struct CsvWriter {
    tx: mpsc::Sender<WriterCommand>,
}

impl CsvWriter {
    pub fn builder() -> CsvWriterBuilder {
        CsvWriterBuilder::new()
    }

    pub fn write_run(&self, run: CompletedRun) -> Result<(), AppError> {
        self.tx
            .send(WriterCommand::WriteRun(run))
            .map_err(|e| AppError::Writer(e.to_string()))
    }

    pub fn move_to(&self, new_base: PathBuf) -> Result<(), AppError> {
        self.tx
            .send(WriterCommand::MoveTo(new_base))
            .map_err(|e| AppError::Writer(e.to_string()))
    }

    pub fn shutdown(&self) -> Result<(), AppError> {
        self.tx
            .send(WriterCommand::Shutdown)
            .map_err(|e| AppError::Writer(e.to_string()))
    }
}

// ------------------------------------------------------------------ //
//  CsvWriter Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct CsvWriterBuilder {
    base_dir: Option<PathBuf>,
    zone: Option<Zone>,
}

impl CsvWriterBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn base_dir(mut self, base_dir: PathBuf) -> Self {
        self.base_dir = Some(base_dir);
        self
    }

    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = Some(zone);
        self
    }

    /// Builds the `CsvWriter` and spawns the writer thread.
    /// No file is created yet — creation is deferred to the first
    /// `WriteRun` command.
    pub fn build(self) -> Result<(CsvWriter, thread::JoinHandle<Result<(), AppError>>), AppError> {
        let base_dir = self
            .base_dir
            .ok_or_else(|| AppError::Writer("CsvWriter requires a base_dir".to_string()))?;
        let zone = self
            .zone
            .ok_or_else(|| AppError::Writer("CsvWriter requires a zone".to_string()))?;

        let (tx, rx) = mpsc::channel::<WriterCommand>();
        let handle = thread::spawn(move || writer_thread(rx, base_dir, zone));

        Ok((CsvWriter { tx }, handle))
    }
}

// ------------------------------------------------------------------ //
//  Writer thread
// ------------------------------------------------------------------ //

/// Holds the lazily-created file handle and its path.
struct WriterState {
    file: BufWriter<File>,
    current_path: PathBuf,
}

impl WriterState {
    /// Creates the zone subdirectory and a new timestamped CSV file,
    /// writes the header row, and returns a `WriterState`.
    fn create(base_dir: &PathBuf, zone: &Zone) -> Result<Self, AppError> {
        let zone_dir = base_dir.join(zone.sanitized_name());
        fs::create_dir_all(&zone_dir)?;

        let filename = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string() + ".csv";
        let current_path = zone_dir.join(filename);

        let file = File::create(&current_path)?;
        let mut writer = BufWriter::new(file);
        writeln!(writer, "run_number,elapsed_seconds")?;
        writer.flush()?;

        Ok(Self {
            file: writer,
            current_path,
        })
    }

    /// Writes a single run row to the CSV.
    fn write_run(&mut self, run: &CompletedRun) -> Result<(), AppError> {
        writeln!(self.file, "{},{}", run.run_number, run.elapsed.as_secs())
            .map_err(|e| AppError::Writer(e.to_string()))?;
        self.file
            .flush()
            .map_err(|e| AppError::Writer(e.to_string()))
    }

    /// Moves the CSV file to a new base directory and re-opens it
    /// in append mode at the new path.
    fn move_to(&mut self, new_base: &PathBuf, zone: &Zone) -> Result<(), AppError> {
        self.file
            .flush()
            .map_err(|e| AppError::FileMoveError(e.to_string()))?;

        let new_zone_dir = new_base.join(zone.sanitized_name());
        fs::create_dir_all(&new_zone_dir).map_err(|e| AppError::FileMoveError(e.to_string()))?;

        let filename = self
            .current_path
            .file_name()
            .ok_or_else(|| AppError::FileMoveError("Could not determine filename".to_string()))?;

        let new_path = new_zone_dir.join(filename);

        fs::rename(&self.current_path, &new_path)
            .map_err(|e| AppError::FileMoveError(e.to_string()))?;

        let new_file = OpenOptions::new()
            .append(true)
            .open(&new_path)
            .map_err(|e| AppError::FileMoveError(e.to_string()))?;

        self.file = BufWriter::new(new_file);
        self.current_path = new_path;

        Ok(())
    }
}

/// The writer thread loop. File creation is deferred until the first
/// `WriteRun` command. If `Shutdown` is received before any run is
/// written, no file is ever created.
fn writer_thread(
    rx: mpsc::Receiver<WriterCommand>,
    mut base_dir: PathBuf,
    zone: Zone,
) -> Result<(), AppError> {
    // None until the first WriteRun is received
    let mut state: Option<WriterState> = None;

    for command in rx {
        match command {
            WriterCommand::WriteRun(run) => {
                // Lazily create the file on the first run
                let writer = match state.as_mut() {
                    Some(w) => w,
                    None => {
                        state = Some(WriterState::create(&base_dir, &zone)?);
                        state.as_mut().unwrap()
                    }
                };
                writer.write_run(&run)?;
            }

            WriterCommand::MoveTo(new_base) => {
                // Only move if a file has actually been created
                if let Some(ref mut w) = state {
                    w.move_to(&new_base, &zone)?;
                }
                // Update base_dir regardless so future file creation
                // uses the new path
                // We shadow base_dir since it's moved into the thread
                base_dir = new_base;
            }

            WriterCommand::Shutdown => {
                if let Some(ref mut w) = state {
                    w.file
                        .flush()
                        .map_err(|e| AppError::Writer(e.to_string()))?;
                }
                return Ok(());
            }
        }
    }

    Ok(())
}
