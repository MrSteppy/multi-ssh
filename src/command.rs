use crate::log;
use crate::logger::{LogLevel, Logger};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::process::{Command, ExitStatus, Stdio};

pub trait LogRunnable {
  fn run(&mut self, logger: &Logger) -> Result<(), SpecificExecutionError>;
}

impl LogRunnable for Command {
  fn run(&mut self, logger: &Logger) -> Result<(), SpecificExecutionError> {
    run(self, logger).map_err(|error| SpecificExecutionError {
      command: self,
      error,
    })
  }
}

fn run(command: &mut Command, logger: &Logger) -> Result<(), ExecutionError> {
  match logger.level {
    LogLevel::Debug | LogLevel::Info => {
      let status = command.status()?;
      if !status.success() {
        Err(status)?;
      }
    }
    LogLevel::Error => {
      let output = command.stdout(Stdio::piped()).output()?;
      if !output.status.success() {
        log!(logger, error, "{}", String::from_utf8_lossy(&output.stderr));
        Err(output.status)?;
      }
    }
  }
  Ok(())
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
      "Failed to execute command {:?}: {}",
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

#[cfg(test)]
mod test {
  use crate::command::{ExecutionError, LogRunnable, SpecificExecutionError};
  use crate::logger::Logger;
  use std::process::Command;

  #[test]
  fn test_unknown_command() {
    let mut command = Command::new("a_command_which_def_doesnt_exist");
    let Err(
      e @ SpecificExecutionError {
        error: ExecutionError::StartError(_),
        ..
      },
    ) = command.args(["foo", "bar"]).run(&Logger::default())
    else {
      panic!("command shouldn't exist");
    };
    println!("{e}");
  }

  #[test]
  fn test_error() {}
}
