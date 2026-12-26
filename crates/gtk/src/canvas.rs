//! The widget that draws the open image or page.

use crate::pdf::Mark;
use argvus_viewer_core::viewport::{Size, Viewport};
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk, prelude::*};
use std::cell::{Cell, RefCell};

/// From this zoom on, pixels are drawn as squares.
const PIXEL_SCALE: f64 = 4.0;
const CHECKER_SIDE: f32 = 12.0;
const CHECKER: [gdk::RGBA; 2] = [
  gdk::RGBA::new(0.62, 0.62, 0.62, 1.0),
  gdk::RGBA::new(0.5, 0.5, 0.5, 1.0),
];
const MARK: gdk::RGBA = gdk::RGBA::new(1.0, 0.85, 0.0, 0.35);
const CURRENT_MARK: gdk::RGBA = gdk::RGBA::new(1.0, 0.45, 0.0, 0.5);

mod imp {
  use super::*;

  #[derive(Default)]
  pub struct Canvas {
    pub viewport: Cell<Viewport>,
    pub texture: RefCell<Option<gdk::Texture>>,
    pub size: Cell<Size>,
    pub has_alpha: Cell<bool>,
    pub marks: RefCell<Vec<Mark>>,
    pub current_mark: Cell<usize>,
    pub on_change: RefCell<Option<Box<dyn Fn()>>>,
  }

  #[glib::object_subclass]
  impl ObjectSubclass for Canvas {
    const NAME: &'static str = "ArgvusViewerCanvas";
    type Type = super::Canvas;
    type ParentType = gtk::Widget;

    fn class_init(class: &mut Self::Class) {
      class.set_accessible_role(gtk::AccessibleRole::Img);
    }
  }

  impl ObjectImpl for Canvas {}

  impl WidgetImpl for Canvas {
    fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
      let mut viewport = self.viewport.get();
      viewport.set_area(Size::new(f64::from(width), f64::from(height)));
      self.viewport.set(viewport);
      self.notify();
    }

    fn snapshot(&self, snapshot: &gtk::Snapshot) {
      let texture = self.texture.borrow();
      let Some(texture) = texture.as_ref() else {
        return;
      };
      let widget = self.obj();
      let viewport = self.viewport.get();
      let scale = viewport.scale();
      let (x, y) = viewport.offset();
      let (width, height) = (
        (self.size.get().width * scale) as f32,
        (self.size.get().height * scale) as f32,
      );
      let bounds = graphene::Rect::new(-width / 2.0, -height / 2.0, width, height);

      snapshot.save();
      snapshot.translate(&graphene::Point::new(
        (f64::from(widget.width()) / 2.0 + x) as f32,
        (f64::from(widget.height()) / 2.0 + y) as f32,
      ));
      snapshot.rotate(f32::from(viewport.quarter_turns()) * 90.0);
      if viewport.is_mirrored() {
        snapshot.scale(-1.0, 1.0);
      }
      if self.has_alpha.get() {
        draw_checker(snapshot, &bounds);
      }
      let filter = if scale >= PIXEL_SCALE {
        gsk::ScalingFilter::Nearest
      } else {
        gsk::ScalingFilter::Trilinear
      };
      snapshot.append_scaled_texture(texture, filter, &bounds);
      for (index, mark) in self.marks.borrow().iter().enumerate() {
        let color = if index == self.current_mark.get() {
          CURRENT_MARK
        } else {
          MARK
        };
        let place = graphene::Rect::new(
          bounds.x() + mark.x as f32 * width,
          bounds.y() + mark.y as f32 * height,
          mark.width as f32 * width,
          mark.height as f32 * height,
        );
        snapshot.append_color(&color, &place);
      }
      snapshot.restore();
    }
  }

  impl Canvas {
    pub fn notify(&self) {
      if let Some(on_change) = self.on_change.borrow().as_ref() {
        on_change();
      }
    }
  }

  /// The gray squares behind transparent images, visible with dark and light
  /// drawings alike.
  fn draw_checker(snapshot: &gtk::Snapshot, bounds: &graphene::Rect) {
    let (x, y) = (bounds.x(), bounds.y());
    let tile = graphene::Rect::new(x, y, CHECKER_SIDE * 2.0, CHECKER_SIDE * 2.0);
    snapshot.push_repeat(bounds, Some(&tile));
    snapshot.append_color(&CHECKER[0], &tile);
    for (column, row) in [(0.0, 0.0), (CHECKER_SIDE, CHECKER_SIDE)] {
      let square = graphene::Rect::new(x + column, y + row, CHECKER_SIDE, CHECKER_SIDE);
      snapshot.append_color(&CHECKER[1], &square);
    }
    snapshot.pop();
  }
}

/// A page ready to be shown.
pub struct PageView {
  pub texture: gdk::Texture,
  /// Its real size, which the texture may not have.
  pub size: Size,
  pub has_alpha: bool,
}

glib::wrapper! {
  pub struct Canvas(ObjectSubclass<imp::Canvas>)
    @extends gtk::Widget,
    @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Canvas {
  pub fn new() -> Self {
    let canvas: Self = glib::Object::new();
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    canvas.set_focusable(true);
    canvas.set_overflow(gtk::Overflow::Hidden);
    canvas
  }

  /// Called when the zoom, the position or the size of the window changes.
  pub fn connect_change(&self, on_change: impl Fn() + 'static) {
    self
      .imp()
      .on_change
      .borrow_mut()
      .replace(Box::new(on_change));
  }

  pub fn viewport(&self) -> Viewport {
    self.imp().viewport.get()
  }

  /// Changes the view and draws it again.
  pub fn update<T>(&self, change: impl FnOnce(&mut Viewport) -> T) -> T {
    let mut viewport = self.viewport();
    let result = change(&mut viewport);
    self.imp().viewport.set(viewport);
    self.queue_draw();
    self.imp().notify();
    result
  }

  /// Shows another page, with the view that `prepare` leaves.
  pub fn show_page(&self, page: PageView, prepare: impl FnOnce(&mut Viewport)) {
    let imp = self.imp();
    imp.size.set(page.size);
    imp.has_alpha.set(page.has_alpha);
    imp.texture.replace(Some(page.texture));
    self.set_marks(Vec::new(), 0);
    self.update(prepare);
  }

  /// Replaces what is drawn, without moving it.
  pub fn set_texture(&self, texture: Option<gdk::Texture>) {
    self.imp().texture.replace(texture);
    self.queue_draw();
  }

  pub fn texture(&self) -> Option<gdk::Texture> {
    self.imp().texture.borrow().clone()
  }

  /// Marks the places where a text was found.
  pub fn set_marks(&self, marks: Vec<Mark>, current: usize) {
    self.imp().marks.replace(marks);
    self.imp().current_mark.set(current);
    self.queue_draw();
  }

  /// `position` of the pointer, measured from the center.
  pub fn offset_of(&self, (x, y): (f64, f64)) -> (f64, f64) {
    (
      x - f64::from(self.width()) / 2.0,
      y - f64::from(self.height()) / 2.0,
    )
  }
}
