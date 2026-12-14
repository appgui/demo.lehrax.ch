//! The [`Host`] of a window in the same process as its demo, which is a phone.
//!
//! There is no socket to cross, so the window subscribes to the core and edits it directly. A
//! request that blocks (signing in, keeping a data source) goes to a thread of its own, so that
//! the window keeps drawing while it is under way.

use std::sync::mpsc::{Receiver, Sender};

use appgui::core::{Logic, SubscriberId};
use appgui::ui::client::sentence;
use demo_monitor::{Core, DemoChange, DemoRequest, Monitor, Snapshot};

use crate::host::Host;

/// Who the core is told this window is.
const NAME: &str = "demo window";

pub(crate) struct LocalHost {
  core: Core,
  /// This window's place among the subscribers, so that its edits are its own.
  id: SubscriberId,
  snapshots: Receiver<Snapshot>,
}

impl LocalHost {
  pub(crate) fn new(core: Core) -> Self {
    let (sender, snapshots) = std::sync::mpsc::channel();
    let subscriber = sender.clone();
    let id = core.subscribe(NAME, move |snapshot| send(&subscriber, snapshot));
    // The state as it is now, so that the window has something to show before the first change.
    send(&sender, &core.snapshot());
    // Nothing reads the machine until somebody asks it to, and a window is the somebody.
    if let Err(error) = Monitor::request(&core, NAME, DemoRequest::Start) {
      log::warn!("{}", sentence(&error.message));
    }
    Self {
      core,
      id,
      snapshots,
    }
  }
}

impl Host for LocalHost {
  fn poll(&self) -> Vec<Snapshot> {
    let mut snapshots = Vec::new();
    while let Ok(snapshot) = self.snapshots.try_recv() {
      snapshots.push(snapshot);
    }
    snapshots
  }

  fn patch(&self, changes: Vec<DemoChange>) -> Option<Snapshot> {
    Some(self.core.change_state(self.id, &changes))
  }

  fn request(&self, request: DemoRequest) {
    let core = self.core.clone();
    let started = std::thread::Builder::new().name("demo request".into()).spawn(move || {
      if let Err(error) = Monitor::request(&core, NAME, request) {
        log::warn!("{}", sentence(&error.message));
      }
    });
    if let Err(error) = started {
      log::warn!("cannot ask the demo for anything now: {error}");
    }
  }
}

impl Drop for LocalHost {
  fn drop(&mut self) {
    self.core.unsubscribe(self.id);
  }
}

/// Hands a snapshot to the window. The core is locked while this runs and must not be entered
/// again, so all that can be done is to put it in the channel. The channel is unbounded and never
/// full; an error means the window is gone.
fn send(sender: &Sender<Snapshot>, snapshot: &Snapshot) {
  if let Err(error) = sender.send(snapshot.clone()) {
    log::debug!("the window has gone: {error}");
  }
}
