//! The state every screen of the demo shows, and the edits of it.
//!
//! Every field is something a screen shows, so every field travels in a [`Snapshot`] and can be
//! changed by any front-end that may visit. Nonsense is dropped here, not answered with an error.

use appgui::protocol::SharedState;
use serde::{Deserialize, Serialize};

/// Shows how long this machine has been up.
pub const DISPLAY_UPTIME: u8 = 0;
/// Shows how warm the CPU is.
pub const DISPLAY_TEMPERATURE: u8 = 1;
/// Shows how much memory is free.
pub const DISPLAY_MEMORY: u8 = 2;
/// How many things there are to show. The drop-down of the window lists them in this order.
pub const DISPLAY_COUNT: u8 = 3;

/// Follows the colour scheme of the system.
pub const THEME_AUTO: u8 = 0;
/// Always light.
pub const THEME_LIGHT: u8 = 1;
/// Always dark.
pub const THEME_DARK: u8 = 2;
/// How many colour schemes there are to choose.
pub const THEME_COUNT: u8 = 3;

/// Reads the machine this demo runs on.
pub const SOURCE_LOCAL: u8 = 0;
/// Reads another machine over HTTP.
pub const SOURCE_REMOTE: u8 = 1;

/// Stands in where a reading is not known, which is also what is shown before the first one.
pub const NO_VALUE: &str = "--";

/// The longest address of another machine that is kept.
pub const MAX_URL_CHARS: usize = 200;
/// The longest reading that is kept. Readings are short; this is only a bound.
pub const MAX_VALUE_CHARS: usize = 40;

/// Below this much free memory the demo warns, in mebibytes.
pub const LOW_MEMORY_MIB: u64 = 500;

/// What every screen of the demo shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoState {
  /// One of `DISPLAY_UPTIME`..=`DISPLAY_COUNT`.
  pub display_mode: u8,
  /// The reading of `display_mode`, already formatted for people.
  pub display_value: String,
  /// One of `THEME_AUTO`..=`THEME_COUNT`.
  pub theme_mode: u8,
  /// `SOURCE_LOCAL` or `SOURCE_REMOTE`.
  pub source_mode: u8,
  /// The address of the other machine, kept so that a screen can show it again.
  pub source_url: String,
}

impl Default for DemoState {
  fn default() -> Self {
    Self {
      display_mode: DISPLAY_UPTIME,
      // Nothing has been read yet, and the window says so until the first reading comes.
      display_value: NO_VALUE.to_owned(),
      theme_mode: THEME_AUTO,
      source_mode: SOURCE_LOCAL,
      source_url: String::new(),
    }
  }
}

/// One edit of [`DemoState`], as a front-end sends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "field", content = "value", rename_all = "snake_case")]
pub enum DemoChange {
  DisplayMode(u8),
  DisplayValue(String),
  ThemeMode(u8),
  SourceMode(u8),
  SourceUrl(String),
}

impl SharedState for DemoState {
  type Change = DemoChange;

  fn apply(&mut self, change: &Self::Change) -> bool {
    match change {
      DemoChange::DisplayMode(mode) if *mode < DISPLAY_COUNT => {
        let changed = self.display_mode != *mode;
        self.display_mode = *mode;
        changed
      }
      DemoChange::DisplayValue(value) => {
        let value = clipped(value, MAX_VALUE_CHARS);
        let changed = self.display_value != value;
        self.display_value = value;
        changed
      }
      DemoChange::ThemeMode(mode) if *mode < THEME_COUNT => {
        let changed = self.theme_mode != *mode;
        self.theme_mode = *mode;
        changed
      }
      DemoChange::SourceMode(mode) if *mode <= SOURCE_REMOTE => {
        let changed = self.source_mode != *mode;
        self.source_mode = *mode;
        changed
      }
      DemoChange::SourceUrl(url) => {
        let url = clipped(url, MAX_URL_CHARS);
        let changed = self.source_url != url;
        self.source_url = url;
        changed
      }
      // A mode that does not exist and a source that is not one of the two: nothing to do.
      DemoChange::DisplayMode(_) | DemoChange::ThemeMode(_) | DemoChange::SourceMode(_) => false,
    }
  }
}

/// Keeps the first `limit` characters, so that one message cannot fill the state.
fn clipped(text: &str, limit: usize) -> String {
  text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use appgui::protocol::Snapshot;

  #[test]
  fn an_edit_that_changes_nothing_is_not_a_change() {
    let mut state = DemoState::default();
    assert_eq!(state.display_value, NO_VALUE);
    assert!(!state.apply(&DemoChange::DisplayMode(DISPLAY_UPTIME)));
    assert!(!state.apply(&DemoChange::DisplayValue(NO_VALUE.to_owned())));
    assert!(!state.apply(&DemoChange::SourceUrl(String::new())));
    assert!(state.apply(&DemoChange::DisplayValue("01:00:00:00".into())));
  }

  #[test]
  fn nonsense_is_dropped() {
    let mut state = DemoState::default();
    assert!(!state.apply(&DemoChange::DisplayMode(DISPLAY_COUNT)));
    assert!(!state.apply(&DemoChange::ThemeMode(THEME_COUNT)));
    assert!(!state.apply(&DemoChange::SourceMode(SOURCE_REMOTE + 1)));
    assert_eq!(state.display_mode, DISPLAY_UPTIME);
    assert_eq!(state.theme_mode, THEME_AUTO);
    assert_eq!(state.source_mode, SOURCE_LOCAL);
    assert!(state.apply(&DemoChange::ThemeMode(THEME_DARK)));
  }

  #[test]
  fn a_long_text_is_cut_to_what_is_kept() {
    let mut state = DemoState::default();
    let long = "x".repeat(MAX_URL_CHARS + 10);
    assert!(state.apply(&DemoChange::SourceUrl(long)));
    assert_eq!(state.source_url.len(), MAX_URL_CHARS);
  }

  // The wire format is what a browser tab left open over an update still understands.
  #[test]
  fn an_edit_travels_as_it_is_written_here() {
    let json = serde_json::to_string(&DemoChange::DisplayMode(DISPLAY_MEMORY)).unwrap();
    assert_eq!(json, r#"{"field":"display_mode","value":2}"#);
    assert_eq!(
      serde_json::from_str::<DemoChange>(&json).unwrap(),
      DemoChange::DisplayMode(DISPLAY_MEMORY)
    );

    let mut state = Snapshot::<DemoState>::default().app;
    let changes = [
      DemoChange::DisplayMode(DISPLAY_MEMORY),
      DemoChange::SourceMode(SOURCE_REMOTE),
      DemoChange::SourceUrl("https://example.invalid/".into()),
    ];
    assert!(state.apply(&changes[0]));
    assert!(state.apply(&changes[1]));
    assert!(state.apply(&changes[2]));
    assert_eq!(state.source_url, "https://example.invalid/");

    let whole = serde_json::to_value(Snapshot::<DemoState>::default()).unwrap();
    assert_eq!(whole["display_mode"], 0);
    assert_eq!(whole["display_value"], NO_VALUE);
    assert_eq!(whole["rev"], 0);
  }
}
