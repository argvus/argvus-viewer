//! The window: its parts, and what each action does.

use crate::actions::{Action, Keymap};
use crate::canvas::Canvas;
use crate::document::Document;
use crate::pdf::Mark;
use crate::picture::Picture;
use crate::prompt::{Answer, Prompt, Question};
use crate::strip::{Items, Strip};
use crate::widgets::{button, column, icon_button, label, line, remove_children};
use crate::{Options, help, information, print, style};
use argvus_theme_selector::picker;
use argvus_viewer_core::playlist::Playlist;
use argvus_viewer_core::settings::Settings;
use argvus_viewer_core::texts::Texts;
use argvus_viewer_core::viewport::{Axis, ZOOM_STEP, Zoom};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;

/// How far an arrow key moves content larger than the window.
const ARROW_STEP: f64 = 80.0;
/// Part of the window that the space bar moves, to keep the last lines seen.
const PAGE_PART: f64 = 0.9;
/// Pixels of the longest side of a printed drawing: 300 dpi on A4.
const PRINTED_SIDE: f64 = 3500.0;
const NOTICE_TIME: Duration = Duration::from_secs(4);

/// Children of the stack.
const CANVAS: &str = "canvas";
const MESSAGE: &str = "message";
const HELP: &str = "help";

/// A text looked for in the open document.
pub struct Search {
  pub text: String,
  /// The page where it was found, with its places there.
  pub page: usize,
  pub marks: Vec<Mark>,
  pub current: usize,
}

pub struct State {
  pub playlist: Playlist,
  pub settings: Settings,
  pub document: Option<Rc<Document>>,
  /// The file of `document`; the playlist may be ahead of it while opening.
  pub path: Option<PathBuf>,
  pub password: Option<String>,
  pub page: usize,
  pub search: Option<Search>,
  /// The next image, decoded before it is asked for.
  pub prefetched: Option<(PathBuf, Picture)>,
}

pub struct Ui {
  pub application: gtk::Application,
  pub window: gtk::ApplicationWindow,
  pub texts: Texts,
  pub canvas: Canvas,
  pub state: RefCell<State>,
  /// Number of the last file and page asked for; older answers are dropped.
  pub opening: Cell<u64>,
  pub showing: Cell<u64>,
  /// Scale the visible page was painted at.
  pub painted_scale: Cell<f64>,
  pub is_refresh_pending: Cell<bool>,
  pub repaint: RefCell<Option<glib::SourceId>>,
  pub monitor: RefCell<Option<gio::FileMonitor>>,
  pub folder_change: RefCell<Option<glib::SourceId>>,
  pub slideshow: RefCell<Option<Slideshow>>,
  pub is_animation_paused: Cell<bool>,
  pub animation: Cell<u64>,
  pub hide_pointer: RefCell<Option<glib::SourceId>>,
  pub toolbar: gtk::Box,
  pub overlay: gtk::Overlay,
  pub prompt: Prompt,
  pub keymap: Keymap,
  stack: gtk::Stack,
  message: gtk::Label,
  /// Why a file did not open, as its loader tells it.
  reason: gtk::Label,
  content: gtk::Box,
  strip: Strip,
  information: gtk::Box,
  information_panel: gtk::ScrolledWindow,
  status: gtk::Label,
  notice: gtk::Label,
  notice_end: RefCell<Option<glib::SourceId>>,
  zoom: gtk::Label,
  buttons: Vec<(Action, gtk::Button)>,
}

/// A running slideshow.
#[derive(Default)]
pub struct Slideshow {
  pub next: Option<glib::SourceId>,
  /// Keeps the screen on.
  inhibitor: u32,
}

/// The toolbar, in groups.
const TOOLBAR: &[&[(Action, &str)]] = &[
  &[
    (Action::OpenFile, "document-open-symbolic"),
    (Action::PreviousFile, "go-previous-symbolic"),
    (Action::NextFile, "go-next-symbolic"),
  ],
  &[
    (Action::PreviousPage, "go-up-symbolic"),
    (Action::NextPage, "go-down-symbolic"),
    (Action::Find, "edit-find-symbolic"),
  ],
  &[
    (Action::ZoomOut, "zoom-out-symbolic"),
    (Action::ZoomIn, "zoom-in-symbolic"),
    (Action::Fit, "zoom-fit-best-symbolic"),
    (Action::ActualSize, "zoom-original-symbolic"),
  ],
  &[
    (Action::RotateLeft, "object-rotate-left-symbolic"),
    (Action::RotateRight, "object-rotate-right-symbolic"),
    (Action::MirrorHorizontal, "object-flip-horizontal-symbolic"),
  ],
  &[
    (Action::Slideshow, "media-playback-start-symbolic"),
    (Action::FullScreen, "view-fullscreen-symbolic"),
    (Action::Thumbnails, "view-grid-symbolic"),
    (Action::Information, "help-about-symbolic"),
  ],
  &[
    (Action::Copy, "edit-copy-symbolic"),
    (Action::Print, "document-print-symbolic"),
    (Action::Trash, "user-trash-symbolic"),
    (Action::Help, "dialog-question-symbolic"),
  ],
];

