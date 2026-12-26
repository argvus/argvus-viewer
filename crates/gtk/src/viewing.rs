//! Opening files, showing their pages and searching in them.

use crate::canvas::PageView;
use crate::document::{Document, OpenError, fitting_scale};
use crate::picture::{self, Picture};
use crate::window::{Search, Ui, file_name};
use argvus_viewer_core::kind::Kind;
use argvus_viewer_core::playlist::Playlist;
use argvus_viewer_core::viewport::Viewport;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// Waits for the zoom to settle before a page is painted again.
const REPAINT_DELAY: Duration = Duration::from_millis(80);
/// Several changes of a folder, such as a copy, are read once.
const FOLDER_DELAY: Duration = Duration::from_millis(400);

impl Ui {
  /// Opens files or a folder; `page` is where a document starts.
  pub fn open_paths(self: &Rc<Self>, paths: &[PathBuf], page: usize) {
    let sort = self.state.borrow().settings.sort;
    match Playlist::open(paths, sort) {
      Ok(playlist) => {
        self.state.borrow_mut().playlist = playlist;
        self.watch_folder();
        self.open(None, page, false);
      }
      Err(error) => {
        self.state.borrow_mut().document = None;
        let name = paths
          .first()
          .map(|path| file_name(path))
          .unwrap_or_default();
        self.show_failure(&name, &error.to_string());
      }
    }
  }

  /// Opens the current file of the list. With `keep_view`, the page and the
  /// zoom stay, for a file that changed.
  pub fn open_current(self: &Rc<Self>, password: Option<String>, keep_view: bool) {
    let page = if keep_view {
      self.state.borrow().page
    } else {
      0
    };
    self.open(password, page, keep_view);
  }

