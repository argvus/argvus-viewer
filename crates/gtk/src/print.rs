//! Printing, with the print dialog of the system.

use crate::pdf;
use gtk::gdk_pixbuf::{Pixbuf, PixbufRotation};
use gtk::prelude::*;
use gtk::{cairo, gdk, glib};
use std::path::Path;

/// What is printed. A document is opened again, because Poppler objects cannot
/// leave the thread that draws the window's pages.
enum Source {
  Pdf(poppler::Document),
  Image(Pixbuf),
}

impl Source {
  fn page_count(&self) -> i32 {
    match self {
      Self::Pdf(document) => document.n_pages(),
      Self::Image(_) => 1,
    }
  }

  /// Draws a page as large as `width` by `height` allows, centered.
  fn draw(&self, page: i32, context: &cairo::Context, width: f64, height: f64) {
    let fit = |page_width: f64, page_height: f64| {
      let scale = (width / page_width).min(height / page_height);
      context.translate(
        (width - page_width * scale) / 2.0,
        (height - page_height * scale) / 2.0,
      );
      context.scale(scale, scale);
    };
    match self {
      Self::Pdf(document) => {
        if let Some(page) = document.page(page) {
          let (page_width, page_height) = page.size();
          fit(page_width, page_height);
          page.render_for_printing(context);
        }
      }
      Self::Image(image) => {
        fit(f64::from(image.width()), f64::from(image.height()));
        context.set_source_pixbuf(image, 0.0, 0.0);
        if let Err(error) = context.paint() {
          log::error!("cannot print the image: {error}");
        }
      }
    }
  }
}

/// Prints a PDF, whose password is known when it needs one. `page` is the one
/// on screen.
pub fn document(
  window: &gtk::ApplicationWindow,
  path: &Path,
  password: Option<&str>,
  page: usize,
) -> Result<(), glib::Error> {
  match pdf::load(path, password) {
    Ok(document) => run(window, path, Source::Pdf(document), page),
    Err(error) => Err(glib::Error::new(
      gtk::PrintError::General,
      &format!("{error:?}"),
    )),
  }
}

/// Prints an image turned as it is on screen.
pub fn image(
  window: &gtk::ApplicationWindow,
  path: &Path,
  texture: &gdk::Texture,
  quarter_turns: u8,
) -> Result<(), glib::Error> {
  let turn = match quarter_turns {
    1 => PixbufRotation::Clockwise,
    2 => PixbufRotation::Upsidedown,
    3 => PixbufRotation::Counterclockwise,
    _ => PixbufRotation::None,
  };
  let image = Pixbuf::from_read(std::io::Cursor::new(texture.save_to_png_bytes().to_vec()))?;
  let image = image.rotate_simple(turn).unwrap_or(image);
  run(window, path, Source::Image(image), 0)
}

fn run(
  window: &gtk::ApplicationWindow,
  path: &Path,
  source: Source,
  page: usize,
) -> Result<(), glib::Error> {
  let operation = gtk::PrintOperation::new();
  operation.set_n_pages(source.page_count());
  operation.set_current_page(i32::try_from(page).unwrap_or_default());
  if let Some(name) = path.file_name() {
    operation.set_job_name(&name.to_string_lossy());
  }
  operation.connect_draw_page(move |_, context, page| {
    source.draw(
      page,
      &context.cairo_context(),
      context.width(),
      context.height(),
    );
  });
  operation
    .run(gtk::PrintOperationAction::PrintDialog, Some(window))
    .map(|_| ())
}
