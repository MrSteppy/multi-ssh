use std::ffi::OsStr;

pub trait OsStrExtension {
  fn starts_with<S>(&self, prefix: S) -> bool
  where
    S: AsRef<OsStr>;
  fn ends_with<S>(&self, suffix: S) -> bool
  where
    S: AsRef<OsStr>;
  fn split(&self, separator: u8) -> Vec<&OsStr>;
  fn splitn(&self, n: usize, separator: u8) -> Vec<&OsStr>;
  fn split_once(&self, separator: u8) -> Option<(&OsStr, &OsStr)>;
  fn rsplitn(&self, n: usize, separator: u8) -> Vec<&OsStr>;
  fn rsplit_once(&self, separator: u8) -> Option<(&OsStr, &OsStr)>;
}

impl<T> OsStrExtension for T
where
  T: AsRef<OsStr>,
{
  fn starts_with<S>(&self, prefix: S) -> bool
  where
    S: AsRef<OsStr>,
  {
    self
      .as_ref()
      .as_encoded_bytes()
      .starts_with(prefix.as_ref().as_encoded_bytes())
  }

  fn ends_with<S>(&self, suffix: S) -> bool
  where
    S: AsRef<OsStr>,
  {
    self
      .as_ref()
      .as_encoded_bytes()
      .ends_with(suffix.as_ref().as_encoded_bytes())
  }

  fn split(&self, separator: u8) -> Vec<&OsStr> {
    self
      .as_ref()
      .as_encoded_bytes()
      .split(|&b| b == separator)
      .map(|bytes| unsafe { OsStr::from_encoded_bytes_unchecked(bytes) })
      .collect()
  }

  fn splitn(&self, n: usize, separator: u8) -> Vec<&OsStr> {
    self
      .as_ref()
      .as_encoded_bytes()
      .splitn(n, |&b| b == separator)
      .map(|bytes| unsafe { OsStr::from_encoded_bytes_unchecked(bytes) })
      .collect()
  }

  fn split_once(&self, separator: u8) -> Option<(&OsStr, &OsStr)> {
    let mut iter = self.splitn(2, separator).into_iter();
    Some((iter.next()?, iter.next()?))
  }

  fn rsplitn(&self, n: usize, separator: u8) -> Vec<&OsStr> {
    self
      .as_ref()
      .as_encoded_bytes()
      .rsplitn(n, |&b| b == separator)
      .map(|bytes| unsafe { OsStr::from_encoded_bytes_unchecked(bytes) })
      .collect::<Vec<_>>()
      .into_iter()
      .rev()
      .collect()
  }

  fn rsplit_once(&self, separator: u8) -> Option<(&OsStr, &OsStr)> {
    let mut iter = self.rsplitn(2, separator).into_iter();
    Some((iter.next()?, iter.next()?))
  }
}

//TODO unit test!