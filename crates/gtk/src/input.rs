//! Keyboard, pointer, touch and dropped files.

use crate::actions::Action;
use crate::prompt::{Answer, Question};
use crate::window::{Ui, hidden_pointer};
use argvus_viewer_core::viewport::ZOOM_STEP;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// How far one step of the wheel moves a page.
const WHEEL_STEP: f64 = 90.0;
/// Time without movement until the pointer hides in full screen.
const POINTER_TIME: Duration = Duration::from_millis(2500);

impl Ui {
  pub fn connect_input(self: &Rc<Self>) {
    let ui = Rc::downgrade(self);
    self.canvas.connect_change(move || {
      if let Some(ui) = ui.upgrade() {
        ui.view_changed();
      }
    });
    let ui = Rc::downgrade(self);
    self.window.connect_fullscreened_notify(move |_| {
      if let Some(ui) = ui.upgrade() {
        ui.arrange();
        ui.pointer_moved();
      }
    });
    self.connect_keys();
    self.connect_dragging();
    self.connect_wheel();
    self.connect_pinch();
    self.connect_double_click();
    self.connect_pointer();
    self.connect_drop();
  }

  fn connect_keys(self: &Rc<Self>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let ui = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, state| {
      let Some(ui) = ui.upgrade() else {
        return glib::Propagation::Proceed;
      };
      if key == gdk::Key::Escape {
        ui.escape();
        return glib::Propagation::Stop;
      }
      let is_enter = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter);
      if ui.prompt.has_focus() {
        let goes_back = is_enter
          && state.contains(gdk::ModifierType::SHIFT_MASK)
          && ui.prompt.question() == Some(Question::Find);
        if goes_back {
          ui.answered(Answer::Text(Question::Find, ui.prompt.text(), false));
          return glib::Propagation::Stop;
        }
        return glib::Propagation::Proceed;
      }
      let is_on_button = gtk::prelude::GtkWindowExt::focus(&ui.window)
        .is_some_and(|widget| widget.is::<gtk::Button>());
      if is_on_button && (is_enter || key == gdk::Key::space) {
        return glib::Propagation::Proceed;
      }
      match ui.keymap.action(key, state) {
        Some(action) => {
          ui.run(action);
          glib::Propagation::Stop
        }
        None => glib::Propagation::Proceed,
      }
    });
    self.window.add_controller(keys);
  }

  fn connect_dragging(self: &Rc<Self>) {
    let drag = gtk::GestureDrag::new();
    let last = Rc::new(Cell::new((0.0, 0.0)));
    let ui = Rc::downgrade(self);
    let start = Rc::clone(&last);
    drag.connect_drag_begin(move |_, _, _| {
      start.set((0.0, 0.0));
      if let Some(ui) = ui.upgrade() {
        ui.canvas.grab_focus();
        if ui.canvas.viewport().overflows() != (false, false) {
          ui.canvas.set_cursor_from_name(Some("grabbing"));
        }
      }
    });
    let ui = Rc::downgrade(self);
    drag.connect_drag_update(move |_, x, y| {
      let (last_x, last_y) = last.replace((x, y));
      if let Some(ui) = ui.upgrade() {
        ui.canvas.update(|view| view.pan(x - last_x, y - last_y));
      }
    });
    let ui = Rc::downgrade(self);
    drag.connect_drag_end(move |_, _, _| {
      if let Some(ui) = ui.upgrade() {
        ui.canvas.set_cursor(None);
      }
    });
    self.canvas.add_controller(drag);
  }

  /// The wheel moves a page and zooms an image; with Ctrl it always zooms.
  fn connect_wheel(self: &Rc<Self>) {
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::BOTH_AXES);
    let ui = Rc::downgrade(self);
    wheel.connect_scroll(move |wheel, x, y| {
      let Some(ui) = ui.upgrade() else {
        return glib::Propagation::Proceed;
      };
      let is_control = wheel
        .current_event_state()
        .contains(gdk::ModifierType::CONTROL_MASK);
      let is_touchpad = wheel.unit() == gdk::ScrollUnit::Surface;
      let is_document = ui
        .state
        .borrow()
        .document
        .as_ref()
        .is_some_and(|document| document.pdf().is_some());
      if is_control || !(is_document || is_touchpad) {
        let steps = if is_touchpad { y / WHEEL_STEP } else { y };
        let pointer = ui.pointer();
        ui.canvas
          .update(|view| view.zoom_by(ZOOM_STEP.powf(-steps), pointer));
        return glib::Propagation::Stop;
      }
      let unit = if is_touchpad { 1.0 } else { WHEEL_STEP };
      ui.canvas.update(|view| view.pan(-x * unit, 0.0));
      if is_document && !is_touchpad {
        ui.scroll(-y * unit);
      } else {
        ui.canvas.update(|view| view.pan(0.0, -y * unit));
      }
      glib::Propagation::Stop
    });
    self.canvas.add_controller(wheel);
  }

  fn connect_pinch(self: &Rc<Self>) {
    let pinch = gtk::GestureZoom::new();
    let last = Rc::new(Cell::new(1.0));
    let start = Rc::clone(&last);
    pinch.connect_begin(move |_, _| start.set(1.0));
    let ui = Rc::downgrade(self);
    pinch.connect_scale_changed(move |pinch, scale| {
      let factor = scale / last.replace(scale);
      if let Some(ui) = ui.upgrade() {
        let point = pinch
          .bounding_box_center()
          .map_or((0.0, 0.0), |point| ui.canvas.offset_of(point));
        ui.canvas.update(|view| view.zoom_by(factor, point));
      }
    });
    self.canvas.add_controller(pinch);
  }

  fn connect_double_click(self: &Rc<Self>) {
    let click = gtk::GestureClick::new();
    let ui = Rc::downgrade(self);
    click.connect_pressed(move |_, presses, _, _| {
      if let Some(ui) = ui.upgrade()
        && presses == 2
      {
        ui.run(Action::FullScreen);
      }
    });
    self.canvas.add_controller(click);
    // The side buttons of a mouse, as in a browser.
    let sides = gtk::GestureClick::builder().button(0).build();
    let ui = Rc::downgrade(self);
    sides.connect_pressed(move |click, _, _, _| {
      if let Some(ui) = ui.upgrade() {
        match click.current_button() {
          8 => ui.run(Action::PreviousFile),
          9 => ui.run(Action::NextFile),
          _ => {}
        }
      }
    });
    self.canvas.add_controller(sides);
  }

  fn connect_pointer(self: &Rc<Self>) {
    let motion = gtk::EventControllerMotion::new();
    motion.set_propagation_phase(gtk::PropagationPhase::Capture);
    let last = Cell::new((0.0, 0.0));
    let ui = Rc::downgrade(self);
    motion.connect_motion(move |_, x, y| {
      // GTK repeats the position when the content under it changes.
      if last.replace((x, y)) != (x, y)
        && let Some(ui) = ui.upgrade()
      {
        ui.pointer_moved();
      }
    });
    self.window.add_controller(motion);
  }

  /// In full screen, the toolbar and the pointer appear while it moves.
  pub fn pointer_moved(self: &Rc<Self>) {
    if let Some(previous) = self.hide_pointer.borrow_mut().take() {
      previous.remove();
    }
    self.window.set_cursor(None);
    if !self.window.is_fullscreen() {
      return;
    }
    self.toolbar.set_visible(true);
    let ui = Rc::downgrade(self);
    let hide = glib::timeout_add_local_once(POINTER_TIME, move || {
      let Some(ui) = ui.upgrade() else { return };
      ui.hide_pointer.replace(None);
      let is_in_use = ui.toolbar.state_flags().contains(gtk::StateFlags::PRELIGHT)
        || ui.toolbar.focus_child().is_some();
      if ui.window.is_fullscreen() && !is_in_use {
        ui.toolbar.set_visible(false);
        ui.window.set_cursor(hidden_pointer().as_ref());
      }
    });
    self.hide_pointer.replace(Some(hide));
  }

  /// Position of the pointer over the canvas, or its center.
  fn pointer(&self) -> (f64, f64) {
    let place = self
      .canvas
      .display()
      .default_seat()
      .and_then(|seat| seat.pointer())
      .and_then(|pointer| self.window.surface()?.device_position(&pointer))
      .and_then(|(x, y, _)| {
        let (left, top) = self.window.surface_transform();
        let point = gtk::graphene::Point::new((x - left) as f32, (y - top) as f32);
        self.window.compute_point(&self.canvas, &point)
      });
    place.map_or((0.0, 0.0), |place| {
      self
        .canvas
        .offset_of((f64::from(place.x()), f64::from(place.y())))
    })
  }

  fn connect_drop(self: &Rc<Self>) {
    let target = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    let ui = Rc::downgrade(self);
    target.connect_drop(move |_, value, _, _| {
      let (Some(ui), Ok(files)) = (ui.upgrade(), value.get::<gdk::FileList>()) else {
        return false;
      };
      let paths: Vec<_> = files.files().iter().filter_map(FileExt::path).collect();
      let has_files = !paths.is_empty();
      if has_files {
        ui.open_paths(&paths, 0);
      }
      has_files
    });
    self.window.add_controller(target);
  }
}
