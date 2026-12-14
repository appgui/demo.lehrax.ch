//! What the window needs from the demo behind it, whatever carries the connection.
//!
//! A desktop window, a browser tab and a phone all show the same state, and none of them knows
//! how it reaches them. The [`Host`] is that difference, in three calls: what has arrived, an
//! edit of the state, and a request the state cannot do.

use demo_monitor::{DemoChange, DemoRequest, Snapshot};

pub trait Host {
  /// Everything the demo has said since the last call, oldest first. Empty when nothing has.
  fn poll(&self) -> Vec<Snapshot>;

  /// Sends edits of the state. `Some` where the answer comes back at once, which an instance in
  /// this process does; a window behind a connection is told when the answer arrives.
  fn patch(&self, changes: Vec<DemoChange>) -> Option<Snapshot>;

  /// Asks for something the state cannot do: starting the reading, keeping the data source,
  /// signing in. The answer arrives as a state change or nowhere at all, and is logged here.
  fn request(&self, request: DemoRequest);
}
