use crate::environment::Environment;
use crate::shell_interface::{
  CommandOutput, CommandResult, ExitStatus, ShellCommand, ShellInterface, StartError,
};
use std::env::VarError;
use std::ffi::{OsStr, OsString};
use std::io::Error;
use std::path::PathBuf;

struct TestEnvironment {}

impl Environment for TestEnvironment {
  fn args_os(&self) -> Vec<OsString> {
    todo!()
  }

  fn var<K>(&self, key: K) -> Result<String, VarError>
  where
    K: AsRef<OsStr>,
  {
    todo!()
  }

  fn set_var<K, V>(&mut self, key: K, value: V)
  where
    K: AsRef<OsStr>,
    V: AsRef<OsStr>,
  {
    todo!()
  }

  fn get_home_directory(&self) -> Option<PathBuf> {
    todo!()
  }

  fn read_line(&mut self) -> Result<String, Error> {
    todo!()
  }
}

impl ShellInterface for TestEnvironment {
  fn run_command(&mut self, command: ShellCommand) -> CommandResult<ExitStatus, StartError> {
    todo!()
  }

  fn collect_command_output(
    &mut self,
    command: ShellCommand,
  ) -> CommandResult<CommandOutput, StartError> {
    todo!()
  }
}
