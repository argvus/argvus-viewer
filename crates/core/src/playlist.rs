//! The files that "next" and "previous" go through.

use crate::kind::Kind;
use crate::settings::Sort;
use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// An ordered list of files with one of them open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Playlist {
  files: Vec<PathBuf>,
  current: usize,
  /// The folder the files come from, when they are all the files of a folder.
  folder: Option<PathBuf>,
}

impl Playlist {
  /// One file opens its whole folder at that file, a folder opens at its first
  /// file, and several files are shown in the order they were given.
  pub fn open(paths: &[PathBuf], sort: Sort) -> io::Result<Self> {
    match paths {
      [] => Ok(Self::default()),
      [path] => {
        let path = std::path::absolute(path)?;
        if fs::metadata(&path)?.is_dir() {
          return Ok(Self {
            files: read_folder(&path, sort)?,
            current: 0,
            folder: Some(path),
          });
        }
        let folder = path.parent().map(Path::to_path_buf);
        // A folder that cannot be listed still allows opening its file.
        let mut files = folder
          .as_deref()
          .and_then(|folder| read_folder(folder, sort).ok())
          .unwrap_or_default();
        if !files.contains(&path) {
          files.insert(0, path.clone());
        }
        let current = position(&files, &path);
        Ok(Self {
          files,
          current,
          folder,
        })
      }
      several => Ok(Self {
        files: several
          .iter()
          .map(std::path::absolute)
          .collect::<io::Result<_>>()?,
        current: 0,
        folder: None,
      }),
    }
  }

  pub fn files(&self) -> &[PathBuf] {
    &self.files
  }

  pub fn folder(&self) -> Option<&Path> {
    self.folder.as_deref()
  }

  pub fn position(&self) -> usize {
    self.current
  }

  pub fn current(&self) -> Option<&Path> {
    self.files.get(self.current).map(PathBuf::as_path)
  }

  /// The file `steps` away, going around the ends.
  pub fn neighbor(&self, steps: isize) -> Option<usize> {
    let count = isize::try_from(self.files.len()).ok()?;
    let current = isize::try_from(self.current).ok()?;
    usize::try_from((current + steps).checked_rem_euclid(count)?).ok()
  }

  /// Opens the file at `index`; tells whether another file is open now.
  pub fn select(&mut self, index: usize) -> bool {
    let has_changed = index < self.files.len() && index != self.current;
    if has_changed {
      self.current = index;
    }
    has_changed
  }

  /// Takes a deleted file out; the next one takes its place.
  pub fn remove(&mut self, path: &Path) {
    let Some(index) = self.files.iter().position(|file| file == path) else {
      return;
    };
    self.files.remove(index);
    if index < self.current || self.current == self.files.len() {
      self.current = self.current.saturating_sub(1);
    }
  }

  /// Reads the folder again, keeping the open file while it exists. Tells
  /// whether the list changed.
  pub fn refresh(&mut self, sort: Sort) -> bool {
    let Some(folder) = &self.folder else {
      return false;
    };
    let Ok(mut files) = read_folder(folder, sort) else {
      return false;
    };
    let open = self.current().map(Path::to_path_buf);
    let current = match open {
      Some(open) if files.contains(&open) => position(&files, &open),
      // A file with an unknown name was opened on purpose.
      Some(open) if open.exists() => {
        files.insert(0, open);
        0
      }
      _ => self.current.min(files.len().saturating_sub(1)),
    };
    let has_changed = files != self.files || current != self.current;
    self.files = files;
    self.current = current;
    has_changed
  }
}

fn position(files: &[PathBuf], path: &Path) -> usize {
  files.iter().position(|file| file == path).unwrap_or(0)
}

/// The files of `folder` that can be opened. Hidden files stay out.
fn read_folder(folder: &Path, sort: Sort) -> io::Result<Vec<PathBuf>> {
  let mut files: Vec<_> = fs::read_dir(folder)?
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .filter(|path| Kind::from_name(path).is_some() && !is_hidden(path) && path.is_file())
    .collect();
  files.sort_by(|a, b| natural_order(&name(a), &name(b)).then_with(|| a.cmp(b)));
  if sort == Sort::Newest {
    files.sort_by_cached_key(|path| std::cmp::Reverse(modified(path)));
  }
  Ok(files)
}

fn is_hidden(path: &Path) -> bool {
  name(path).starts_with('.')
}

fn name(path: &Path) -> String {
  path
    .file_name()
    .map(|name| name.to_string_lossy().to_lowercase())
    .unwrap_or_default()
}

fn modified(path: &Path) -> SystemTime {
  fs::metadata(path)
    .and_then(|metadata| metadata.modified())
    .unwrap_or(SystemTime::UNIX_EPOCH)
}

