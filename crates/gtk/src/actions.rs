//! Everything the window can do, with its keys and texts.
//!
//! The keyboard, the toolbar and the help page all read this table, so a
//! shortcut and what is shown about it cannot differ.

use gtk::gdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
  OpenFile,
  OpenFolder,
  Reload,
  NextFile,
  PreviousFile,
  NextPage,
  PreviousPage,
  First,
  Last,
  GoTo,
  Find,
  Forward,
  Backward,
  Left,
  Right,
  Up,
  Down,
  ZoomIn,
  ZoomOut,
  Fit,
  FitWidth,
  ActualSize,
  RotateRight,
  RotateLeft,
  MirrorHorizontal,
  MirrorVertical,
  FullScreen,
  Slideshow,
  SlideshowSlower,
  SlideshowFaster,
  Animation,
  Thumbnails,
  Information,
  Sort,
  Copy,
  CopyPath,
  Print,
  OpenWith,
  Trash,
  Help,
  Close,
}

pub struct Shortcut {
  pub action: Action,
  /// i18n key of its name.
  pub label: &'static str,
  /// In the syntax of `gtk::accelerator_parse`; the first one is shown.
  pub keys: &'static [&'static str],
}

const fn shortcut(action: Action, label: &'static str, keys: &'static [&'static str]) -> Shortcut {
  Shortcut {
    action,
    label,
    keys,
  }
}

/// In the order of the help page.
pub const SHORTCUTS: &[Shortcut] = &[
  shortcut(Action::Right, "action.right", &["Right", "l"]),
  shortcut(Action::Left, "action.left", &["Left", "h"]),
  shortcut(Action::Down, "action.down", &["Down", "j"]),
  shortcut(Action::Up, "action.up", &["Up", "k"]),
  shortcut(Action::NextFile, "action.next_file", &["n"]),
  shortcut(Action::PreviousFile, "action.previous_file", &["p"]),
  shortcut(Action::NextPage, "action.next_page", &["Page_Down"]),
  shortcut(Action::PreviousPage, "action.previous_page", &["Page_Up"]),
  shortcut(Action::Forward, "action.forward", &["space"]),
  shortcut(
    Action::Backward,
    "action.backward",
    &["BackSpace", "<Shift>space"],
  ),
  shortcut(Action::First, "action.first", &["Home"]),
  shortcut(Action::Last, "action.last", &["End"]),
  shortcut(Action::GoTo, "action.go_to", &["g", "<Control>g"]),
  shortcut(Action::Find, "action.find", &["<Control>f", "slash"]),
  shortcut(
    Action::ZoomIn,
    "action.zoom_in",
    &["plus", "equal", "<Control>plus", "<Control>equal"],
  ),
  shortcut(
    Action::ZoomOut,
    "action.zoom_out",
    &["minus", "<Control>minus"],
  ),
  shortcut(Action::Fit, "action.fit", &["0", "<Control>0"]),
  shortcut(Action::ActualSize, "action.actual_size", &["1"]),
  shortcut(Action::FitWidth, "action.fit_width", &["w"]),
  shortcut(Action::RotateRight, "action.rotate_right", &["r"]),
  shortcut(Action::RotateLeft, "action.rotate_left", &["<Shift>r"]),
  shortcut(Action::MirrorHorizontal, "action.mirror_horizontal", &["m"]),
  shortcut(
    Action::MirrorVertical,
    "action.mirror_vertical",
    &["<Shift>m"],
  ),
  shortcut(Action::FullScreen, "action.full_screen", &["f", "F11"]),
  shortcut(Action::Slideshow, "action.slideshow", &["s", "F5"]),
  shortcut(
    Action::SlideshowFaster,
    "action.slideshow_faster",
    &["bracketleft"],
  ),
  shortcut(
    Action::SlideshowSlower,
    "action.slideshow_slower",
    &["bracketright"],
  ),
  shortcut(Action::Animation, "action.animation", &["a"]),
  shortcut(Action::Thumbnails, "action.thumbnails", &["t"]),
  shortcut(Action::Information, "action.information", &["i"]),
  shortcut(Action::Sort, "action.sort", &["o"]),
  shortcut(Action::OpenFile, "action.open_file", &["<Control>o"]),
  shortcut(
    Action::OpenFolder,
    "action.open_folder",
    &["<Control><Shift>o"],
  ),
  shortcut(Action::OpenWith, "action.open_with", &["e"]),
  shortcut(Action::Reload, "action.reload", &["<Control>r"]),
  shortcut(Action::Copy, "action.copy", &["<Control>c"]),
  shortcut(Action::CopyPath, "action.copy_path", &["<Control><Shift>c"]),
  shortcut(Action::Print, "action.print", &["<Control>p"]),
  shortcut(Action::Trash, "action.trash", &["Delete"]),
  shortcut(Action::Help, "action.help", &["question", "F1"]),
  shortcut(Action::Close, "action.close", &["q", "<Control>q"]),
];

impl Action {
  pub fn shortcut(self) -> Option<&'static Shortcut> {
    SHORTCUTS.iter().find(|shortcut| shortcut.action == self)
  }
}