/// Shortcuts shown at the bottom of the window.
const HINTS: [Action; 7] = [
  Action::Right,
  Action::ZoomIn,
  Action::Fit,
  Action::RotateRight,
  Action::Slideshow,
  Action::FullScreen,
  Action::Help,
];

impl Ui {
  pub fn build(application: &gtk::Application, texts: Texts) -> Rc<Self> {
    let window = gtk::ApplicationWindow::builder()
      .application(application)
      .title("ARGVUS Viewer")
      .decorated(false)
      .build();
    let toplevel: &gtk::Window = window.upcast_ref();
    picker::style_toplevel(toplevel, &texts.locale());
    window.add_css_class("viewer-window");
    let (width, height) = picker::APPLICATION_WINDOW_SIZE;
    window.set_default_size(width, height);
    style::install(&window);
    let panel = picker::panel(toplevel, &texts.tr("app.title"));

    let ui = Rc::new_cyclic(|ui: &Weak<Self>| {
      let settings = Settings::load();
      let zoom = gtk::Label::builder().width_chars(6).build();
      let (toolbar, buttons) = toolbar(&texts, ui, &zoom);
      let on_select = ui.clone();
      let strip = Strip::new(move |index| {
        if let Some(ui) = on_select.upgrade() {
          ui.select_in_strip(index);
        }
      });
      Self {
        application: application.clone(),
        window,
        canvas: Canvas::new(),
        state: RefCell::new(State {
          playlist: Playlist::default(),
          settings,
          document: None,
          path: None,
          password: None,
          page: 0,
          search: None,
          prefetched: None,
        }),
        opening: Cell::default(),
        showing: Cell::default(),
        painted_scale: Cell::default(),
        is_refresh_pending: Cell::default(),
        repaint: RefCell::default(),
        monitor: RefCell::default(),
        folder_change: RefCell::default(),
        slideshow: RefCell::default(),
        is_animation_paused: Cell::default(),
        animation: Cell::default(),
        hide_pointer: RefCell::default(),
        toolbar,
        overlay: gtk::Overlay::new(),
        prompt: Prompt::new(),
        keymap: Keymap::new(),
        stack: gtk::Stack::builder().hexpand(true).vexpand(true).build(),
        message: gtk::Label::builder()
          .wrap(true)
          .justify(gtk::Justification::Center)
          .css_classes(["viewer-title"])
          .build(),
        reason: gtk::Label::builder()
          .wrap(true)
          .justify(gtk::Justification::Center)
          .max_width_chars(80)
          .css_classes(["detail"])
          .build(),
        content: line(16),
        strip,
        information: column(8),
        information_panel: gtk::ScrolledWindow::builder()
          .hscrollbar_policy(gtk::PolicyType::Never)
          .width_request(300)
          .visible(false)
          .css_classes(["viewer-information"])
          .build(),
        status: gtk::Label::builder()
          .xalign(0.0)
          .hexpand(true)
          .ellipsize(gtk::pango::EllipsizeMode::Middle)
          .build(),
        notice: gtk::Label::builder()
          .ellipsize(gtk::pango::EllipsizeMode::End)
          .css_classes(["viewer-notice"])
          .accessible_role(gtk::AccessibleRole::Status)
          .build(),
        notice_end: RefCell::default(),
        zoom,
        buttons,
        texts,
      }
    });
    ui.assemble(&panel);
    ui.connect_input();
    ui
  }

