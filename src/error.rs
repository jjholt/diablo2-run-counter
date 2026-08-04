use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Could not determine home directory")]
    NoHomeDirectory,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("No keyboard devices found")]
    NoKeyboardDevices,

    #[error("Invalid device selection")]
    InvalidDeviceSelection,

    #[error("Input error: {0}")]
    Input(String),

    #[error("CSV writer error: {0}")]
    Writer(String),

    #[error("Failed to move session file: {0}")]
    FileMoveError(String),
}


impl From<keyboard_listener::error::Error> for AppError {
    fn from(value: keyboard_listener::error::Error) -> Self {
        value.into()
    }
}
