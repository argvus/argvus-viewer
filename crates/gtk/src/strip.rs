//! The row of small images: the files of the folder, or the pages of a PDF.

use crate::document::Document;
use crate::picture;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

/// Largest side of a small image, in pixels.
const SIDE: i32 = 96;
const HEIGHT: i32 = SIDE + 34;
/// Images decoded at the same time.
const LARGEST_LOAD: usize = 3;
/// Images kept in memory, to scroll back without reading the files again.
const LARGEST_CACHE: usize = 600;

/// What the strip shows.
#[derive(Clone)]
pub enum Items {
  Files(Vec<PathBuf>),
  Pages(Weak<Document>, usize),
}

impl Items {
  fn len(&self) -> usize {
    match self {
      Self::Files(files) => files.len(),
      Self::Pages(_, count) => *count,
    }
  }

  fn name(&self, index: usize) -> String {
    match self {
      Self::Files(files) => files
        .get(index)
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default(),
      Self::Pages(..) => (index + 1).to_string(),
    }
  }

  fn is_same(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Files(a), Self::Files(b)) => a == b,
      (Self::Pages(a, _), Self::Pages(b, _)) => a.ptr_eq(b),
      _ => false,
    }
  }
}

pub struct Strip {
  root: gtk::ScrolledWindow,
  list: gtk::ListView,
  names: gtk::StringList,
  selection: gtk::SingleSelection,
  images: Rc<Images>,
}

impl Strip {
  pub fn new(on_select: impl Fn(usize) + 'static) -> Self {
    let names = gtk::StringList::new(&[]);
    let selection = gtk::SingleSelection::new(Some(names.clone()));
    let images = Rc::<Images>::default();
    let list = gtk::ListView::builder()
      .model(&selection)
      .factory(&factory(&images))
      .orientation(gtk::Orientation::Horizontal)
      .single_click_activate(true)
      // The keyboard stays with the image, where the same keys work.
      .can_focus(false)
      .build();
    list.connect_activate(move |_, position| on_select(position as usize));
    let root = gtk::ScrolledWindow::builder()
      .vscrollbar_policy(gtk::PolicyType::Never)
      .height_request(HEIGHT)
      .css_classes(["viewer-strip"])
      .child(&list)
      .build();
    Self {
      root,
      list,
      names,
      selection,
      images,
    }
  }

  pub fn widget(&self) -> &gtk::ScrolledWindow {
    &self.root
  }

  pub fn show(&self, items: Items, selected: usize) {
    if !self.images.items.borrow().is_same(&items) {
      let names: Vec<_> = (0..items.len()).map(|index| items.name(index)).collect();
      let names: Vec<_> = names.iter().map(String::as_str).collect();
      self.images.replace(items);
      self.names.splice(0, self.names.n_items(), &names);
    }
    let Ok(selected) = u32::try_from(selected) else {
      return;
    };
    if selected < self.selection.n_items() {
      self
        .list
        .scroll_to(selected, gtk::ListScrollFlags::SELECT, None);
    }
  }

  /// Reads the image of a changed file again the next time it is visible.
  pub fn forget(&self, path: &std::path::Path) {
    self.images.files.borrow_mut().remove(path);
  }
}

fn factory(images: &Rc<Images>) -> gtk::SignalListItemFactory {
  let factory = gtk::SignalListItemFactory::new();
  factory.connect_setup(|_, item| {
    let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
      return;
    };
    let cell = crate::widgets::column(2);
    let image = gtk::Picture::builder()
      .content_fit(gtk::ContentFit::ScaleDown)
      .width_request(SIDE)
      .height_request(SIDE)
      .build();
    let name = gtk::Label::builder()
      .ellipsize(gtk::pango::EllipsizeMode::Middle)
      .max_width_chars(12)
      .css_classes(["caption"])
      .build();
    cell.append(&image);
    cell.append(&name);
    item.set_child(Some(&cell));
  });
  let images = Rc::clone(images);
  factory.connect_bind(move |_, item| {
    let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
      return;
    };
    let Some((image, name)) = cell_parts(item) else {
      return;
    };
    let text = item
      .item()
      .and_downcast::<gtk::StringObject>()
      .map(|object| object.string())
      .unwrap_or_default();
    name.set_label(&text);
    name.set_tooltip_text(Some(&text));
    image.set_paintable(gdk::Paintable::NONE);
    images.request(item);
  });
  factory
}

fn cell_parts(item: &gtk::ListItem) -> Option<(gtk::Picture, gtk::Label)> {
  let image = item.child()?.first_child()?;
  let name = image.next_sibling()?;
  Some((image.downcast().ok()?, name.downcast().ok()?))
}

/// Reads the small images in the background, the last visible ones first.
#[derive(Default)]
struct Images {
  items: RefCell<Items>,
  /// Changes with `items`, so late images of another list are dropped.
  generation: Cell<u64>,
  files: RefCell<HashMap<PathBuf, gdk::Texture>>,
  waiting: RefCell<Vec<glib::WeakRef<gtk::ListItem>>>,
  running: Cell<usize>,
}

impl Default for Items {
  fn default() -> Self {
    Self::Files(Vec::new())
  }
}

impl Images {
  fn replace(&self, items: Items) {
    self.items.replace(items);
    self.generation.set(self.generation.get() + 1);
    self.waiting.borrow_mut().clear();
  }

  fn request(self: &Rc<Self>, item: &gtk::ListItem) {
    if let Items::Files(files) = &*self.items.borrow() {
      let known = files
        .get(item.position() as usize)
        .and_then(|path| self.files.borrow().get(path).cloned());
      if let (Some(texture), Some((image, _))) = (known, cell_parts(item)) {
        image.set_paintable(Some(&texture));
        return;
      }
    }
    let waiting = glib::WeakRef::new();
    waiting.set(Some(item));
    self.waiting.borrow_mut().push(waiting);
    if self.running.get() < LARGEST_LOAD {
      self.running.set(self.running.get() + 1);
      let images = Rc::clone(self);
      // Waits for the other cells, to begin with the last ones.
      glib::spawn_future_local(async move {
        images.load_waiting().await;
        images.running.set(images.running.get() - 1);
      });
    }
  }

  async fn load_waiting(&self) {
    loop {
      let next = self.waiting.borrow_mut().pop();
      let Some(next) = next else { return };
      let Some(item) = next.upgrade() else { continue };
      let position = item.position();
      // A cell out of view has no position any more.
      if position == gtk::INVALID_LIST_POSITION {
        continue;
      }
      let generation = self.generation.get();
      let texture = self.load(position as usize).await;
      let is_same_cell = item.position() == position && self.generation.get() == generation;
      if let (true, Some(texture), Some((image, _))) = (is_same_cell, texture, cell_parts(&item)) {
        image.set_paintable(Some(&texture));
      }
    }
  }

  async fn load(&self, index: usize) -> Option<gdk::Texture> {
    let items = self.items.borrow().clone();
    match items {
      Items::Files(files) => {
        let path = files.into_iter().nth(index)?;
        let texture = picture::thumbnail(path.clone(), SIDE).await?;
        let mut known = self.files.borrow_mut();
        if known.len() >= LARGEST_CACHE {
          known.clear();
        }
        known.insert(path, texture.clone());
        Some(texture)
      }
      Items::Pages(document, _) => {
        let document = document.upgrade()?;
        document.pdf()?.thumbnail(index, f64::from(SIDE)).await
      }
    }
  }
}
