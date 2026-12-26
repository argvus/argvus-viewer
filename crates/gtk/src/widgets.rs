//! Small widgets shared by the parts of the window.

use gtk::prelude::*;

pub fn column(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

pub fn line(spacing: i32) -> gtk::Box {
  gtk::Box::new(gtk::Orientation::Horizontal, spacing)
}

pub fn label(text: &str, classes: &[&str]) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .wrap(true)
    .css_classes(classes.to_vec())
    .build()
}

pub fn button(text: &str, on_click: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .label(text)
    .css_classes(["viewer-button"])
    .build();
  button.connect_clicked(move |_| on_click());
  button
}

/// A button without text; `name` is shown on hover and read aloud.
pub fn icon_button(icon: &str, name: &str, on_click: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .icon_name(icon)
    .tooltip_text(name)
    // A click leaves the keyboard with the image.
    .focus_on_click(false)
    .css_classes(["viewer-button", "viewer-icon"])
    .build();
  button.update_property(&[gtk::accessible::Property::Label(name)]);
  button.connect_clicked(move |_| on_click());
  button
}

pub fn remove_children(container: &gtk::Box) {
  while let Some(child) = container.first_child() {
    container.remove(&child);
  }
}