  fn assemble(self: &Rc<Self>, panel: &gtk::Box) {
    let message = column(16);
    message.set_valign(gtk::Align::Center);
    message.set_halign(gtk::Align::Center);
    message.append(&self.message);
    message.append(&self.reason);
    let choices = line(12);
    choices.set_halign(gtk::Align::Center);
    for action in [Action::OpenFile, Action::OpenFolder] {
      let ui = Rc::downgrade(self);
      let choice = button(&self.action_name(action), move || {
        if let Some(ui) = ui.upgrade() {
          ui.run(action);
        }
      });
      choices.append(&choice);
    }
    message.append(&choices);

    self.stack.add_named(&message, Some(MESSAGE));
    self.stack.add_named(&self.canvas, Some(CANVAS));
    self.stack.add_named(&help::page(&self.texts), Some(HELP));
    self.overlay.set_child(Some(&self.stack));
    self.overlay.set_hexpand(true);
    self.information_panel.set_child(Some(&self.information));
    self.content.set_vexpand(true);
    self.content.append(&self.overlay);
    self.content.append(&self.information_panel);
    self
      .strip
      .widget()
      .set_visible(self.state.borrow().settings.thumbnails);

    let status = line(16);
    status.append(&self.status);
    status.append(&self.notice);
    panel.append(&self.toolbar);
    panel.append(self.prompt.widget());
    panel.append(&self.content);
    panel.append(self.strip.widget());
    panel.append(&status);
    let hints: Vec<_> = HINTS
      .iter()
      .filter_map(|action| {
        let shortcut = action.shortcut()?;
        Some((shortcut.key_label(), self.texts.tr(shortcut.label)))
      })
      .collect();
    let hints: Vec<_> = hints
      .iter()
      .map(|(key, name)| (key.as_str(), name.as_str()))
      .collect();
    picker::footer(panel, &hints);
  }

  pub fn present(self: &Rc<Self>, options: &Options) {
    if options.full_screen || options.slideshow {
      self.window.fullscreen();
    }
    self.open_paths(&options.paths, options.page);
    self.window.present();
    self.canvas.grab_focus();
    if options.slideshow {
      self.run(Action::Slideshow);
    }
  }

  fn action_name(&self, action: Action) -> String {
    action
      .shortcut()
      .map(|shortcut| self.texts.tr(shortcut.label))
      .unwrap_or_default()
  }

  // Actions.

  pub fn run(self: &Rc<Self>, action: Action) {
    match action {
      Action::OpenFile => self.choose_files(),
      Action::OpenFolder => self.choose_folder(),
      Action::Reload => self.reload(),
      Action::NextFile => self.step_file(1),
      Action::PreviousFile => self.step_file(-1),
      Action::NextPage => self.step_page(1, 1.0),
      Action::PreviousPage => self.step_page(-1, 1.0),
      Action::First => self.go_to(0),
      Action::Last => self.go_to(usize::MAX),
      Action::GoTo => self.ask(Question::GoTo),
      Action::Find => self.ask(Question::Find),
      Action::Forward => self.advance(1.0),
      Action::Backward => self.advance(-1.0),
      Action::Left => self.move_sideways(1.0),
      Action::Right => self.move_sideways(-1.0),
      Action::Up => self.scroll(ARROW_STEP),
      Action::Down => self.scroll(-ARROW_STEP),
      Action::ZoomIn => self
        .canvas
        .update(|view| view.zoom_by(ZOOM_STEP, (0.0, 0.0))),
      Action::ZoomOut => self
        .canvas
        .update(|view| view.zoom_by(1.0 / ZOOM_STEP, (0.0, 0.0))),
      Action::Fit => self.canvas.update(|view| view.set_zoom(Zoom::Fit)),
      Action::FitWidth => self.canvas.update(|view| view.set_zoom(Zoom::Width)),
      Action::ActualSize => self.canvas.update(|view| view.set_zoom(Zoom::Scale(1.0))),
      Action::RotateRight => self.canvas.update(|view| view.rotate(1)),
      Action::RotateLeft => self.canvas.update(|view| view.rotate(-1)),
      Action::MirrorHorizontal => self.canvas.update(|view| view.mirror(Axis::Horizontal)),
      Action::MirrorVertical => self.canvas.update(|view| view.mirror(Axis::Vertical)),
      Action::FullScreen => self.window.set_fullscreened(!self.window.is_fullscreen()),
      Action::Slideshow => self.toggle_slideshow(),
      Action::SlideshowSlower => self.change_slideshow(1),
      Action::SlideshowFaster => self.change_slideshow(-1),
      Action::Animation => self.toggle_animation(),
      Action::Thumbnails => {
        let is_visible = !self.state.borrow().settings.thumbnails;
        self.change_settings(|settings| settings.thumbnails = is_visible);
        self
          .strip
          .widget()
          .set_visible(is_visible && !self.window.is_fullscreen());
        self.refresh_strip();
      }
      Action::Information => {
        self
          .information_panel
          .set_visible(!self.information_panel.is_visible());
        self.refresh_buttons();
      }
      Action::Sort => self.change_sort(),
      Action::Copy => self.copy(),
      Action::CopyPath => {
        if let Some(path) = self.path() {
          self.window.clipboard().set_text(&path.to_string_lossy());
          self.notify(&self.texts.tr("notice.path_copied"));
        }
      }
      Action::Print => self.print(),
      Action::OpenWith => self.open_with(),
      Action::Trash => {
        // A file that did not open can go to the trash too.
        let path = self
          .state
          .borrow()
          .playlist
          .current()
          .map(Path::to_path_buf);
        if let Some(path) = path {
          self.ask(Question::Trash(path));
        }
      }
      Action::Help => {
        let is_open = self.stack.visible_child_name().as_deref() == Some(HELP);
        if is_open {
          self.show_content();
        } else {
          self.stack.set_visible_child_name(HELP);
        }
      }
      Action::Close => self.window.close(),
    }
  }