/// Compares names with their numbers as numbers: `page2` before `page10`.
fn natural_order(a: &str, b: &str) -> Ordering {
  let (mut a, mut b) = (a, b);
  loop {
    let (text_a, rest_a) = split_run(a);
    let (text_b, rest_b) = split_run(b);
    if text_a.is_empty() || text_b.is_empty() {
      return text_a.len().cmp(&text_b.len());
    }
    let order = if is_number(text_a) && is_number(text_b) {
      let (a, b) = (
        text_a.trim_start_matches('0'),
        text_b.trim_start_matches('0'),
      );
      a.len().cmp(&b.len()).then_with(|| a.cmp(b))
    } else {
      text_a.cmp(text_b)
    };
    if order.is_ne() {
      return order;
    }
    (a, b) = (rest_a, rest_b);
  }
}

fn is_number(run: &str) -> bool {
  run.starts_with(|first: char| first.is_ascii_digit())
}

/// The digits, or the text without digits, at the start of `text`.
fn split_run(text: &str) -> (&str, &str) {
  let is_digits = is_number(text);
  let end = text
    .find(|next: char| next.is_ascii_digit() != is_digits)
    .unwrap_or(text.len());
  text.split_at(end)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::time::Duration;

  fn folder(names: &[&str]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    for name in names {
      fs::write(folder.path().join(name), "").unwrap();
    }
    folder
  }

  fn names(playlist: &Playlist) -> Vec<String> {
    playlist.files().iter().map(|path| name(path)).collect()
  }

  #[test]
  fn one_file_opens_its_folder_in_natural_order() {
    let folder = folder(&["p10.png", "p2.png", "P1.jpg", "notes.txt", ".hidden.png"]);
    let playlist = Playlist::open(&[folder.path().join("p2.png")], Sort::Name).unwrap();
    assert_eq!(names(&playlist), ["p1.jpg", "p2.png", "p10.png"]);
    assert_eq!(playlist.position(), 1);
  }

  #[test]
  fn next_and_previous_go_around_the_ends() {
    let folder = folder(&["a.png", "b.png", "c.png"]);
    let mut playlist = Playlist::open(&[folder.path().to_path_buf()], Sort::Name).unwrap();
    assert_eq!(playlist.neighbor(-1), Some(2));
    assert!(playlist.select(2));
    assert_eq!(playlist.neighbor(1), Some(0));
    assert!(!playlist.select(9));
    assert_eq!(Playlist::default().neighbor(1), None);
  }

  #[test]
  fn several_files_keep_the_given_order() {
    let paths = [PathBuf::from("/x/b.png"), PathBuf::from("/y/a.png")];
    let playlist = Playlist::open(&paths, Sort::Name).unwrap();
    assert_eq!(playlist.files(), paths);
    assert_eq!(playlist.folder(), None);
  }

  #[test]
  fn a_file_without_a_known_name_is_still_opened() {
    let folder = folder(&["a.png", "scan"]);
    let playlist = Playlist::open(&[folder.path().join("scan")], Sort::Name).unwrap();
    assert_eq!(names(&playlist), ["scan", "a.png"]);
  }

  #[test]
  fn removing_the_last_file_steps_back() {
    let folder = folder(&["a.png", "b.png"]);
    let mut playlist = Playlist::open(&[folder.path().join("b.png")], Sort::Name).unwrap();
    playlist.remove(&folder.path().join("b.png"));
    assert_eq!(names(&playlist), ["a.png"]);
    assert_eq!(playlist.position(), 0);
    playlist.remove(&folder.path().join("a.png"));
    assert_eq!(playlist.current(), None);
  }

  #[test]
  fn refreshing_follows_the_open_file() {
    let folder = folder(&["b.png", "c.png"]);
    let mut playlist = Playlist::open(&[folder.path().join("c.png")], Sort::Name).unwrap();
    assert!(!playlist.refresh(Sort::Name));
    fs::write(folder.path().join("a.png"), "").unwrap();
    assert!(playlist.refresh(Sort::Name));
    assert_eq!(
      playlist.current(),
      Some(folder.path().join("c.png").as_path())
    );
    assert_eq!(playlist.position(), 2);
  }

  #[test]
  fn newest_files_come_first_when_asked() {
    let folder = folder(&["old.png", "new.png"]);
    let old = fs::File::options()
      .write(true)
      .open(folder.path().join("old.png"));
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    old.unwrap().set_modified(hour_ago).unwrap();
    let playlist = Playlist::open(&[folder.path().to_path_buf()], Sort::Newest).unwrap();
    assert_eq!(names(&playlist), ["new.png", "old.png"]);
  }

  #[test]
  fn numbers_compare_by_value() {
    assert_eq!(natural_order("a2b", "a10b"), Ordering::Less);
    assert_eq!(natural_order("a02", "a2"), Ordering::Equal);
    assert_eq!(natural_order("a", "a1"), Ordering::Less);
    assert_eq!(
      natural_order("99999999999999999999999", "1"),
      Ordering::Greater
    );
  }
}
