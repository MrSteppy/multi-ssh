use crate::server::Server;
use std::ffi::OsString;
use std::fmt::{Display, Formatter};
use std::path::PathBuf;

#[derive(Debug)]
pub struct ServerActions<'a> {
  pub server: &'a Server,
  pub actions: Vec<FileAction>
}

impl <'a> ServerActions<'a> {
  pub fn new(server: &'a Server) -> Self {
    Self {
      server,
      actions: vec![],
    }
  }
}

impl Display for ServerActions<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    write!(f, "{}: ", self.server.ssh_name)?;
    for action in &self.actions {
      write!(f, "\n{}", action)?;
    }
    Ok(())
  }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct FileAction {
  pub file: PathBuf,
  pub kind: Action,
}

impl Display for FileAction {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match &self.kind {
      Action::Add => write!(f, "+ adding {:?}", self.file),
      Action::Replace => write!(f, "~ replacing {:?}", self.file),
      Action::Delete => write!(f, "- deleting {:?}", self.file),
      Action::Rename { new_name } => write!(f, "* renaming {:?} -> {:?}", self.file, new_name),
    }
  }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Action {
  Add,
  Replace,
  Delete,
  Rename {
    new_name: OsString,
  }
}

