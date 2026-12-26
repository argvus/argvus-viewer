//! Images, through the loaders of the system (GdkPixbuf).

use crate::document::{OpenError, Rendered, fitting_scale};
use argvus_viewer_core::kind::Kind;
use argvus_viewer_core::viewport::Size;
use gtk::gdk_pixbuf::{Pixbuf, PixbufAnimation};
use gtk::prelude::*;
use gtk::{gdk, gio};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Browsers show faster frames at this pace too.
const SHORTEST_FRAME: Duration = Duration::from_millis(20);

/// An image made of pixels.
#[derive(Clone)]
pub struct Picture {
  pub texture: gdk::Texture,
  pub has_alpha: bool,
  pub is_animated: bool,
}

impl Picture {
  pub async fn open(path: PathBuf) -> Result<Self, OpenError> {
    in_background(move || {
      let animation = PixbufAnimation::from_file(&path).map_err(OpenError::from)?;
      let image = animation
        .static_image()
        .ok_or_else(|| OpenError::Failed(String::new()))?;
      // Cameras save how the photo was held instead of turning the pixels.
      let image = image.apply_embedded_orientation().unwrap_or(image);
      Ok(Self {
        texture: gdk::Texture::for_pixbuf(&image),
        has_alpha: image.has_alpha(),
        is_animated: !animation.is_static_image(),
      })
    })
    .await
    .unwrap_or_else(|| Err(OpenError::Failed(String::new())))
  }
}

/// Sends each frame of an animation at its time, until the receiver is dropped.
pub fn play(path: PathBuf) -> async_channel::Receiver<gdk::Texture> {
  let (frames, receiver) = async_channel::bounded(1);
  std::thread::spawn(move || {
    let Ok(animation) = PixbufAnimation::from_file(&path) else {
      return;
    };
    let frame = animation.iter(Some(SystemTime::now()));
    // The last frame of an animation that does not repeat has no time.
    while let Some(time) = frame.delay_time() {
      std::thread::sleep(time.max(SHORTEST_FRAME));
      if frame.advance(SystemTime::now()) {
        let texture = gdk::Texture::for_pixbuf(&frame.pixbuf());
        if frames.send_blocking(texture).is_err() {
          return;
        }
      } else if frames.is_closed() {
        return;
      }
    }
  });
  receiver
}

/// A drawing, painted again for each zoom.
pub struct Vector {
  path: PathBuf,
  pub size: Size,
}

impl Vector {
  pub async fn open(path: PathBuf) -> Result<Self, OpenError> {
    in_background(move || {
      let drawing = Pixbuf::from_file(&path).map_err(OpenError::from)?;
      Ok(Self {
        path,
        size: Size::new(f64::from(drawing.width()), f64::from(drawing.height())),
      })
    })
    .await
    .unwrap_or_else(|| Err(OpenError::Failed(String::new())))
  }

  pub async fn render(&self, scale: f64) -> Option<Rendered> {
    let scale = fitting_scale(self.size, scale);
    let width = (self.size.width * scale).ceil().max(1.0) as i32;
    let path = self.path.clone();
    let drawn = in_background(move || {
      let drawing = Pixbuf::from_file_at_scale(path, width, -1, true).ok()?;
      Some(gdk::Texture::for_pixbuf(&drawing))
    });
    let texture = drawn.await.flatten()?;
    Some(Rendered { texture, scale })
  }
}

/// The small image of a file in the strip.
pub async fn thumbnail(path: PathBuf, side: i32) -> Option<gdk::Texture> {
  in_background(move || {
    if Kind::from_name(&path) == Some(Kind::Pdf) {
      return crate::pdf::first_page(&path, f64::from(side));
    }
    small_image(&path, side)
  })
  .await
  .flatten()
}

fn small_image(path: &Path, side: i32) -> Option<gdk::Texture> {
  let image = Pixbuf::from_file_at_scale(path, side, side, true).ok()?;
  let image = image.apply_embedded_orientation().unwrap_or(image);
  Some(gdk::Texture::for_pixbuf(&image))
}

/// Runs `task` outside the thread of the window. `None` when it panicked.
async fn in_background<T: Send + 'static>(task: impl FnOnce() -> T + Send + 'static) -> Option<T> {
  gio::spawn_blocking(task).await.ok()
}