  fn open(self: &Rc<Self>, password: Option<String>, page: usize, keep_view: bool) {
    let number = self.opening.get() + 1;
    self.opening.set(number);
    if !matches!(
      self.prompt.question(),
      None | Some(crate::prompt::Question::Password)
    ) {
      self.close_prompt();
    }
    let path = self
      .state
      .borrow()
      .playlist
      .current()
      .map(ToOwned::to_owned);
    let Some(path) = path else {
      self.close_document();
      let has_folder = self.state.borrow().playlist.folder().is_some();
      let text = if has_folder {
        "message.empty_folder"
      } else {
        "message.welcome"
      };
      self.show_message(&self.texts.tr(text), "");
      return;
    };
    self.refresh_status();
    self.refresh_strip();
    let prefetched = self.state.borrow_mut().prefetched.take();
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let result = match prefetched {
        Some((known, picture)) if known == path => Ok(Document::Picture(picture)),
        _ => Document::open(path.clone(), password.clone()).await,
      };
      if ui.opening.get() != number {
        return;
      }
      match result {
        Ok(document) => {
          if password.is_some() {
            // The first try may have left "wrong password" on screen.
            ui.notify("");
          }
          let page = page.min(document.page_count() - 1);
          {
            let mut state = ui.state.borrow_mut();
            state.document = Some(Rc::new(document));
            state.path = Some(path);
            state.password = password;
            state.search = None;
          }
          ui.show_content();
          ui.show(page, move |view| {
            if !keep_view {
              view.reset();
            }
          });
          ui.refresh_around();
          ui.play_animation();
          ui.prefetch_next();
        }
        Err(OpenError::Locked) => {
          ui.close_document();
          if ui.slideshow.borrow().is_some() {
            // Nobody may be there to answer: goes on with the next file.
            ui.show_message(&ui.texts.tr("message.locked"), "");
            ui.schedule_slide();
          } else {
            ui.ask_password(password.is_some());
          }
        }
        Err(OpenError::Failed(reason)) => {
          ui.close_document();
          ui.show_failure(&file_name(&path), &reason);
          // A slideshow goes on past a broken file.
          ui.schedule_slide();
        }
      }
    });
  }

  fn close_document(&self) {
    let mut state = self.state.borrow_mut();
    state.document = None;
    state.path = None;
    state.password = None;
    state.search = None;
    state.page = 0;
    drop(state);
    // Drops pages and frames still on their way.
    self.showing.set(self.showing.get() + 1);
    self.animation.set(self.animation.get() + 1);
    self.canvas.set_texture(None);
  }

  fn show_failure(self: &Rc<Self>, name: &str, reason: &str) {
    let text = self
      .texts
      .tr_args("message.failed", [("name", name.to_owned())]);
    self.show_message(&text, reason);
  }

  pub fn reload(self: &Rc<Self>) {
    let sort = self.state.borrow().settings.sort;
    let path = self.path();
    {
      let mut state = self.state.borrow_mut();
      state.playlist.refresh(sort);
      state.prefetched = None;
    }
    let is_same = path.is_some() && self.state.borrow().playlist.current() == path.as_deref();
    if let Some(path) = path {
      self.forget_thumbnail(&path);
    }
    let password = self.state.borrow().password.clone();
    self.open_current(password, is_same);
  }

  pub fn step_file(self: &Rc<Self>, steps: isize) {
    let index = self.state.borrow().playlist.neighbor(steps);
    if let Some(index) = index {
      self.select_file(index);
    }
  }

  pub fn select_file(self: &Rc<Self>, index: usize) {
    if self.state.borrow_mut().playlist.select(index) {
      self.open_current(None, false);
    }
  }

  // Pages.

  /// Goes to another page, showing its top (`1.0`) or its bottom (`-1.0`).
  pub fn step_page(self: &Rc<Self>, steps: isize, edge: f64) {
    if self.page_count() <= 1 {
      self.step_file(steps);
      return;
    }
    let page = self.state.borrow().page.checked_add_signed(steps);
    if let Some(page) = page.filter(|page| *page < self.page_count()) {
      self.show_page(page, edge);
    }
  }

  pub fn show_page(self: &Rc<Self>, page: usize, edge: f64) {
    if page != self.state.borrow().page {
      self.show(page, move |view| view.to_edge(edge));
      self.refresh_strip();
      self.refresh_status();
    }
  }

  /// Paints a page and then shows it, so the previous one stays until then.
  fn show(self: &Rc<Self>, page: usize, adjust: impl Fn(&mut Viewport) + 'static) {
    let document = {
      let mut state = self.state.borrow_mut();
      state.page = page;
      state.document.clone()
    };
    let Some(document) = document else { return };
    let number = self.showing.get() + 1;
    self.showing.set(number);
    let size = document.size(page);
    let is_scalable = document.is_scalable();
    let prepare = move |view: &mut Viewport| {
      view.set_content(size, is_scalable);
      adjust(view);
    };
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let mut view = ui.canvas.viewport();
      prepare(&mut view);
      let scale = view.scale() * ui.device_scale();
      let Some(painted) = document.render(page, scale).await else {
        return;
      };
      if ui.showing.get() != number {
        return;
      }
      ui.painted_scale.set(painted.scale);
      ui.canvas.show_page(
        PageView {
          texture: painted.texture,
          size,
          has_alpha: document.has_alpha(),
        },
        prepare,
      );
      ui.mark_search();
      ui.schedule_slide();
    });
  }

  /// Window pixels are smaller than screen pixels on a scaled monitor.
  fn device_scale(&self) -> f64 {
    self.window.surface().map_or(1.0, |surface| surface.scale())
  }

  /// After a change of the view: once, and outside the layout of the window.
  pub fn view_changed(self: &Rc<Self>) {
    if self.is_refresh_pending.replace(true) {
      return;
    }
    let ui = Rc::downgrade(self);
    glib::idle_add_local_once(move || {
      if let Some(ui) = ui.upgrade() {
        ui.is_refresh_pending.set(false);
        ui.refresh_zoom();
        ui.schedule_repaint();
      }
    });
  }

  /// Paints the page again when it was painted for another zoom.
  fn schedule_repaint(self: &Rc<Self>) {
    let (document, page) = {
      let state = self.state.borrow();
      (state.document.clone(), state.page)
    };
    let Some(document) = document.filter(|document| document.is_scalable()) else {
      return;
    };
    let wanted = fitting_scale(
      document.size(page),
      self.canvas.viewport().scale() * self.device_scale(),
    );
    if (wanted / self.painted_scale.get() - 1.0).abs() < 0.01 {
      return;
    }
    let number = self.showing.get();
    let ui = Rc::downgrade(self);
    let repaint = glib::timeout_add_local_once(REPAINT_DELAY, move || {
      let Some(ui) = ui.upgrade() else { return };
      ui.repaint.replace(None);
      // Another page is on its way, and it is painted for the new zoom.
      if ui.showing.get() != number || ui.canvas.texture().is_none() {
        return;
      }
      glib::spawn_future_local(async move {
        if let Some(painted) = document.render(page, wanted).await
          && ui.showing.get() == number
        {
          ui.painted_scale.set(painted.scale);
          ui.canvas.set_texture(Some(painted.texture));
          // The zoom may have changed again meanwhile.
          ui.view_changed();
        }
      });
    });
    if let Some(previous) = self.repaint.replace(Some(repaint)) {
      previous.remove();
    }
  }

  // Images.

  fn prefetch_next(self: &Rc<Self>) {
    let next = {
      let state = self.state.borrow();
      let next = state
        .playlist
        .neighbor(1)
        .and_then(|index| state.playlist.files().get(index).cloned());
      next.filter(|next| Some(next) != state.path.as_ref())
    };
    let Some(next) = next.filter(|next| Kind::from_name(next) == Some(Kind::Image)) else {
      return;
    };
    let number = self.opening.get();
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      if let Ok(picture) = Picture::open(next.clone()).await
        && ui.opening.get() == number
      {
        ui.state.borrow_mut().prefetched = Some((next, picture));
      }
    });
  }

  pub fn play_animation(self: &Rc<Self>) {
    let number = self.animation.get() + 1;
    self.animation.set(number);
    let path = {
      let state = self.state.borrow();
      match state.document.as_deref() {
        Some(Document::Picture(picture)) if picture.is_animated => state.path.clone(),
        _ => None,
      }
    };
    let Some(path) = path.filter(|_| !self.is_animation_paused.get()) else {
      return;
    };
    let frames = picture::play(path);
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      while let Ok(frame) = frames.recv().await {
        if ui.animation.get() != number {
          return;
        }
        ui.canvas.set_texture(Some(frame));
      }
    });
  }

  pub fn toggle_animation(self: &Rc<Self>) {
    let is_paused = !self.is_animation_paused.get();
    self.is_animation_paused.set(is_paused);
    self.play_animation();
    self.notify(&self.texts.tr(if is_paused {
      "notice.animation_paused"
    } else {
      "notice.animation_playing"
    }));
  }

  // Search.

  /// Goes to the next (`1`) or previous (`-1`) place with `text`.
  pub fn find(self: &Rc<Self>, text: &str, step: isize) {
    let text = text.trim().to_owned();
    if text.is_empty() {
      return;
    }
    let page = self.state.borrow().page;
    let start = {
      let mut state = self.state.borrow_mut();
      match state.search.as_mut() {
        Some(search) if search.text == text && search.page == page => {
          match search
            .current
            .checked_add_signed(step)
            .filter(|next| *next < search.marks.len())
          {
            Some(next) => {
              search.current = next;
              None
            }
            None => Some((page + self.count_of(&state)).saturating_add_signed(step)),
          }
        }
        _ => Some(page),
      }
    };
    let Some(start) = start else {
      self.mark_search();
      return;
    };
    let document = self.state.borrow().document.clone();
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let Some(document) = document else { return };
      let Some(pdf) = document.pdf() else { return };
      let found = pdf.find(text.clone(), start, step).await;
      let is_open = ui
        .state
        .borrow()
        .document
        .as_ref()
        .is_some_and(|open| Rc::ptr_eq(open, &document));
      // The prompt may have been closed while the document was read.
      if !is_open || ui.prompt.question().is_none() {
        return;
      }
      let Some((page, marks)) = found else {
        ui.notify(&ui.texts.tr("notice.not_found"));
        return;
      };
      let current = if step < 0 { marks.len() - 1 } else { 0 };
      ui.state.borrow_mut().search = Some(Search {
        text,
        page,
        marks,
        current,
      });
      if ui.state.borrow().page == page {
        ui.mark_search();
      } else {
        ui.show_page(page, 1.0);
      }
    });
  }

  fn count_of(&self, state: &crate::window::State) -> usize {
    state
      .document
      .as_ref()
      .map_or(0, |document| document.page_count())
  }

  /// Marks what was found in the visible page and brings it into view.
  fn mark_search(self: &Rc<Self>) {
    let state = self.state.borrow();
    let (Some(search), Some(document)) = (&state.search, &state.document) else {
      return;
    };
    if search.page != state.page {
      return;
    }
    let size = document.size(state.page);
    let current = search.marks.get(search.current).copied();
    self.canvas.set_marks(search.marks.clone(), search.current);
    let position = (search.current + 1, search.marks.len());
    drop(state);
    if let Some(mark) = current {
      self.canvas.update(|view| {
        view.reveal((
          (mark.x + mark.width / 2.0 - 0.5) * size.width,
          (mark.y + mark.height / 2.0 - 0.5) * size.height,
        ));
      });
    }
    self.notify(&self.texts.tr_args(
      "notice.found",
      [
        ("current", position.0.to_string()),
        ("count", position.1.to_string()),
      ],
    ));
  }

  // Changes made by other programs.

  fn watch_folder(self: &Rc<Self>) {
    let folder = self
      .state
      .borrow()
      .playlist
      .folder()
      .map(gio::File::for_path);
    let monitor = folder.and_then(|folder| {
      folder
        .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
        .inspect_err(|error| log::warn!("cannot follow the folder: {error}"))
        .ok()
    });
    if let Some(monitor) = &monitor {
      let ui = Rc::downgrade(self);
      monitor.connect_changed(move |_, file, _, event| {
        let Some(ui) = ui.upgrade() else { return };
        let has_new_content = event == gio::FileMonitorEvent::ChangesDoneHint
          || event == gio::FileMonitorEvent::Renamed
          || event == gio::FileMonitorEvent::MovedIn;
        ui.folder_changed(file.path().filter(|_| has_new_content));
      });
    }
    if let Some(previous) = self.monitor.replace(monitor) {
      previous.cancel();
    }
  }

  fn folder_changed(self: &Rc<Self>, changed: Option<PathBuf>) {
    if let Some(changed) = &changed {
      self.forget_thumbnail(changed);
      if self.path().as_ref() == Some(changed) {
        self.reload();
        return;
      }
    }
    let ui = Rc::downgrade(self);
    let refresh = glib::timeout_add_local_once(FOLDER_DELAY, move || {
      let Some(ui) = ui.upgrade() else { return };
      ui.folder_change.replace(None);
      let sort = ui.state.borrow().settings.sort;
      if !ui.state.borrow_mut().playlist.refresh(sort) {
        return;
      }
      ui.state.borrow_mut().prefetched = None;
      let is_same = ui.state.borrow().playlist.current() == ui.path().as_deref();
      if is_same {
        ui.refresh_strip();
        ui.refresh_status();
      } else {
        ui.open_current(None, false);
      }
    });
    if let Some(previous) = self.folder_change.replace(Some(refresh)) {
      previous.remove();
    }
  }
}
