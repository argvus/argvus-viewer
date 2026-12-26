//! The open file, whatever its kind.

use crate::pdf::Pdf;
use crate::picture::{Picture, Vector};
use argvus_viewer_core::kind::Kind;
use argvus_viewer_core::viewport::Size;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::path::PathBuf;

/// Largest side of a page or drawing, in pixels: beyond it, a larger zoom
/// stretches what is drawn instead of taking gigabytes of memory.
const LARGEST_SIDE: f64 = 8192.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
  /// The document asks for a password, or the given one is wrong.
  Locked,
  /// The reason given by the loader, which may be empty.
  Failed(String),
}

impl From<glib::Error> for OpenError {
  fn from(error: glib::Error) -> Self {
    Self::Failed(error.message().to_owned())
  }
}

/// A page or drawing painted at `scale`.
pub struct Rendered {
  pub texture: gdk::Texture,
  pub scale: f64,
}

pub enum Document {
  Picture(Picture),
  Vector(Vector),
  Pdf(Pdf),
}

impl Document {
  pub async fn open(path: PathBuf, password: Option<String>) -> Result<Self, OpenError> {
    match Kind::of_file(&path) {
      Kind::Image => Picture::open(path).await.map(Self::Picture),
      Kind::Vector => Vector::open(path).await.map(Self::Vector),
      Kind::Pdf => Pdf::open(path, password).await.map(Self::Pdf),
    }
  }

  pub fn page_count(&self) -> usize {
    match self {
      Self::Pdf(pdf) => pdf.page_count(),
      _ => 1,
    }
  }

  /// Size of a page when shown in its real size.
  pub fn size(&self, page: usize) -> Size {
    match self {
      Self::Picture(picture) => Size::new(
        f64::from(picture.texture.width()),
        f64::from(picture.texture.height()),
      ),
      Self::Vector(vector) => vector.size,
      Self::Pdf(pdf) => pdf.size(page),
    }
  }

  /// Whether it is painted again for each zoom, and so stays sharp.
  pub fn is_scalable(&self) -> bool {
    !matches!(self, Self::Picture(_))
  }

  pub fn has_alpha(&self) -> bool {
    match self {
      Self::Picture(picture) => picture.has_alpha,
      Self::Vector(_) => true,
      Self::Pdf(_) => false,
    }
  }

  pub fn pdf(&self) -> Option<&Pdf> {
    match self {
      Self::Pdf(pdf) => Some(pdf),
      _ => None,
    }
  }

  pub async fn render(&self, page: usize, scale: f64) -> Option<Rendered> {
    match self {
      Self::Picture(picture) => Some(Rendered {
        texture: picture.texture.clone(),
        scale: 1.0,
      }),
      Self::Vector(vector) => vector.render(scale).await,
      Self::Pdf(pdf) => pdf.render(page, scale).await,
    }
  }
}

/// `scale`, reduced when the result would be too large.
pub fn fitting_scale(size: Size, scale: f64) -> f64 {
  let side = size.width.max(size.height).max(1.0);
  scale.min(LARGEST_SIDE / side)
}
