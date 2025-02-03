use crate::log;
use crate::logger::{LogLevel, Logger};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io;
use std::iter::once;
use std::process::{Command, ExitStatus, Output};

pub trait LogRunnable {
  fn run(&mut self, logger: &Logger) -> Result<(), SpecificExecutionError>;
  fn collect_output(&mut self) -> Result<Output, SpecificExecutionError>;
  //TODO collect_full_output
}

impl LogRunnable for Command {
  fn run(&mut self, logger: &Logger) -> Result<(), SpecificExecutionError> {
    run(self, logger).map_err(|error| SpecificExecutionError {
      command: self,
      error,
    })
  }

  fn collect_output(&mut self) -> Result<Output, SpecificExecutionError> {
    collect_output(self, None).map_err(|error| SpecificExecutionError {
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
      collect_output(command, Some(logger))?;
    }
  }
  Ok(())
}

fn collect_output(
  command: &mut Command,
  logger: Option<&Logger>,
) -> Result<Output, ExecutionError> {
  let output = command.output()?; //pipes stdout and stderr automatically
  if !output.status.success() {
    if let Some(logger) = logger {
      log!(logger, error, "{}", String::from_utf8_lossy(&output.stdout));
      log!(logger, error, "{}", String::from_utf8_lossy(&output.stderr));
    }
    Err(output.status)?;
  }
  Ok(output)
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
      "Failed to execute command '{}': {}",
      command_to_string(self.command),
      self.error
    )
  }
}

fn command_to_string(command: &Command) -> String {
  once(command.get_program().to_string_lossy())
    .chain(command.get_args().map(|arg| arg.to_string_lossy()))
    .collect::<Vec<_>>()
    .join(" ")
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
      ExecutionError::StartError(e) => write!(f, "Failed to start command: {}", e),
      ExecutionError::BadExitStatus(status) => {
        write!(f, "Command failed with {}", status)
      }
    }
  }
}

impl Error for ExecutionError {}

#[cfg(test)]
mod test {
  use crate::command::{ExecutionError, LogRunnable, SpecificExecutionError};
  use crate::logger::Logger;
  use std::path::PathBuf;
  use std::process::Command;

  #[test]
  fn test_unknown_command() {
    let mut command = Command::new("python7");
    let Err(
      e @ SpecificExecutionError {
        error: ExecutionError::StartError(_),
        ..
      },
    ) = command
      .args([PathBuf::from("test-ressources/python/exit_1.py")])
      .run(&Logger::default())
    else {
      panic!("command shouldn't exist");
    };
    assert_eq!(e.to_string(), "Failed to execute command 'python7': Failed to start command: No such file or directory (os error 2)");
  }

  #[test]
  fn test_error() {
    let mut command = Command::new("python3");
    let Err(
      e @ SpecificExecutionError {
        error: ExecutionError::BadExitStatus(_),
        ..
      },
    ) = command
      .arg("test-ressources/python/exit_1.py")
      .run(&Logger::default())
    else {
      panic!("command should return exit-code 1")
    };
    assert_eq!(e.to_string(), "Failed to execute command 'python3 test-ressources/python/exit_1.py': Command failed with exit status: 1");
  }
}
