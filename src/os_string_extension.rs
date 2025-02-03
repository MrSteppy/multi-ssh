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

#[cfg(test)]
mod test {
  use crate::os_string_extension::OsStrExtension;
  use std::ffi::OsString;

  #[test]
  fn test_starts_with() {
    assert!(OsString::from("Hello world").starts_with("Hell"));
    assert!(!OsString::from("Hello world").starts_with("world"));
  }

  #[test]
  fn test_ends_with() {
    assert!(OsString::from("Hello world").ends_with("ld"));
    assert!(!OsString::from("Hello world").ends_with("Hello"));
  }

  #[test]
  fn test_split() {
    assert_eq!(vec![OsString::from("Hello"), OsString::from("world")], OsString::from("Hello world").split(b' '));
  }

  #[test]
  fn test_splitn() {
    assert_eq!(vec![OsString::from("a"), OsString::from("b"), OsString::from("c d")], OsString::from("a b c d").splitn(3, b' '));
  }

  #[test]
  fn test_split_once() {
    assert_eq!(Some((OsString::from("a").as_ref(), OsString::from("b c").as_ref())), OsString::from("a b c").split_once(b' '));
  }

  #[test]
  fn test_rsplitn() {
    assert_eq!(vec![OsString::from("a b"), OsString::from("c"), OsString::from("d")], OsString::from("a b c d").rsplitn(3, b' '));
  }

  #[test]
  fn test_rsplit_once() {
    assert_eq!(Some((OsString::from("a b").as_ref(), OsString::from("c").as_ref())), OsString::from("a b c").rsplit_once(b' '));
  }
}
