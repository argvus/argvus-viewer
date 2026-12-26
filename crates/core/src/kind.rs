//! Which files ARGVUS Viewer opens.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Extensions the image loaders of the system know, in lower case.
const IMAGE_EXTENSIONS: &[&str] = &[
  "apng", "avif", "bmp", "dds", "exr", "gif", "heic", "heif", "ico", "jfif", "jpe", "jpeg", "jpg",
  "jxl", "pbm", "pgm", "png", "pnm", "ppm", "qoi", "svg", "svgz", "tga", "tif", "tiff", "webp",
  "xbm", "xpm",
];
const PDF_EXTENSION: &str = "pdf";
const PDF_SIGNATURE: &[u8] = b"%PDF-";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
  Image,
  /// An image without pixels, drawn again at each zoom.
  Vector,
  Pdf,
}

impl Kind {
  /// The kind the name of a file announces; `None` for other files.
  pub fn from_name(path: &Path) -> Option<Self> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
      PDF_EXTENSION => Some(Self::Pdf),
      "svg" | "svgz" => Some(Self::Vector),
      other => IMAGE_EXTENSIONS.contains(&other).then_some(Self::Image),
    }
  }

  /// The kind of a file the user asked for. The content decides about PDF, and
  /// an unknown name is tried as an image.
  pub fn of_file(path: &Path) -> Self {
    let mut start = [0; PDF_SIGNATURE.len()];
    let is_pdf = File::open(path)
      .and_then(|mut file| file.read_exact(&mut start))
      .is_ok()
      && start == PDF_SIGNATURE;
    if is_pdf {
      return Self::Pdf;
    }
    Self::from_name(path).unwrap_or(Self::Image)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_extension_decides_whatever_its_case() {
    assert_eq!(Kind::from_name(Path::new("a.JPG")), Some(Kind::Image));
    assert_eq!(Kind::from_name(Path::new("a.svg")), Some(Kind::Vector));
    assert_eq!(Kind::from_name(Path::new("a.Pdf")), Some(Kind::Pdf));
    assert_eq!(Kind::from_name(Path::new("notes.txt")), None);
    assert_eq!(Kind::from_name(Path::new("png")), None);
  }

  #[test]
  fn a_pdf_is_recognized_by_its_content() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("invoice");
    std::fs::write(&path, "%PDF-1.7\n").unwrap();
    assert_eq!(Kind::of_file(&path), Kind::Pdf);
    std::fs::write(&path, "GIF").unwrap();
    assert_eq!(Kind::of_file(&path), Kind::Image);
  }
}
