//! What the demo remembers between runs: the data source, in `settings.toml` in the app's own
//! configuration directory.
//!
//! The file has the same shape as the one the demo kept before, so a run over an update reads it:
//!
//! ```toml
//! source = "local"
//! remote_url = "http://192.168.1.20:8080/"
//! ```

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::state::{SOURCE_LOCAL, SOURCE_REMOTE};

/// The file the settings live in, inside the directory of the app.
const FILE: &str = "settings.toml";

/// Where a device that was not told keeps its settings. A phone entry-point sets this before the
/// core is made; a desktop needs no telling.
static DIRECTORY: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Tells the demo where to keep its settings. `None` keeps nothing, and then the data source is
/// the default in every run. One entry-point calls this; a second call changes nothing.
pub fn set_dir(dir: Option<PathBuf>) {
  if DIRECTORY.set(dir).is_err() {
    log::warn!("the settings directory was already set, keeping the first one");
  }
}

/// The directory the settings live in, or `None` where this device keeps nothing.
fn directory() -> Option<PathBuf> {
  if let Some(dir) = DIRECTORY.get() {
    return dir.clone();
  }
  // The same place the framework keeps the files of a desktop application, one directory per app.
  #[cfg(not(target_os = "android"))]
  {
    dirs::config_dir().map(|base| base.join(crate::branding::IDENTITY.id))
  }
  // A phone has no configuration directory of its own; it was told, or nothing is kept.
  #[cfg(target_os = "android")]
  None
}

/// The path of the settings file, or `None` where nothing is kept.
fn path() -> Option<PathBuf> {
  directory().map(|dir| dir.join(FILE))
}

/// Which machine the demo reads, as it is written in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
  /// The machine the demo runs on.
  #[default]
  Local,
  /// Another machine, over HTTP.
  Remote,
}

impl Source {
  /// The number the state and the window use.
  pub fn code(self) -> u8 {
    match self {
      Source::Local => SOURCE_LOCAL,
      Source::Remote => SOURCE_REMOTE,
    }
  }

  /// The source of a number from the state. Anything else is the local machine.
  pub fn from_code(code: u8) -> Self {
    match code {
      SOURCE_REMOTE => Source::Remote,
      _ => Source::Local,
    }
  }
}

/// What is kept between runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
  #[serde(default)]
  pub source: Source,
  #[serde(default)]
  pub remote_url: String,
}

impl Default for Settings {
  fn default() -> Self {
    Self {
      source: Source::Local,
      remote_url: String::new(),
    }
  }
}

/// The settings of this device. A file that cannot be read is reported and the default is used,
/// so that a damaged file cannot keep the demo from starting.
pub fn load() -> Settings {
  match path() {
    Some(path) => load_from(&path),
    None => {
      log::debug!("this device keeps no settings, using the local machine");
      Settings::default()
    }
  }
}

/// Keeps `settings`, and says what went wrong if it could not.
pub fn save(settings: &Settings) -> Result<(), String> {
  match path() {
    Some(path) => save_to(&path, settings),
    None => Err("this device keeps no settings".to_owned()),
  }
}

/// Reads the settings in `path`. Used by the tests, which cannot move the directory of the process.
pub fn load_from(path: &Path) -> Settings {
  match std::fs::read_to_string(path) {
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Settings::default(),
    Err(e) => {
      log::warn!("cannot read {}: {e}, using the local machine", path.display());
      Settings::default()
    }
    Ok(text) => match toml::from_str(&text) {
      Ok(settings) => settings,
      Err(e) => {
        log::warn!("{} is no settings file: {e}, using the local machine", path.display());
        Settings::default()
      }
    },
  }
}

/// Writes the settings to `path`, making the directory first.
pub fn save_to(path: &Path, settings: &Settings) -> Result<(), String> {
  if let Some(parent) = path.parent()
    && let Err(e) = std::fs::create_dir_all(parent)
  {
    return Err(format!("cannot make {}: {e}", parent.display()));
  }
  let text = toml::to_string(settings).map_err(|e| format!("cannot write the settings: {e}"))?;
  std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("demo-settings-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("make the scratch directory");
    dir.join(FILE)
  }

  #[test]
  fn what_is_written_is_what_is_read() {
    let path = scratch("round_trip");
    let settings = Settings {
      source: Source::Remote,
      remote_url: "http://192.168.1.20:8080/".into(),
    };
    save_to(&path, &settings).expect("write the settings");
    assert_eq!(load_from(&path), settings);
    std::fs::remove_file(&path).ok();
  }

  // The file of the demo before the rewrite, which an update over must still read.
  #[test]
  fn the_old_file_is_still_read() {
    let path = scratch("old");
    std::fs::write(&path, "source = \"remote\"\nremote_url = \"http://station.local/\"\n")
      .expect("write the file");
    let settings = load_from(&path);
    assert_eq!(settings.source, Source::Remote);
    assert_eq!(settings.remote_url, "http://station.local/");
    std::fs::remove_file(&path).ok();
  }

  #[test]
  fn a_missing_or_damaged_file_leaves_the_default() {
    let path = scratch("damaged");
    assert_eq!(load_from(&path), Settings::default());
    std::fs::write(&path, "source = sideways\n").expect("write the file");
    assert_eq!(load_from(&path), Settings::default());
    std::fs::remove_file(&path).ok();
  }

  #[test]
  fn a_source_is_a_number_and_a_number_is_a_source() {
    assert_eq!(Source::Local.code(), SOURCE_LOCAL);
    assert_eq!(Source::Remote.code(), SOURCE_REMOTE);
    assert_eq!(Source::from_code(SOURCE_REMOTE), Source::Remote);
    assert_eq!(Source::from_code(SOURCE_LOCAL + 7), Source::Local);
  }
}
