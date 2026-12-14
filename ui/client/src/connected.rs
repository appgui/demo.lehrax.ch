//! The [`Host`] of a window whose demo is on the other end of a connection.
//!
//! A desktop window reaches its demo over a local socket, a browser tab over a WebSocket; both
//! arrive as a [`Transport`], and both are the same from here. Nothing comes back at once, so
//! [`Host::patch`] answers `None` and the state follows as an event.

use appgui::ui::client::Transport;
use demo_monitor::{DemoChange, DemoRequest, Snapshot};

use crate::client::VisitorClient;
use crate::host::Host;

pub(crate) struct ConnectedHost<T: Transport<VisitorClient>> {
  pub(crate) connection: T,
}

impl<T: Transport<VisitorClient>> Host for ConnectedHost<T> {
  fn poll(&self) -> Vec<Snapshot> {
    self.connection.with(VisitorClient::poll)
  }

  fn patch(&self, changes: Vec<DemoChange>) -> Option<Snapshot> {
    self.connection.with(|client| client.patch(changes));
    None
  }

  fn request(&self, request: DemoRequest) {
    self.connection.with(|client| client.request(request));
  }
}
