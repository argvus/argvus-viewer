//! The page with every shortcut.

use crate::actions::SHORTCUTS;
use crate::widgets::{column, label, line};
use argvus_viewer_core::texts::Texts;
use gtk::prelude::*;

pub fn page(texts: &Texts) -> gtk::ScrolledWindow {
  let list = gtk::FlowBox::builder()
    .selection_mode(gtk::SelectionMode::None)
    .min_children_per_line(1)
    .max_children_per_line(3)
    .homogeneous(true)
    .valign(gtk::Align::Start)
    .css_classes(["viewer-help"])
    .build();
  for shortcut in SHORTCUTS {
    let row = line(12);
    let key = gtk::Label::builder()
      .label(shortcut.key_label())
      .css_classes(["keycap"])
      .valign(gtk::Align::Center)
      .build();
    row.append(&key);
    row.append(&label(&texts.tr(shortcut.label), &[]));
    list.insert(&row, -1);
  }
  let content = column(12);
  content.append(&label(&texts.tr("action.help"), &["viewer-title"]));
  content.append(&label(&texts.tr("help.pointer"), &["detail"]));
  content.append(&list);
  gtk::ScrolledWindow::builder()
    .hscrollbar_policy(gtk::PolicyType::Never)
    .child(&content)
    .build()
}
