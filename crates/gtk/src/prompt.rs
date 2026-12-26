//! The line under the toolbar that asks for a text or a confirmation.

use crate::widgets::{button, icon_button, label, line, remove_children};
use argvus_viewer_core::texts::Texts;
use gtk::prelude::*;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

/// What is being asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
  Find,
  /// A page, or a file when the open one has a single page.
  GoTo,
  Password,
  Trash(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
  /// The text was confirmed; for a search, going forward or backward.
  Text(Question, String, bool),
  Confirmed(Question),
  Cancelled,
}

pub struct Prompt {
  root: gtk::Box,
  open: RefCell<Option<Question>>,
  entry: RefCell<Option<gtk::Entry>>,
}

impl Prompt {
  pub fn new() -> Self {
    let root = line(8);
    root.add_css_class("viewer-prompt");
    root.set_visible(false);
    Self {
      root,
      open: RefCell::default(),
      entry: RefCell::default(),
    }
  }

  pub fn widget(&self) -> &gtk::Box {
    &self.root
  }

  pub fn question(&self) -> Option<Question> {
    self.open.borrow().clone()
  }

  /// Whether keys belong to the prompt now.
  pub fn has_focus(&self) -> bool {
    self.root.focus_child().is_some()
  }

  pub fn close(&self) {
    self.open.replace(None);
    self.entry.replace(None);
    self.root.set_visible(false);
    remove_children(&self.root);
  }

  pub fn ask(
    &self,
    question: Question,
    title: &str,
    texts: &Texts,
    on_answer: impl Fn(Answer) + 'static,
  ) {
    self.close();
    let on_answer = Rc::new(on_answer);
    self.root.append(&label(title, &[]));
    if let Question::Trash(_) = question {
      self.add_confirmation(&question, texts, &on_answer);
    } else {
      self.add_entry(&question, title, texts, &on_answer);
    }
    self.open.replace(Some(question));
  }

  fn add_confirmation(
    &self,
    question: &Question,
    texts: &Texts,
    on_answer: &Rc<impl Fn(Answer) + 'static>,
  ) {
    let answer = Rc::clone(on_answer);
    let cancel = button(&texts.tr("prompt.cancel"), move || {
      answer(Answer::Cancelled);
    });
    let (answer, confirmed) = (Rc::clone(on_answer), question.clone());
    let accept = button(&texts.tr("action.trash"), move || {
      answer(Answer::Confirmed(confirmed.clone()));
    });
    accept.add_css_class("viewer-danger");
    self.root.append(&cancel);
    self.root.append(&accept);
    self.root.set_visible(true);
    cancel.grab_focus();
  }

  fn add_entry(
    &self,
    question: &Question,
    title: &str,
    texts: &Texts,
    on_answer: &Rc<impl Fn(Answer) + 'static>,
  ) {
    let entry = gtk::Entry::builder()
      .hexpand(true)
      .visibility(*question != Question::Password)
      .build();
    // GTK loses the dead keys on Wayland without an input method.
    if let Some(text) = entry
      .delegate()
      .and_then(|text| text.downcast::<gtk::Text>().ok())
    {
      text.set_im_module(Some("gtk-im-context-simple"));
    }
    entry.update_property(&[gtk::accessible::Property::Label(title)]);
    let send = {
      let (answer, question, entry) = (Rc::clone(on_answer), question.clone(), entry.downgrade());
      Rc::new(move |is_forward: bool| {
        if let Some(entry) = entry.upgrade() {
          let text = entry.text().to_string();
          answer(Answer::Text(question.clone(), text, is_forward));
        }
      })
    };
    let on_enter = Rc::clone(&send);
    entry.connect_activate(move |_| on_enter(true));
    self.root.append(&entry);
    if *question == Question::Find {
      for (icon, name, is_forward) in [
        ("go-up-symbolic", "find.previous", false),
        ("go-down-symbolic", "find.next", true),
      ] {
        let send = Rc::clone(&send);
        let step = icon_button(icon, &texts.tr(name), move || send(is_forward));
        self.root.append(&step);
      }
    }
    let answer = Rc::clone(on_answer);
    let close = icon_button(
      "window-close-symbolic",
      &texts.tr("prompt.cancel"),
      move || {
        answer(Answer::Cancelled);
      },
    );
    self.root.append(&close);
    self.root.set_visible(true);
    entry.grab_focus();
    self.entry.replace(Some(entry));
  }

  /// What is written in the prompt.
  pub fn text(&self) -> String {
    self
      .entry
      .borrow()
      .as_ref()
      .map(|entry| entry.text().to_string())
      .unwrap_or_default()
  }
}