  /// Leaves the innermost thing that is open.
  pub fn escape(self: &Rc<Self>) {
    if self.stack.visible_child_name().as_deref() == Some(HELP) {
      self.show_content();
    } else if self.prompt.question().is_some() {
      self.close_prompt();
    } else if self.slideshow.borrow().is_some() {
      self.toggle_slideshow();
    } else if self.window.is_fullscreen() {
      self.window.unfullscreen();
    }
  }

  pub fn path(&self) -> Option<PathBuf> {
    self.state.borrow().path.clone()
  }

  /// Left and right move content wider than the window; otherwise they change
  /// the page, or the file when there is one page.
  fn move_sideways(self: &Rc<Self>, direction: f64) {
    if self.canvas.viewport().overflows().0 {
      self
        .canvas
        .update(|view| view.pan(direction * ARROW_STEP, 0.0));
      return;
    }
    let step = if direction < 0.0 { 1 } else { -1 };
    if self.has_pages() {
      self.step_page(step, 1.0);
    } else {
      self.step_file(step);
    }
  }

  /// Moves up or down, going on to the next page at the end of this one.
  pub fn scroll(self: &Rc<Self>, distance: f64) {
    let has_moved = self.canvas.update(|view| view.pan(0.0, distance));
    if !has_moved && self.has_pages() {
      // Going back, the previous page appears from its end.
      self.step_page(if distance < 0.0 { 1 } else { -1 }, -distance.signum());
    }
  }

  /// The space bar: the rest of the page, then the next page or file.
  fn advance(self: &Rc<Self>, direction: f64) {
    if self.canvas.viewport().overflows().1 || self.has_pages() {
      self.scroll(-direction * f64::from(self.canvas.height()) * PAGE_PART);
    } else {
      self.step_file(if direction > 0.0 { 1 } else { -1 });
    }
  }

  fn has_pages(&self) -> bool {
    self.page_count() > 1
  }

  pub fn page_count(&self) -> usize {
    let state = self.state.borrow();
    state
      .document
      .as_ref()
      .map_or(0, |document| document.page_count())
  }

  fn go_to(self: &Rc<Self>, index: usize) {
    if self.has_pages() {
      self.show_page(index.min(self.page_count() - 1), 1.0);
    } else {
      let last = self.state.borrow().playlist.files().len().saturating_sub(1);
      self.select_file(index.min(last));
    }
  }

  fn select_in_strip(self: &Rc<Self>, index: usize) {
    self.go_to(index);
    self.canvas.grab_focus();
  }

  fn change_settings(&self, change: impl FnOnce(&mut Settings)) {
    let settings = {
      let mut state = self.state.borrow_mut();
      change(&mut state.settings);
      state.settings.clone()
    };
    if let Err(error) = settings.save() {
      log::warn!("cannot save the preferences: {error}");
    }
    self.refresh_buttons();
  }

  fn change_sort(self: &Rc<Self>) {
    let sort = self.state.borrow().settings.sort.next();
    self.change_settings(|settings| settings.sort = sort);
    self.state.borrow_mut().playlist.refresh(sort);
    self.refresh_strip();
    self.refresh_status();
    self.notify(&self.texts.tr(match sort {
      argvus_viewer_core::settings::Sort::Name => "notice.sort_name",
      argvus_viewer_core::settings::Sort::Newest => "notice.sort_newest",
    }));
  }

