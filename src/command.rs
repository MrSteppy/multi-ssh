use crate::log;
use crate::logger::{LogLevel, Logger};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::process::{Command, ExitStatus, Stdio};

pub trait LogRunnable {
  fn run(&mut self, logger: &Logger) -> Result<(), ExecutionError>;
}

impl LogRunnable for Command {
  fn run(&mut self, logger: &Logger) -> Result<(), SpecificExecutionError> {
    //TODO I'm not happy yet with the implementation of this method
    match logger.level {
      LogLevel::Debug | LogLevel::Info => self
        .status()
        .map_err(ExecutionError::StartError)
        .and_then(|status| {
          if status.success() {
            Ok(())
          } else {
            Err(ExecutionError::BadExitStatus(status))
          }
        }),
      LogLevel::Error => self
        .stdout(Stdio::piped())
        .output()
        .map_err(ExecutionError::StartError)
        .and_then(|output| {
          if output.status.success() {
            Ok(())
          } else {
            log!(logger, error, "{}", String::from_utf8_lossy(&output.stderr));
            Err(ExecutionError::BadExitStatus(output.status))
          }
        }),
    }
    .map_err(|error| SpecificExecutionError {
      command: self,
      error,
    })
  }
}

#[derive(Debug)]
pub struct SpecificExecutionError<'a> {
  pub command: &'a Command,
  pub error: ExecutionError,
}

impl Display for SpecificExecutionError<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    write!(
      f,
      "Failed to execute command {}: {}",
      self.command, self.error
    )
  }
}

impl Error for SpecificExecutionError<'_> {}

#[derive(Debug)]
pub enum ExecutionError {
  StartError(io::Error),
  BadExitStatus(ExitStatus),
}

impl From<io::Error> for ExecutionError {
  fn from(value: io::Error) -> Self {
    Self::StartError(value)
  }
}

impl From<ExitStatus> for ExecutionError {
  fn from(value: ExitStatus) -> Self {
    Self::BadExitStatus(value)
  }
}

impl Display for ExecutionError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      ExecutionError::StartError(e) => write!(f, "failed to start command: {}", e),
      ExecutionError::BadExitStatus(status) => {
        write!(f, "command failed with exit status: {}", status)
      }
    }
  }
}

impl Error for ExecutionError {}
