//! What the shared picker frame does not style, in the colors of the ARGVUS
//! theme.

use argvus_theme::Theme;
use gtk::prelude::*;
use ratatui::style::Color;

pub fn install(window: &impl IsA<gtk::Widget>) {
  let theme = Theme::load();
  let accent = css_color(theme.accent);
  let on_accent = css_color(theme.selected_foreground);
  let error = css_color(theme.error);
  let radius = if theme.rounded_corners { "8px" } else { "0" };
  let css = format!(
    "
    .argvus-picker.viewer-window .panel {{ padding: 12px 16px; }}
    .argvus-picker.viewer-full-screen .panel {{ padding: 0; background: black; }}
    .argvus-picker .viewer-toolbar {{ padding: 2px 0; }}
    .argvus-picker.viewer-full-screen .viewer-toolbar {{ background: alpha(black, .75); color: white; padding: 6px; border-radius: {radius}; }}
    .argvus-picker button.viewer-button {{ background: transparent; background-image: none; box-shadow: none; color: inherit; border: 1px solid transparent; border-radius: {radius}; padding: 6px 12px; }}
    .argvus-picker button.viewer-button:not(.viewer-icon) {{ border-color: alpha(currentColor, .22); background: alpha(currentColor, .06); }}
    .argvus-picker button.viewer-icon {{ padding: 6px; min-width: 24px; min-height: 24px; }}
    .argvus-picker .viewer-toolbar separator {{ margin: 8px 4px; background: alpha(currentColor, .25); }}
    .argvus-picker button.viewer-button:hover {{ background: alpha(currentColor, .15); }}
    .argvus-picker button.viewer-button.viewer-active {{ background: {accent}; color: {on_accent}; }}
    .argvus-picker button.viewer-button.viewer-danger {{ color: {error}; }}
    .argvus-picker button.viewer-button:focus-visible {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker .viewer-prompt {{ padding: 4px; }}
    .argvus-picker .viewer-prompt entry {{ background: alpha(currentColor, .06); color: inherit; border: 1px solid alpha(currentColor, .35); border-radius: {radius}; padding: 6px 10px; }}
    .argvus-picker .viewer-prompt entry:focus-within {{ outline: 2px solid {accent}; outline-offset: 1px; }}
    .argvus-picker .viewer-strip {{ background: transparent; }}
    .argvus-picker .viewer-strip listview {{ background: transparent; color: inherit; }}
    .argvus-picker .viewer-strip row {{ padding: 4px; margin: 0 3px; border: 2px solid transparent; border-radius: {radius}; }}
    .argvus-picker .viewer-strip row:hover {{ background: alpha(currentColor, .1); }}
    .argvus-picker .viewer-strip row:selected {{ background: alpha({accent}, .23); border-color: {accent}; color: inherit; }}
    .argvus-picker .viewer-information {{ border-left: 1px solid alpha(currentColor, .22); padding-left: 16px; }}
    .argvus-picker .viewer-information:dir(rtl) {{ border-left: 0; padding-left: 0; border-right: 1px solid alpha(currentColor, .22); padding-right: 16px; }}
    .argvus-picker .viewer-name {{ color: {accent}; }}
    .argvus-picker .viewer-title {{ font-size: 18px; font-weight: bold; }}
    .argvus-picker .viewer-notice {{ color: {accent}; font-weight: bold; }}
    .argvus-picker .viewer-help flowboxchild {{ padding: 2px 8px; }}
    "
  );
  let provider = gtk::CssProvider::new();
  provider.load_from_string(&css);
  gtk::style_context_add_provider_for_display(
    &window.display(),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
  );
}

/// A theme color for CSS. Themes give RGB; anything else follows the text.
fn css_color(color: Color) -> String {
  match color {
    Color::Rgb(red, green, blue) => format!("#{red:02x}{green:02x}{blue:02x}"),
    _ => "currentColor".to_owned(),
  }
}