  fn copy(self: &Rc<Self>) {
    let document = self.state.borrow().document.clone();
    let Some(document) = document else { return };
    if document.pdf().is_none() {
      if let Some(texture) = self.canvas.texture() {
        self.window.clipboard().set_texture(&texture);
        self.notify(&self.texts.tr("notice.image_copied"));
      }
      return;
    }
    let page = self.state.borrow().page;
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let Some(pdf) = document.pdf() else { return };
      let text = pdf.text(page).await.unwrap_or_default();
      if text.trim().is_empty() {
        ui.notify(&ui.texts.tr("notice.no_text"));
      } else {
        ui.window.clipboard().set_text(&text);
        ui.notify(&ui.texts.tr("notice.text_copied"));
      }
    });
  }

  fn print(self: &Rc<Self>) {
    let (document, path, password, page) = {
      let state = self.state.borrow();
      (
        state.document.clone(),
        state.path.clone(),
        state.password.clone(),
        state.page,
      )
    };
    let (Some(document), Some(path)) = (document, path) else {
      return;
    };
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let result = if document.pdf().is_some() {
        print::document(&ui.window, &path, password.as_deref(), page)
      } else {
        // A drawing is painted for paper, not for the size of the window.
        let size = document.size(0);
        let scale = PRINTED_SIDE / size.width.max(size.height).max(1.0);
        let Some(painted) = document.render(0, scale).await else {
          return;
        };
        let turns = ui.canvas.viewport().quarter_turns();
        print::image(&ui.window, &path, &painted.texture, turns)
      };
      if let Err(error) = result {
        ui.notify(error.message());
      }
    });
  }

  fn open_with(self: &Rc<Self>) {
    let Some(path) = self.path() else { return };
    let launcher = gtk::FileLauncher::new(Some(&gio::File::for_path(path)));
    launcher.set_always_ask(true);
    let ui = Rc::clone(self);
    launcher.launch(Some(&self.window), gio::Cancellable::NONE, move |result| {
      ui.report(result);
    });
  }

  fn choose_files(self: &Rc<Self>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&self.texts.tr("open.filter")));
    filter.add_mime_type("image/*");
    filter.add_mime_type("application/pdf");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let dialog = self.file_dialog(Action::OpenFile);
    dialog.set_filters(Some(&filters));
    let ui = Rc::clone(self);
    dialog.open_multiple(Some(&self.window), gio::Cancellable::NONE, move |result| {
      let files = ui.report(result).map(|files| {
        files
          .iter::<gio::File>()
          .filter_map(|file| file.ok()?.path())
          .collect::<Vec<_>>()
      });
      if let Some(files) = files {
        ui.open_paths(&files, 0);
      }
    });
  }

  fn choose_folder(self: &Rc<Self>) {
    let ui = Rc::clone(self);
    self.file_dialog(Action::OpenFolder).select_folder(
      Some(&self.window),
      gio::Cancellable::NONE,
      move |result| {
        if let Some(folder) = ui.report(result).and_then(|folder| folder.path()) {
          ui.open_paths(&[folder], 0);
        }
      },
    );
  }

  fn file_dialog(&self, action: Action) -> gtk::FileDialog {
    let dialog = gtk::FileDialog::builder()
      .title(self.action_name(action))
      .build();
    let folder = self
      .state
      .borrow()
      .playlist
      .folder()
      .map(gio::File::for_path);
    dialog.set_initial_folder(folder.as_ref());
    dialog
  }

  /// Shows an error, unless it only says that the user gave up.
  fn report<T>(self: &Rc<Self>, result: Result<T, glib::Error>) -> Option<T> {
    result
      .inspect_err(|error| {
        let is_dismissal = error.matches(gtk::DialogError::Dismissed)
          || error.matches(gtk::DialogError::Cancelled)
          || error.matches(gio::IOErrorEnum::Cancelled);
        if !is_dismissal {
          self.notify(error.message());
        }
      })
      .ok()
  }

  // Questions.

  fn ask(self: &Rc<Self>, question: Question) {
    let title = match &question {
      Question::Find
        if self
          .state
          .borrow()
          .document
          .as_ref()
          .is_none_or(|d| d.pdf().is_none()) =>
      {
        return;
      }
      Question::Find => self.texts.tr("prompt.find"),
      Question::GoTo => {
        let (key, count) = if self.has_pages() {
          ("prompt.page", self.page_count())
        } else {
          ("prompt.file", self.state.borrow().playlist.files().len())
        };
        if count == 0 {
          return;
        }
        self.texts.tr_args(key, [("count", count.to_string())])
      }
      Question::Password => self.texts.tr("prompt.password"),
      Question::Trash(path) => self
        .texts
        .tr_args("prompt.trash", [("name", file_name(path))]),
    };
    let ui = Rc::downgrade(self);
    self
      .prompt
      .ask(question, &title, &self.texts, move |answer| {
        if let Some(ui) = ui.upgrade() {
          ui.answered(answer);
        }
      });
  }

  pub fn answered(self: &Rc<Self>, answer: Answer) {
    match answer {
      Answer::Cancelled => self.close_prompt(),
      Answer::Text(Question::Find, text, is_forward) => {
        self.find(&text, if is_forward { 1 } else { -1 });
      }
      Answer::Text(Question::GoTo, text, _) => {
        self.close_prompt();
        if let Some(index) = text
          .trim()
          .parse::<usize>()
          .ok()
          .and_then(|number| number.checked_sub(1))
        {
          self.go_to(index);
        }
      }
      Answer::Text(Question::Password, password, _) => {
        self.close_prompt();
        self.open_current(Some(password), false);
      }
      Answer::Confirmed(Question::Trash(path)) => {
        self.close_prompt();
        self.trash(path);
      }
      Answer::Text(..) | Answer::Confirmed(_) => {}
    }
  }

  pub fn close_prompt(&self) {
    self.prompt.close();
    self.state.borrow_mut().search = None;
    self.canvas.set_marks(Vec::new(), 0);
    self.canvas.grab_focus();
  }

  pub fn ask_password(self: &Rc<Self>, is_retry: bool) {
    self.show_message(&self.texts.tr("message.locked"), "");
    self.ask(Question::Password);
    if is_retry {
      self.notify(&self.texts.tr("notice.wrong_password"));
    }
  }

  fn trash(self: &Rc<Self>, path: PathBuf) {
    let ui = Rc::clone(self);
    glib::spawn_future_local(async move {
      let file = gio::File::for_path(&path);
      if let Err(error) = file.trash_future(glib::Priority::DEFAULT).await {
        ui.notify(error.message());
        return;
      }
      ui.notify(&ui.texts.tr("notice.trashed"));
      let was_open = ui.state.borrow().playlist.current() == Some(path.as_path());
      ui.state.borrow_mut().playlist.remove(&path);
      if was_open {
        ui.open_current(None, false);
      } else {
        ui.refresh_strip();
        ui.refresh_status();
      }
    });
  }

  // Slideshow.

  fn toggle_slideshow(self: &Rc<Self>) {
    let running = self.slideshow.borrow_mut().take();
    if let Some(running) = running {
      if let Some(next) = running.next {
        next.remove();
      }
      if running.inhibitor != 0 {
        self.application.uninhibit(running.inhibitor);
      }
      self.notify(&self.texts.tr("notice.slideshow_stopped"));
    } else {
      let inhibitor = self.application.inhibit(
        Some(&self.window),
        gtk::ApplicationInhibitFlags::IDLE,
        Some(&self.texts.tr("action.slideshow")),
      );
      self.slideshow.replace(Some(Slideshow {
        next: None,
        inhibitor,
      }));
      self.window.fullscreen();
      self.notify_slideshow_time();
      self.schedule_slide();
    }
    self.refresh_buttons();
  }

  fn change_slideshow(self: &Rc<Self>, seconds: i32) {
    self.change_settings(|settings| settings.change_slideshow(seconds));
    self.notify_slideshow_time();
    self.schedule_slide();
  }

  fn notify_slideshow_time(self: &Rc<Self>) {
    let seconds = self.state.borrow().settings.slideshow_seconds;
    self.notify(
      &self
        .texts
        .tr_args("notice.slideshow", [("seconds", seconds.to_string())]),
    );
  }

  /// Starts the time of the visible page or file again.
  pub fn schedule_slide(self: &Rc<Self>) {
    let mut slideshow = self.slideshow.borrow_mut();
    let Some(slideshow) = slideshow.as_mut() else {
      return;
    };
    if let Some(previous) = slideshow.next.take() {
      previous.remove();
    }
    let seconds = self.state.borrow().settings.slideshow_seconds;
    let ui = Rc::downgrade(self);
    slideshow.next = Some(glib::timeout_add_seconds_local_once(seconds, move || {
      if let Some(ui) = ui.upgrade() {
        ui.next_slide();
      }
    }));
  }

  fn next_slide(self: &Rc<Self>) {
    if let Some(slideshow) = self.slideshow.borrow_mut().as_mut() {
      slideshow.next = None;
    }
    let is_last_page = self.state.borrow().page + 1 >= self.page_count();
    if is_last_page && self.state.borrow().playlist.files().len() > 1 {
      self.step_file(1);
    } else if is_last_page {
      self.go_to(0);
      self.schedule_slide();
    } else {
      self.step_page(1, 1.0);
    }
  }

  // What the window shows around the canvas.

  pub fn show_content(&self) {
    let has_document = self.state.borrow().document.is_some();
    self
      .stack
      .set_visible_child_name(if has_document { CANVAS } else { MESSAGE });
    self.canvas.grab_focus();
  }

  pub fn show_message(self: &Rc<Self>, text: &str, reason: &str) {
    self.message.set_label(text);
    self.reason.set_label(reason);
    self.reason.set_visible(!reason.is_empty());
    self.stack.set_visible_child_name(MESSAGE);
    self.refresh_around();
  }

  /// Everything that depends on the open file.
  pub fn refresh_around(self: &Rc<Self>) {
    self.refresh_strip();
    self.refresh_status();
    self.refresh_information();
    self.refresh_buttons();
  }

  pub fn refresh_strip(&self) {
    let state = self.state.borrow();
    if !state.settings.thumbnails {
      return;
    }
    match &state.document {
      Some(document) if document.page_count() > 1 => self.strip.show(
        Items::Pages(Rc::downgrade(document), document.page_count()),
        state.page,
      ),
      _ => self.strip.show(
        Items::Files(state.playlist.files().to_vec()),
        state.playlist.position(),
      ),
    }
  }

  pub fn forget_thumbnail(&self, path: &Path) {
    self.strip.forget(path);
  }

  pub fn refresh_status(&self) {
    let state = self.state.borrow();
    let Some(path) = state.playlist.current() else {
      self.status.set_label("");
      self.window.set_title(Some("ARGVUS Viewer"));
      return;
    };
    let name = file_name(path);
    let mut parts = vec![format!(
      "{}/{}",
      state.playlist.position() + 1,
      state.playlist.files().len()
    )];
    parts.push(name.clone());
    if let Some(document) = &state.document {
      if document.pdf().is_some() {
        parts.push(self.texts.tr_args(
          "status.page",
          [
            ("page", (state.page + 1).to_string()),
            ("count", document.page_count().to_string()),
          ],
        ));
      } else {
        parts.push(information::dimensions(document.size(0)));
      }
    }
    self.status.set_label(&parts.join("  ·  "));
    self
      .window
      .set_title(Some(&format!("{name} — ARGVUS Viewer")));
    self
      .canvas
      .update_property(&[gtk::accessible::Property::Label(&parts.join(", "))]);
  }

  pub fn refresh_zoom(&self) {
    let percent = (self.canvas.viewport().scale() * 100.0).round();
    self.zoom.set_label(&format!("{percent}%"));
  }

  fn refresh_information(&self) {
    remove_children(&self.information);
    let state = self.state.borrow();
    let (Some(path), Some(document)) = (&state.path, &state.document) else {
      return;
    };
    self.information.append(&label(
      &self.texts.tr("action.information"),
      &["viewer-title"],
    ));
    for (name, value) in information::lines(path, document) {
      self
        .information
        .append(&label(&self.texts.tr(name), &["viewer-name"]));
      let value = label(&value, &[]);
      value.set_wrap_mode(gtk::pango::WrapMode::WordChar);
      value.set_selectable(true);
      value.set_focusable(false);
      value.set_max_width_chars(30);
      self.information.append(&value);
    }
  }

  pub fn refresh_buttons(&self) {
    let state = self.state.borrow();
    let has_document = state.document.is_some();
    let is_pdf = state
      .document
      .as_ref()
      .is_some_and(|document| document.pdf().is_some());
    for (action, button) in &self.buttons {
      // The page buttons have a part of the toolbar of their own.
      if *action == Action::NextPage
        && let Some(part) = button.parent()
      {
        part.set_visible(is_pdf);
      }
      if !matches!(
        action,
        Action::OpenFile | Action::Help | Action::FullScreen | Action::Thumbnails
      ) {
        button.set_sensitive(has_document || !state.playlist.files().is_empty());
      }
      let is_active = match action {
        Action::Slideshow => self.slideshow.borrow().is_some(),
        Action::FullScreen => self.window.is_fullscreen(),
        Action::Thumbnails => state.settings.thumbnails,
        Action::Information => self.information_panel.is_visible(),
        _ => continue,
      };
      if is_active {
        button.add_css_class("viewer-active");
      } else {
        button.remove_css_class("viewer-active");
      }
      let pressed = if is_active {
        gtk::AccessibleTristate::True
      } else {
        gtk::AccessibleTristate::False
      };
      button.update_state(&[gtk::accessible::State::Pressed(pressed)]);
    }
  }

  /// Shows a short text for a moment.
  pub fn notify(self: &Rc<Self>, text: &str) {
    self.notice.set_label(text);
    let ui = Rc::downgrade(self);
    let end = glib::timeout_add_local_once(NOTICE_TIME, move || {
      if let Some(ui) = ui.upgrade() {
        ui.notice_end.replace(None);
        ui.notice.set_label("");
      }
    });
    if let Some(previous) = self.notice_end.replace(Some(end)) {
      previous.remove();
    }
  }

  /// In full screen only the image stays, with the toolbar over it while the
  /// pointer moves.
  pub fn arrange(&self) {
    let is_full_screen = self.window.is_fullscreen();
    let Some(panel) = self.content.parent().and_downcast::<gtk::Box>() else {
      return;
    };
    let is_over = self.toolbar.parent().as_ref() == Some(self.overlay.upcast_ref());
    if is_full_screen && !is_over {
      panel.remove(&self.toolbar);
      self.toolbar.set_halign(gtk::Align::Center);
      self.toolbar.set_valign(gtk::Align::Start);
      self.overlay.add_overlay(&self.toolbar);
      self.toolbar.set_visible(false);
      self.window.add_css_class("viewer-full-screen");
    } else if !is_full_screen && is_over {
      self.overlay.remove_overlay(&self.toolbar);
      self.toolbar.set_halign(gtk::Align::Fill);
      self.toolbar.set_valign(gtk::Align::Fill);
      self.toolbar.set_visible(true);
      panel.insert_child_after(&self.toolbar, panel.first_child().as_ref());
      self.window.remove_css_class("viewer-full-screen");
    }
    let kept = [
      self.toolbar.upcast_ref::<gtk::Widget>(),
      self.prompt.widget().upcast_ref(),
      self.content.upcast_ref(),
    ];
    let mut child = panel.first_child();
    while let Some(widget) = child {
      if widget == *self.strip.widget() {
        widget.set_visible(!is_full_screen && self.state.borrow().settings.thumbnails);
      } else if !kept.contains(&&widget) {
        widget.set_visible(!is_full_screen);
      }
      child = widget.next_sibling();
    }
    self.refresh_buttons();
  }
}

fn toolbar(
  texts: &Texts,
  ui: &Weak<Ui>,
  zoom: &gtk::Label,
) -> (gtk::Box, Vec<(Action, gtk::Button)>) {
  let toolbar = line(4);
  toolbar.add_css_class("viewer-toolbar");
  let mut buttons = Vec::new();
  for (index, group) in TOOLBAR.iter().enumerate() {
    let part = line(4);
    if index > 0 {
      part.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    }
    for (action, icon) in *group {
      let Some(shortcut) = action.shortcut() else {
        continue;
      };
      let name = format!("{} ({})", texts.tr(shortcut.label), shortcut.key_label());
      let (ui, action) = (ui.clone(), *action);
      let button = icon_button(icon, &name, move || {
        if let Some(ui) = ui.upgrade() {
          ui.run(action);
        }
      });
      part.append(&button);
      if action == Action::ZoomOut {
        part.append(zoom);
      }
      buttons.push((action, button));
    }
    toolbar.append(&part);
  }
  (toolbar, buttons)
}

pub fn file_name(path: &Path) -> String {
  path
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default()
}

/// The pointer while it is hidden in full screen.
pub fn hidden_pointer() -> Option<gdk::Cursor> {
  gdk::Cursor::from_name("none", None)
}
