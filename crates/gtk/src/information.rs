//! The facts shown about the open file.

use crate::document::Document;
use argvus_viewer_core::viewport::Size;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::path::Path;

/// i18n keys of the names, with their values.
pub fn lines(path: &Path, document: &Document) -> Vec<(&'static str, String)> {
  let mut lines = vec![("info.name", crate::window::file_name(path))];
  if let Some(folder) = path.parent() {
    lines.push(("info.folder", folder.display().to_string()));
  }
  let file = gio::File::for_path(path).query_info(
    "standard::content-type,standard::size,time::modified",
    gio::FileQueryInfoFlags::NONE,
    gio::Cancellable::NONE,
  );
  if let Ok(file) = &file
    && let Some(kind) = file.content_type()
  {
    let description = gio::content_type_get_description(&kind);
    lines.push(("info.type", description.to_string()));
  }
  if let Some(pdf) = document.pdf() {
    let details = pdf.details().clone();
    lines.extend(details.title.map(|title| ("info.title", title)));
    lines.extend(details.author.map(|author| ("info.author", author)));
    lines.push(("info.pages", pdf.page_count().to_string()));
  } else {
    lines.push(("info.dimensions", dimensions(document.size(0))));
  }
  if let Ok(file) = &file {
    let size = u64::try_from(file.size()).unwrap_or_default();
    lines.push(("info.size", glib::format_size(size).to_string()));
    let modified = file
      .modification_date_time()
      .and_then(|time| time.to_local().ok())
      .and_then(|time| time.format("%x %X").ok());
    lines.extend(modified.map(|time| ("info.modified", time.to_string())));
  }
  lines
}

pub fn dimensions(size: Size) -> String {
  format!("{} × {}", size.width.round(), size.height.round())
}
