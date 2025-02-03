use crate::os_string_extension::OsStrExtension;
use crate::osf;
use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::fmt::{Display, Formatter};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct FileNameInfo {
  pub name: OsString,
  pub version: Option<OsString>,
  pub extension: Option<OsString>,
}

impl FileNameInfo {
  pub fn to_full_file_name(&self) -> OsString {
    (osf!(&self.name)
      + self
        .version
        .as_ref()
        .map(|v| osf!("-") + v)
        .unwrap_or_default()
      + self
        .extension
        .as_ref()
        .map(|extension| osf!(".") + extension)
        .unwrap_or_default())
    .build()
  }
}

impl TryFrom<PathBuf> for FileNameInfo {
  type Error = FileInfoError;

  fn try_from(file: PathBuf) -> Result<Self, Self::Error> {
    let file_name = file.file_name().ok_or(FileInfoError::NotAFile)?;

    let (file_name_without_extension, extension) =
      match file_name.rsplit_once(b'.').filter(|(_, ending)| {
        //there are usually no file extensions which are just a number, but rather versions
        // -> don't use split if ending is number
        match ending.to_str() {
          Some(ending) if ending.parse::<u32>().is_ok() => false,
          _ => true,
        }
      }) {
        Some((name, ending)) => (name, Some(ending.to_os_string())),
        None => (file_name, None),
      };

    let (name, version) = match file_name_without_extension.split_once(b'-') {
      Some((name, version)) => (name, Some(version.to_os_string())),
      None => (file_name_without_extension, None),
    };

    Ok(Self {
      name: name.to_os_string(),
      version,
      extension,
    })
  }
}

impl Display for FileNameInfo {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    write!(
      f,
      "{}",
      self.to_full_file_name().to_string_lossy()
    )
  }
}

#[derive(Debug)]
pub enum FileInfoError {
  NotAFile,
  InvalidCharactersInFileName,
}

impl Display for FileInfoError {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      FileInfoError::NotAFile => write!(f, "Path doesn't point to a file"),
      FileInfoError::InvalidCharactersInFileName => write!(f, "Invalid characters in file name"),
    }
  }
}

impl Error for FileInfoError {}

#[derive(Debug, Clone)]
pub struct FileMatcher {
  name: OsString,
  extension: Option<OsString>,
}

impl FileMatcher {
  pub fn from<S>(name: S) -> Self
  where
    S: AsRef<OsStr>,
  {
    Self {
      name: name.as_ref().to_owned(),
      extension: None,
    }
  }

  pub fn and_extension<S>(self, extension: S) -> Self
  where
    S: AsRef<OsStr>,
  {
    Self {
      extension: Some(extension.as_ref().to_owned()),
      ..self
    }
  }

  pub fn matches<S>(&self, file_name: S) -> bool
  where
    S: AsRef<OsStr>,
  {
    let file_name = file_name.as_ref();
    file_name.as_bytes().starts_with(self.name.as_bytes())
      && self
        .extension
        .as_ref()
        .is_none_or(|extension| file_name.as_bytes().ends_with(extension.as_bytes()))
  }
}

#[cfg(test)]
mod test_file_name_info {
  use crate::file::FileNameInfo;
  use std::path::PathBuf;

  #[test]
  fn test_from_plugin() {
    assert_eq!(
      FileNameInfo {
        name: "TestPlugin".into(),
        version: Some("1.0.0".into()),
        extension: Some("jar".into()),
      },
      FileNameInfo::try_from(PathBuf::from("test-ressources/files/TestPlugin-1.0.0.jar"))
        .expect("valid file")
    );
  }

  #[test]
  fn test_from_unversioned() {
    assert_eq!(
      FileNameInfo {
        name: "unversioned".into(),
        version: None,
        extension: Some("jar".into()),
      },
      FileNameInfo::try_from(PathBuf::from("test-ressources/files/unversioned.jar"))
        .expect("valid file")
    );
  }

  #[test]
  fn test_from_versioned_bin() {
    assert_eq!(
      FileNameInfo {
        name: "bin".into(),
        version: Some("7.3".into()),
        extension: None,
      },
      FileNameInfo::try_from(PathBuf::from("test-ressources/files/bin-7.3")).expect("valid file")
    );
  }

  #[test]
  fn test_from_unversioned_bin() {
    assert_eq!(
      FileNameInfo {
        name: "test".into(),
        version: None,
        extension: None,
      },
      FileNameInfo::try_from(PathBuf::from("test-ressources/files/test")).expect("valid file")
    );
  }
}

#[cfg(test)]
mod test_file_matcher {
  use crate::file::FileMatcher;

  #[test]
  fn test_match_with_extension() {
    let matcher = FileMatcher::from("test").and_extension(".jar");
    assert!(matcher.matches("test.jar"));
    assert!(matcher.matches("test-1.3.0.jar"));
    assert!(!matcher.matches("test"));
  }

  #[test]
  fn test_match_without_extension() {
    let matcher = FileMatcher::from("test");
    assert!(matcher.matches("test.jar"));
    assert!(matcher.matches("test-1.3.0.jar"));
    assert!(matcher.matches("test"));
  }
}
