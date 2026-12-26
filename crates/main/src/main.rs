//! `argvus-viewer`: the command that opens ARGVUS Viewer.

use argvus_viewer_gtk::Options;
use clap::{CommandFactory, Parser};
use std::ffi::OsString;
use std::io;
use std::num::NonZeroUsize;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
  name = "argvus-viewer",
  version,
  about = "Shows images and PDF documents",
  after_help = "One file opens with the other files of its folder, in the order of their names."
)]
struct Cli {
  /// Files, or a folder. Without them, the window asks for one.
  #[arg(value_name = "PATH")]
  paths: Vec<OsString>,
  /// Open in full screen.
  #[arg(short, long)]
  fullscreen: bool,
  /// Start a slideshow, in full screen.
  #[arg(short, long)]
  slideshow: bool,
  /// Open a document at this page.
  #[arg(short, long, value_name = "NUMBER")]
  page: Option<NonZeroUsize>,
  /// Print the completion script of a shell.
  #[arg(long, value_name = "SHELL", exclusive = true)]
  completions: Option<clap_complete::Shell>,
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  let cli = Cli::parse();
  if let Some(shell) = cli.completions {
    clap_complete::generate(
      shell,
      &mut Cli::command(),
      "argvus-viewer",
      &mut io::stdout(),
    );
    return ExitCode::SUCCESS;
  }
  argvus_viewer_gtk::run(Options {
    paths: argvus_viewer_gtk::paths_from_arguments(&cli.paths),
    page: cli.page.map_or(0, |page| page.get() - 1),
    full_screen: cli.fullscreen,
    slideshow: cli.slideshow,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_command_line_is_consistent() {
    Cli::command().debug_assert();
  }

  #[test]
  fn pages_are_counted_from_one() {
    assert!(Cli::try_parse_from(["argvus-viewer", "--page", "0", "a.pdf"]).is_err());
    let cli = Cli::try_parse_from(["argvus-viewer", "-p", "3", "a.pdf"]).unwrap();
    assert_eq!(cli.page, NonZeroUsize::new(3));
  }
}
