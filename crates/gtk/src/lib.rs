//! GTK 4 window of ARGVUS Viewer.
//!
//! The window is a regular application window themed with the shared ARGVUS
//! picker frame. Files are decoded outside its thread, so it answers while a
//! large image or page is read.

mod actions;
mod canvas;
mod document;
mod help;
mod information;
mod input;
mod pdf;
mod picture;
mod print;
mod prompt;
mod strip;
mod style;
mod viewing;
mod widgets;
mod window;

use argvus_viewer_core::APPLICATION_ID;
use argvus_viewer_core::texts::Texts;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

/// What the command line asks for.
#[derive(Debug, Clone, Default)]
pub struct Options {
  pub paths: Vec<PathBuf>,
  /// Page where a document opens, from 0.
  pub page: usize,
  pub full_screen: bool,
  pub slideshow: bool,
}

/// Turns arguments into paths. File managers may give `file://` addresses.
pub fn paths_from_arguments(arguments: &[OsString]) -> Vec<PathBuf> {
  arguments
    .iter()
    .map(|argument| {
      argument
        .to_str()
        .filter(|text| text.starts_with("file://"))
        .and_then(|address| gio::File::for_uri(address).path())
        .unwrap_or_else(|| PathBuf::from(argument))
    })
    .collect()
}

/// Opens the window and returns when it closes.
pub fn run(options: Options) -> ExitCode {
  // Each call opens its own window, as a file manager expects.
  let application = gtk::Application::builder()
    .application_id(APPLICATION_ID)
    .flags(gio::ApplicationFlags::NON_UNIQUE)
    .build();
  application.connect_activate(move |application| {
    let texts = Texts::load();
    if texts.is_right_to_left() {
      gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
    }
    let ui = window::Ui::build(application, texts);
    ui.present(&options);
    // The window owns the interface; the controllers only point at it.
    let keep = std::cell::RefCell::new(Some(ui.clone()));
    ui.window.connect_destroy(move |_| drop(keep.take()));
  });
  // The command line was parsed already; GTK must not read it again.
  if application.run_with_args::<&str>(&[]) == glib::ExitCode::SUCCESS {
    ExitCode::SUCCESS
  } else {
    ExitCode::FAILURE
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn addresses_of_files_become_paths() {
    let arguments = [
      OsString::from("file:///tmp/a%20b.png"),
      OsString::from("c d.pdf"),
    ];
    assert_eq!(
      paths_from_arguments(&arguments),
      [PathBuf::from("/tmp/a b.png"), PathBuf::from("c d.pdf")]
    );
  }
}
