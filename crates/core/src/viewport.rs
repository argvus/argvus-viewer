//! Where the open image or page appears in the window: zoom, position,
//! rotation and mirroring.
//!
//! Positions are measured from the center of the window, in window pixels.

/// Zoom of one step of the keyboard or the wheel.
pub const ZOOM_STEP: f64 = 1.25;
const SMALLEST_SCALE: f64 = 0.02;
const LARGEST_SCALE: f64 = 40.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Zoom {
  /// Everything is visible.
  #[default]
  Fit,
  /// The width fills the window.
  Width,
  /// A fixed scale; 1 is the real size.
  Scale(f64),
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Size {
  pub width: f64,
  pub height: f64,
}

impl Size {
  pub fn new(width: f64, height: f64) -> Self {
    Self { width, height }
  }

  fn is_empty(self) -> bool {
    self.width <= 0.0 || self.height <= 0.0
  }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Viewport {
  area: Size,
  content: Size,
  /// Whether fitting may enlarge the content: pages and drawings stay sharp,
  /// small pictures do not.
  can_enlarge: bool,
  zoom: Zoom,
  quarter_turns: u8,
  is_mirrored: bool,
  /// Position of the center of the content.
  offset: (f64, f64),
}

impl Viewport {
  pub fn set_area(&mut self, area: Size) {
    self.area = area;
    self.keep_inside();
  }

  /// Shows other content from its top, keeping the zoom and the rotation.
  pub fn set_content(&mut self, content: Size, can_enlarge: bool) {
    self.content = content;
    self.can_enlarge = can_enlarge;
    self.to_edge(1.0);
  }

  /// Back to the original position, for another file.
  pub fn reset(&mut self) {
    self.zoom = Zoom::Fit;
    self.quarter_turns = 0;
    self.is_mirrored = false;
    self.offset = (0.0, 0.0);
  }

  pub fn zoom(&self) -> Zoom {
    self.zoom
  }

  pub fn quarter_turns(&self) -> u8 {
    self.quarter_turns
  }

  pub fn is_mirrored(&self) -> bool {
    self.is_mirrored
  }

  pub fn offset(&self) -> (f64, f64) {
    self.offset
  }

  /// Window pixels per unit of the content.
  pub fn scale(&self) -> f64 {
    let turned = self.turned_content();
    if turned.is_empty() || self.area.is_empty() {
      return 1.0;
    }
    let limit = if self.can_enlarge { LARGEST_SCALE } else { 1.0 };
    let width = self.area.width / turned.width;
    let scale = match self.zoom {
      Zoom::Fit => width.min(self.area.height / turned.height).min(limit),
      Zoom::Width => width.min(LARGEST_SCALE),
      Zoom::Scale(scale) => scale,
    };
    scale.max(f64::MIN_POSITIVE)
  }

  pub fn set_zoom(&mut self, zoom: Zoom) {
    let previous = self.scale();
    self.zoom = zoom;
    self.rescale_offset(previous, (0.0, 0.0));
    if zoom == Zoom::Width {
      self.to_edge(1.0);
    }
  }

  /// Multiplies the scale, keeping what is under `point` in its place.
  pub fn zoom_by(&mut self, factor: f64, point: (f64, f64)) {
    let previous = self.scale();
    let scale = (previous * factor).clamp(SMALLEST_SCALE, LARGEST_SCALE);
    self.zoom = Zoom::Scale(scale);
    self.rescale_offset(previous, point);
  }

  /// Turns clockwise; a negative number turns to the other side.
  pub fn rotate(&mut self, quarter_turns: i8) {
    let turns = i16::from(self.quarter_turns) + i16::from(quarter_turns);
    self.quarter_turns = u8::try_from(turns.rem_euclid(4)).unwrap_or_default();
    self.offset = (0.0, 0.0);
  }

  /// Mirrors what is on screen, whatever its rotation.
  pub fn mirror(&mut self, axis: Axis) {
    self.is_mirrored = !self.is_mirrored;
    // The drawing mirrors before it turns: turned content needs half a turn
    // more to look mirrored in the asked direction.
    let is_sideways = self.quarter_turns % 2 == 1;
    if is_sideways != (axis == Axis::Vertical) {
      self.quarter_turns = (self.quarter_turns + 2) % 4;
    }
  }

  /// Moves the content; tells whether there was something left to show there.
  pub fn pan(&mut self, x: f64, y: f64) -> bool {
    let previous = self.offset;
    self.offset = (previous.0 + x, previous.1 + y);
    self.keep_inside();
    (self.offset.0 - previous.0).abs() > 0.5 || (self.offset.1 - previous.1).abs() > 0.5
  }

  /// Shows the top (`1.0`) or the bottom (`-1.0`) of content taller than the
  /// window.
  pub fn to_edge(&mut self, direction: f64) {
    self.offset.1 = direction * f64::MAX;
    self.keep_inside();
  }

  /// Brings `point`, measured from the center of the content, to the center of
  /// the window as far as the edges allow.
  pub fn reveal(&mut self, point: (f64, f64)) {
    let scale = self.scale();
    let (x, y) = self.turned(point);
    self.offset = (-x * scale, -y * scale);
    self.keep_inside();
  }

  /// Whether the content is wider or taller than the window.
  pub fn overflows(&self) -> (bool, bool) {
    let (x, y) = self.limits();
    (x > 0.5, y > 0.5)
  }

  /// `point` of the content after mirroring and turning it.
  fn turned(&self, (x, y): (f64, f64)) -> (f64, f64) {
    let mirrored = (if self.is_mirrored { -x } else { x }, y);
    (0..self.quarter_turns).fold(mirrored, |(x, y), _| (-y, x))
  }

  fn turned_content(&self) -> Size {
    if self.quarter_turns % 2 == 1 {
      Size::new(self.content.height, self.content.width)
    } else {
      self.content
    }
  }

  fn rescale_offset(&mut self, previous: f64, point: (f64, f64)) {
    let ratio = self.scale() / previous;
    let move_from = |offset: f64, point: f64| point - (point - offset) * ratio;
    self.offset = (
      move_from(self.offset.0, point.0),
      move_from(self.offset.1, point.1),
    );
    self.keep_inside();
  }

  /// How far the center may be from the center of the window.
  fn limits(&self) -> (f64, f64) {
    let scale = self.scale();
    let turned = self.turned_content();
    (
      ((turned.width * scale - self.area.width) / 2.0).max(0.0),
      ((turned.height * scale - self.area.height) / 2.0).max(0.0),
    )
  }

  fn keep_inside(&mut self) {
    let (x, y) = self.limits();
    self.offset = (self.offset.0.clamp(-x, x), self.offset.1.clamp(-y, y));
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
  /// Left and right change places.
  Horizontal,
  /// Top and bottom change places.
  Vertical,
}

#[cfg(test)]
mod tests {
  use super::*;

  fn viewport(content: (f64, f64), can_enlarge: bool) -> Viewport {
    let mut viewport = Viewport::default();
    viewport.set_area(Size::new(400.0, 200.0));
    viewport.set_content(Size::new(content.0, content.1), can_enlarge);
    viewport
  }

  #[test]
  fn fitting_shows_everything_and_enlarges_only_sharp_content() {
    assert_eq!(viewport((800.0, 800.0), false).scale(), 0.25);
    assert_eq!(viewport((40.0, 40.0), false).scale(), 1.0);
    assert_eq!(viewport((40.0, 40.0), true).scale(), 5.0);
  }

  #[test]
  fn fitting_uses_the_rotated_size() {
    let mut viewport = viewport((800.0, 400.0), false);
    assert_eq!(viewport.scale(), 0.5);
    viewport.rotate(-1);
    assert_eq!(viewport.quarter_turns(), 3);
    assert_eq!(viewport.scale(), 0.25);
  }

  #[test]
  fn zooming_keeps_the_pointed_place_still() {
    let mut viewport = viewport((4000.0, 2000.0), false);
    let point = (100.0, 50.0);
    let before = (point.0 - viewport.offset().0) / viewport.scale();
    viewport.zoom_by(ZOOM_STEP, point);
    let after = (point.0 - viewport.offset().0) / viewport.scale();
    assert!((before - after).abs() < 1e-6);
  }

  #[test]
  fn zoom_stays_within_its_limits() {
    let mut viewport = viewport((100.0, 100.0), false);
    for _ in 0..100 {
      viewport.zoom_by(ZOOM_STEP, (0.0, 0.0));
    }
    assert_eq!(viewport.scale(), LARGEST_SCALE);
  }

  #[test]
  fn panning_stops_at_the_edges() {
    let mut viewport = viewport((400.0, 1000.0), true);
    viewport.set_zoom(Zoom::Width);
    assert_eq!(viewport.offset(), (0.0, 400.0), "starts at the top");
    assert!(!viewport.pan(0.0, 50.0));
    assert!(viewport.pan(0.0, -10_000.0));
    assert_eq!(viewport.offset(), (0.0, -400.0));
    assert_eq!(viewport.overflows(), (false, true));
  }

  #[test]
  fn revealing_a_place_follows_the_rotation() {
    let mut viewport = viewport((4000.0, 4000.0), true);
    viewport.set_zoom(Zoom::Scale(1.0));
    viewport.rotate(1);
    viewport.reveal((500.0, 0.0));
    assert_eq!(viewport.offset(), (0.0, -500.0));
  }

  #[test]
  fn another_file_starts_without_rotation_or_zoom() {
    let mut viewport = viewport((400.0, 1000.0), true);
    viewport.rotate(1);
    viewport.mirror(Axis::Horizontal);
    viewport.zoom_by(2.0, (0.0, 0.0));
    viewport.reset();
    assert_eq!(viewport.quarter_turns(), 0);
    assert!(!viewport.is_mirrored());
    assert_eq!(viewport.zoom(), Zoom::Fit);
  }

  #[test]
  fn mirroring_follows_the_screen_in_every_rotation() {
    for turns in 0..4 {
      for (axis, flip) in [
        (Axis::Horizontal, (-1.0, 1.0)),
        (Axis::Vertical, (1.0, -1.0)),
      ] {
        let mut viewport = viewport((100.0, 100.0), false);
        viewport.rotate(turns);
        let before = viewport.turned((1.0, -0.5));
        viewport.mirror(axis);
        let expected = (before.0 * flip.0, before.1 * flip.1);
        assert_eq!(
          viewport.turned((1.0, -0.5)),
          expected,
          "{axis:?} after {turns}"
        );
      }
    }
  }
}
