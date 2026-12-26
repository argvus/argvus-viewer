//! The part of ARGVUS Viewer that does not depend on a toolkit: which files it
//! opens, the order they are shown in, the geometry of the view, the
//! preferences and the translated texts.

pub mod kind;
pub mod playlist;
pub mod settings;
pub mod texts;
pub mod viewport;

/// Application id of the window, also the name of the desktop entry and icon.
pub const APPLICATION_ID: &str = "org.argvus.Viewer";

const I18N_DOMAIN: &str = "viewer";
