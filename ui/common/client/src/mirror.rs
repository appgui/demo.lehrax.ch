//! Keeps the window and the demo in agreement.
//!
//! The window says what the person asked for, and the demo says what the state is. Nothing here
//! knows where the demo is: it calls the [`Host`], which is a socket, a WebSocket or the core of
//! this process.
//!
//! Edits are kept until the next tick and sent together, so that dragging a slider sends one edit
//! per frame instead of one per pixel. Snapshots arrive on the same tick.

use std::cell::RefCell;
use std::rc::Rc;

use demo_monitor::{DemoChange, DemoRequest, DemoState};
use slint::{ComponentHandle, SharedString, Weak};

use crate::MainWindow;
use crate::host::Host;

pub(crate) struct Mirror {
  ui: Weak<MainWindow>,
  host: Rc<dyn Host>,
  /// Edits of the state that have not been sent yet.
  edits: RefCell<Vec<DemoChange>>,
}

impl Mirror {
  pub(crate) fn new(ui: &MainWindow, host: Rc<dyn Host>) -> Rc<Self> {
    Rc::new(Self {
      ui: ui.as_weak(),
      host,
      edits: RefCell::new(Vec::new()),
    })
  }

  /// Brings the window up to date: applies what arrived, then sends what the person edited.
  pub(crate) fn tick(&self) {
    let Some(ui) = self.ui.upgrade() else {
      return;
    };
    for snapshot in self.host.poll() {
      show(&ui, &snapshot.app);
    }
    let edits = std::mem::take(&mut *self.edits.borrow_mut());
    if !edits.is_empty()
      && let Some(snapshot) = self.host.patch(edits)
    {
      show(&ui, &snapshot.app);
    }
  }

  pub(crate) fn set_display_mode(&self, mode: i32) {
    match u8::try_from(mode) {
      Ok(mode) => self.edits.borrow_mut().push(DemoChange::DisplayMode(mode)),
      Err(_) => log::warn!("the window asked for a display mode that does not exist: {mode}"),
    }
  }

  pub(crate) fn set_theme_mode(&self, mode: i32) {
    match u8::try_from(mode) {
      Ok(mode) => self.edits.borrow_mut().push(DemoChange::ThemeMode(mode)),
      Err(_) => log::warn!("the window asked for a theme that does not exist: {mode}"),
    }
  }

  /// Fills the window in or takes it out of the whole screen. The state is not involved: the size
  /// of this window is this window's business.
  pub(crate) fn toggle_fullscreen(&self) {
    let Some(ui) = self.ui.upgrade() else {
      return;
    };
    let window = ui.window();
    let wanted = !window.is_fullscreen();
    window.set_fullscreen(wanted);
    ui.set_is_fullscreen(wanted);
  }

  pub(crate) fn quit(&self) {
    if let Err(error) = slint::quit_event_loop() {
      log::warn!("the window will not close: {error}");
    }
  }

  pub(crate) fn connect_anonymous(&self, server_url: &SharedString) {
    self.host.request(DemoRequest::ConnectAnonymous {
      server_url: server_url.to_string(),
    });
  }

  pub(crate) fn save_data_source(&self, mode: i32, url: &SharedString) {
    match u8::try_from(mode) {
      Ok(mode) => self.host.request(DemoRequest::SaveDataSource {
        mode,
        url: url.to_string(),
      }),
      Err(_) => log::warn!("the window asked for a data source that does not exist: {mode}"),
    }
  }
}

/// Puts a state on the window. Every field of the state is one the window shows.
fn show(ui: &MainWindow, state: &DemoState) {
  ui.set_display_mode(i32::from(state.display_mode));
  ui.set_display_value(state.display_value.as_str().into());
  ui.set_theme_mode(i32::from(state.theme_mode));
  ui.set_source_mode(i32::from(state.source_mode));
  ui.set_source_url(state.source_url.as_str().into());
}
