//! Preferences, kept in `$XDG_CONFIG_HOME/argvus/viewer/config.toml`.
//!
//! The window writes them when the user changes one of them there.

use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE: &str = "argvus/viewer/config.toml";
/// Seconds each file stays on screen in a slideshow.
const SLIDESHOW_SECONDS: std::ops::RangeInclusive<u32> = 1..=60;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
  #[default]
  Name,
  Newest,
}

impl Sort {
  pub fn next(self) -> Self {
    match self {
      Self::Name => Self::Newest,
      Self::Newest => Self::Name,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
  pub thumbnails: bool,
  pub sort: Sort,
  pub slideshow_seconds: u32,
}

impl Default for Settings {
  fn default() -> Self {
    Self {
      thumbnails: true,
      sort: Sort::Name,
      slideshow_seconds: 5,
    }
  }
}

impl Settings {
  /// The saved preferences, or the defaults when there are none to read.
  pub fn load() -> Self {
    file_path().map_or_else(Self::default, |path| Self::read(&path))
  }

  pub fn save(&self) -> io::Result<()> {
    let path = file_path().ok_or_else(|| io::Error::other("HOME is not set"))?;
    self.write(&path)
  }

  /// Changes the time of the slideshow by `seconds`, within the limits.
  pub fn change_slideshow(&mut self, seconds: i32) {
    self.slideshow_seconds = self
      .slideshow_seconds
      .saturating_add_signed(seconds)
      .clamp(*SLIDESHOW_SECONDS.start(), *SLIDESHOW_SECONDS.end());
  }

  fn read(path: &Path) -> Self {
    let Ok(text) = fs::read_to_string(path) else {
      return Self::default();
    };
    let mut settings: Self = toml::from_str(&text).unwrap_or_else(|error| {
      log::warn!("{} is not valid: {error}", path.display());
      Self::default()
    });
    settings.change_slideshow(0);
    settings
  }

  fn write(&self, path: &Path) -> io::Result<()> {
    if let Some(folder) = path.parent() {
      fs::create_dir_all(folder)?;
    }
    // A reader never sees half a file.
    let temporary = path.with_extension("toml.new");
    fs::write(&temporary, toml::to_string(self).map_err(io::Error::other)?)?;
    fs::rename(temporary, path)
  }
}

fn file_path() -> Option<PathBuf> {
  let absolute = |name| {
    env::var_os(name)
      .map(PathBuf::from)
      .filter(|path| path.is_absolute())
  };
  absolute("XDG_CONFIG_HOME")
    .or_else(|| absolute("HOME").map(|home| home.join(".config")))
    .map(|folder| folder.join(FILE))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn preferences_survive_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("viewer/config.toml");
    let settings = Settings {
      thumbnails: false,
      sort: Sort::Newest,
      slideshow_seconds: 9,
    };
    settings.write(&path).unwrap();
    assert_eq!(Settings::read(&path), settings);
  }

  #[test]
  fn a_partial_or_broken_file_falls_back_to_the_defaults() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("config.toml");
    fs::write(&path, "slideshow_seconds = 0").unwrap();
    assert_eq!(Settings::read(&path).slideshow_seconds, 1);
    assert!(Settings::read(&path).thumbnails);
    fs::write(&path, "sort = 3").unwrap();
    assert_eq!(Settings::read(&path), Settings::default());
  }
}
