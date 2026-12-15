//! The demo: the state its screens share, and the logic that keeps it up to date.
//!
//! The state and the requests travel to and from a screen, so they exist everywhere, a browser
//! included. Reading a machine, keeping settings and talking to another machine are the work of an
//! instance, and stay out of a browser.

pub mod app;
pub mod state;

/// `IDENTITY`, `ICONS` and `LOG_TARGETS`, as the root `Cargo.toml` states them. Every crate of the
/// application reaches them here, so there is one place that generates them.
pub mod branding {
  include!(concat!(env!("OUT_DIR"), "/branding.rs"));
}

#[cfg(not(target_family = "wasm"))]
pub mod local;
#[cfg(not(target_family = "wasm"))]
pub mod logic;
#[cfg(not(target_family = "wasm"))]
pub mod login;
#[cfg(not(target_family = "wasm"))]
pub mod remote;
#[cfg(not(target_family = "wasm"))]
pub mod settings;

pub use app::{Demo, DemoReply, DemoRequest, Snapshot};
pub use state::{
  DISPLAY_COUNT, DISPLAY_MEMORY, DISPLAY_TEMPERATURE, DISPLAY_UPTIME, DemoChange, DemoState,
  LOW_MEMORY_MIB, NO_VALUE, SOURCE_LOCAL, SOURCE_REMOTE, THEME_AUTO, THEME_COUNT, THEME_DARK,
  THEME_LIGHT,
};

#[cfg(not(target_family = "wasm"))]
pub use logic::{Core, Monitor};
/// Where the settings of this device are kept. A device that knows its own place (a phone, which
/// has no home of its own) says so once before the first screen comes up.
#[cfg(not(target_family = "wasm"))]
pub use settings::set_dir as set_settings_dir;
