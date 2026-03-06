use std::fmt::Display;
use std::io::Write;
use std::sync::mpsc::SendError;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("File error: {0}")]
    FileError(String),
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("HDF5 Error: {0}")]
    Hdf5(#[from] hdf5_metno::Error),
    #[error("Channel Error: {0}")]
    ChannelError(String),
    #[error("Clipboard Error: {0}")]
    ClipboardError(String),
    #[error("Invalid Command: {0}")]
    InvalidCommand(String),
}

impl<T> From<SendError<T>> for AppError {
    fn from(_: SendError<T>) -> Self {
        AppError::ChannelError("Failed to send message on channel".to_string())
    }
}

pub fn log_error(str: impl Display) {
    // TODO: Maybe fallback logpath with "dirs"
    let log_path_opt = option_env!("H5V_LOGPATH");
    if let Some(log_path) = log_path_opt {
        if let Ok(mut log_file) = std::fs::File::open(log_path) {
            // write!(log_file, "{}", str);
            let _ = write!(log_file, "{}", str);
        }
    }
}

pub fn log_error_panic(str: impl Display) {
    log_error(&str);
    panic!("{}", str);
}
