//! PDF documents, through Poppler.
//!
//! Poppler objects belong to one thread, so each open document lives in a
//! thread of its own and the window sends it work.

use crate::document::{OpenError, Rendered, fitting_scale};
use argvus_viewer_core::viewport::Size;
use gtk::prelude::*;
use gtk::{cairo, gdk, gio, glib};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;

/// Pixels per point when a page is shown in its real size.
const PIXELS_PER_POINT: f64 = 96.0 / 72.0;

type Job = Box<dyn FnOnce(&poppler::Document) + Send>;

/// A place of the page, in fractions of its width and height from its top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
  pub x: f64,
  pub y: f64,
  pub width: f64,
  pub height: f64,
}

/// What the document says about itself.
#[derive(Debug, Clone, Default)]
pub struct Details {
  pub title: Option<String>,
  pub author: Option<String>,
}

pub struct Pdf {
  jobs: mpsc::Sender<Job>,
  sizes: Vec<Size>,
  details: Details,
  /// Number of the last page or search asked for; older ones are dropped.
  latest_page: Arc<AtomicU64>,
  latest_search: Arc<AtomicU64>,
}

impl Pdf {
  pub async fn open(path: PathBuf, password: Option<String>) -> Result<Self, OpenError> {
    let (jobs, queue) = mpsc::channel::<Job>();
    let (opened, result) = async_channel::bounded(1);
    std::thread::spawn(move || {
      let document = match load(&path, password.as_deref()) {
        Ok(document) => document,
        Err(error) => {
          let _ = opened.send_blocking(Err(error));
          return;
        }
      };
      let sizes = (0..document.n_pages())
        .filter_map(|index| document.page(index))
        .map(|page| {
          let (width, height) = page.size();
          Size::new(width * PIXELS_PER_POINT, height * PIXELS_PER_POINT)
        })
        .collect();
      let known = |text: Option<glib::GString>| {
        text
          .map(|text| text.trim().to_owned())
          .filter(|text| !text.is_empty())
      };
      let details = Details {
        title: known(document.title()),
        author: known(document.author()),
      };
      let _ = opened.send_blocking(Ok((sizes, details)));
      // Ends when the window drops the document.
      for job in queue {
        job(&document);
      }
    });
    let (sizes, details): (Vec<Size>, Details) = result
      .recv()
      .await
      .unwrap_or_else(|_| Err(OpenError::Failed(String::new())))?;
    if sizes.is_empty() {
      return Err(OpenError::Failed(String::new()));
    }
    Ok(Self {
      jobs,
      sizes,
      details,
      latest_page: Arc::default(),
      latest_search: Arc::default(),
    })
  }

  pub fn page_count(&self) -> usize {
    self.sizes.len()
  }

  pub fn size(&self, page: usize) -> Size {
    self.sizes.get(page).copied().unwrap_or_default()
  }

  pub fn details(&self) -> &Details {
    &self.details
  }

  /// Draws a page. `None` when another page was asked for in the meantime.
  pub async fn render(&self, page: usize, scale: f64) -> Option<Rendered> {
    let size = self.size(page);
    let latest = Arc::clone(&self.latest_page);
    let number = latest.fetch_add(1, Ordering::Relaxed) + 1;
    self
      .run(move |document| {
        if latest.load(Ordering::Relaxed) != number {
          return None;
        }
        draw(document, page, size, scale)
      })
      .await
      .flatten()
  }

  /// Draws a small page that is not dropped by the next one.
  pub async fn thumbnail(&self, page: usize, side: f64) -> Option<gdk::Texture> {
    let size = self.size(page);
    let scale = side / size.width.max(size.height);
    let drawn = self
      .run(move |document| draw(document, page, size, scale))
      .await;
    drawn.flatten().map(|page| page.texture)
  }

  pub async fn text(&self, page: usize) -> Option<String> {
    let text = self
      .run(move |document| Some(document.page(index(page)?)?.text()?.to_string()))
      .await;
    text.flatten()
  }

  /// The first page with `text`, looking from `start` in the direction of
  /// `step` and going around the document, with the places where it is.
  pub async fn find(&self, text: String, start: usize, step: isize) -> Option<(usize, Vec<Mark>)> {
    let count = isize::try_from(self.page_count()).ok()?;
    let start = isize::try_from(start).ok()?;
    let latest = Arc::clone(&self.latest_search);
    let number = latest.fetch_add(1, Ordering::Relaxed) + 1;
    let found = self
      .run(move |document| {
        (0..count)
          .take_while(|_| latest.load(Ordering::Relaxed) == number)
          .filter_map(|walked| usize::try_from((start + walked * step).rem_euclid(count)).ok())
          .find_map(|page| {
            let marks = marks(&document.page(index(page)?)?, &text);
            (!marks.is_empty()).then_some((page, marks))
          })
      })
      .await;
    found.flatten()
  }

  /// Runs `task` in the thread of the document.
  async fn run<T: Send + 'static>(
    &self,
    task: impl FnOnce(&poppler::Document) -> T + Send + 'static,
  ) -> Option<T> {
    let (reply, result) = async_channel::bounded(1);
    let job = move |document: &poppler::Document| {
      let _ = reply.send_blocking(task(document));
    };
    self.jobs.send(Box::new(job)).ok()?;
    result.recv().await.ok()
  }
}