impl Shortcut {
  /// The first key as the user reads it, such as `Ctrl+O` or `→`.
  pub fn key_label(&self) -> String {
    let arrow = match self.action {
      Action::Right => "→",
      Action::Left => "←",
      Action::Down => "↓",
      Action::Up => "↑",
      _ => "",
    };
    if !arrow.is_empty() {
      return arrow.to_owned();
    }
    self
      .keys
      .first()
      .and_then(|keys| gtk::accelerator_parse(*keys))
      .map(|(key, modifiers)| gtk::accelerator_get_label(key, modifiers).to_string())
      .unwrap_or_default()
  }
}

/// The parsed keys of the table.
pub struct Keymap(Vec<(gdk::Key, gdk::ModifierType, Action)>);

impl Keymap {
  /// Needs GTK to be initialized.
  pub fn new() -> Self {
    let parse = |shortcut: &'static Shortcut| {
      shortcut.keys.iter().filter_map(|keys| {
        let (key, modifiers) = gtk::accelerator_parse(*keys)?;
        Some((key, modifiers, shortcut.action))
      })
    };
    Self(SHORTCUTS.iter().flat_map(parse).collect())
  }

  pub fn action(&self, key: gdk::Key, state: gdk::ModifierType) -> Option<Action> {
    let key = main_keyboard(key).to_lower();
    let used = gdk::ModifierType::SHIFT_MASK
      | gdk::ModifierType::CONTROL_MASK
      | gdk::ModifierType::ALT_MASK
      | gdk::ModifierType::SUPER_MASK;
    let state = state & used;
    let find = |state| {
      self
        .0
        .iter()
        .find(|(known, modifiers, _)| *known == key && *modifiers == state)
        .map(|(_, _, action)| *action)
    };
    // Shift may only be how the keyboard types a symbol, as in `?`.
    let is_letter = key.to_unicode().is_some_and(char::is_alphabetic);
    find(state).or_else(|| {
      (!is_letter)
        .then(|| find(state - gdk::ModifierType::SHIFT_MASK))
        .flatten()
    })
  }
}

/// The numeric keypad does what the main keys do.
fn main_keyboard(key: gdk::Key) -> gdk::Key {
  match key {
    gdk::Key::KP_Add => gdk::Key::plus,
    gdk::Key::KP_Subtract => gdk::Key::minus,
    gdk::Key::KP_0 => gdk::Key::_0,
    gdk::Key::KP_1 => gdk::Key::_1,
    gdk::Key::KP_Left => gdk::Key::Left,
    gdk::Key::KP_Right => gdk::Key::Right,
    gdk::Key::KP_Up => gdk::Key::Up,
    gdk::Key::KP_Down => gdk::Key::Down,
    gdk::Key::KP_Page_Up => gdk::Key::Page_Up,
    gdk::Key::KP_Page_Down => gdk::Key::Page_Down,
    gdk::Key::KP_Home => gdk::Key::Home,
    gdk::Key::KP_End => gdk::Key::End,
    gdk::Key::KP_Delete => gdk::Key::Delete,
    other => other,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_shortcut_is_listed_once() {
    let mut keys: Vec<_> = SHORTCUTS
      .iter()
      .flat_map(|shortcut| shortcut.keys)
      .collect();
    let count = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), count, "two actions share a key");
    assert!(SHORTCUTS.iter().all(|shortcut| !shortcut.keys.is_empty()));
  }
}