/// Opens a document in the calling thread.
pub fn load(path: &Path, password: Option<&str>) -> Result<poppler::Document, OpenError> {
  let uri = gio::File::for_path(path).uri();
  poppler::Document::from_file(&uri, password).map_err(|error| {
    if error.matches(poppler::Error::Encrypted) {
      OpenError::Locked
    } else {
      OpenError::Failed(error.message().to_owned())
    }
  })
}

/// The first page of a file, for the strip of files.
pub fn first_page(path: &Path, side: f64) -> Option<gdk::Texture> {
  let document = load(path, None).ok()?;
  let (width, height) = document.page(0)?.size();
  let size = Size::new(width * PIXELS_PER_POINT, height * PIXELS_PER_POINT);
  draw(&document, 0, size, side / size.width.max(size.height)).map(|page| page.texture)
}

fn index(page: usize) -> Option<i32> {
  i32::try_from(page).ok()
}

fn draw(document: &poppler::Document, page: usize, size: Size, scale: f64) -> Option<Rendered> {
  let page = document.page(index(page)?)?;
  let scale = fitting_scale(size, scale);
  let (width, height) = (
    (size.width * scale).ceil().max(1.0) as i32,
    (size.height * scale).ceil().max(1.0) as i32,
  );
  let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, width, height).ok()?;
  {
    let context = cairo::Context::new(&surface).ok()?;
    context.set_source_rgb(1.0, 1.0, 1.0);
    context.paint().ok()?;
    context.scale(scale * PIXELS_PER_POINT, scale * PIXELS_PER_POINT);
    page.render(&context);
  }
  let stride = usize::try_from(surface.stride()).ok()?;
  let pixels = glib::Bytes::from(&*surface.data().ok()?);
  let texture = gdk::MemoryTexture::new(
    width,
    height,
    gdk::MemoryFormat::B8g8r8a8Premultiplied,
    &pixels,
    stride,
  );
  Some(Rendered {
    texture: texture.upcast(),
    scale,
  })
}

fn marks(page: &poppler::Page, text: &str) -> Vec<Mark> {
  let (width, height) = page.size();
  let places = page.find_text(text);
  places
    .iter()
    // PDF measures from the bottom of the page.
    .map(|place| Mark {
      x: place.x1() / width,
      y: 1.0 - place.y2() / height,
      width: (place.x2() - place.x1()) / width,
      height: (place.y2() - place.y1()) / height,
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  /// Two pages, the second one with a text at a known place.
  fn sample() -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("sample.pdf");
    let text = "BT /F 20 Tf 100 300 Td (needle) Tj ET";
    let page = |contents: &str| {
      format!(
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 400] {contents} \
         /Resources << /Font << /F << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> >> >>"
      )
    };
    let objects = [
      "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
      "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>".to_owned(),
      page(""),
      page("/Contents 5 0 R"),
      format!("<< /Length {} >>\nstream\n{text}\nendstream", text.len()),
    ];
    let mut file = "%PDF-1.4\n".to_owned();
    let mut table = "0000000000 65535 f \n".to_owned();
    for (index, object) in objects.iter().enumerate() {
      table += &format!("{:010} 00000 n \n", file.len());
      file += &format!("{} 0 obj\n{object}\nendobj\n", index + 1);
    }
    let start = file.len();
    file +=
      &format!("xref\n0 6\n{table}trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n");
    std::fs::write(&path, file).unwrap();
    (folder, path)
  }

  fn wait<T>(task: impl Future<Output = T>) -> T {
    glib::MainContext::new().block_on(task)
  }

  #[test]
  fn pages_are_drawn_at_the_asked_scale() {
    let (_folder, path) = sample();
    let pdf = wait(Pdf::open(path, None)).ok().unwrap();
    assert_eq!(pdf.page_count(), 2);
    let page = wait(pdf.render(0, 0.75)).unwrap();
    assert_eq!((page.texture.width(), page.texture.height()), (200, 400));
  }

  #[test]
  fn a_text_is_found_in_both_directions_with_its_place() {
    let (_folder, path) = sample();
    let pdf = wait(Pdf::open(path, None)).ok().unwrap();
    for step in [1, -1] {
      let (page, marks) = wait(pdf.find("NEEDLE".into(), 0, step)).unwrap();
      assert_eq!((page, marks.len()), (1, 1));
      assert!((marks[0].x - 0.5).abs() < 0.01, "{:?}", marks[0]);
      // Written 300 points above the bottom of 400.
      assert!(marks[0].y < 0.25 && marks[0].y + marks[0].height > 0.25);
    }
    assert_eq!(wait(pdf.find("absent".into(), 0, 1)), None);
    assert_eq!(wait(pdf.text(1)).unwrap().trim(), "needle");
  }

  #[test]
  fn a_file_that_is_not_a_pdf_gives_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("broken.pdf");
    std::fs::write(&path, "%PDF-1.4 nothing").unwrap();
    assert!(matches!(
      wait(Pdf::open(path, None)),
      Err(OpenError::Failed(_))
    ));
  }
}
