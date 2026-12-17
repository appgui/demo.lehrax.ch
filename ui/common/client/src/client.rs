//! The window's side of the protocol: what it asks of the demo, and what it makes of the answers.
//!
//! There is no connection in here, only the bookkeeping of one, so that it can be tested without
//! a socket. What carries it is a [`Transport`](appgui::ui::client::Transport): a desktop
//! window's local socket, or a browser's WebSocket.

use appgui::protocol::{Event, Reply, Request, ServerMessage};
use appgui::ui::client::{Client, Wire, sentence};
use demo_monitor::{Demo, DemoChange, DemoReply, DemoRequest, Snapshot};

/// What an unanswered request was for, so that its answer can be put to use.
pub(crate) enum Pending {
  /// A request to start reading; its answer is nothing but the state that follows.
  Start,
  /// An edit of the state, answered with the state after it.
  SetState,
  /// A data source to keep, answered with the state after it.
  SaveDataSource,
  /// A sign-in, answered with `SignedIn` or with an error.
  ConnectAnonymous,
}

#[derive(Default)]
pub(crate) struct VisitorClient {
  wire: Wire<Demo, Pending>,
  /// Whether the demo has welcomed this window: until then nothing may be sent but the hello.
  welcomed: bool,
  /// The `rev` of the newest snapshot taken, which a reconnected window starts over from.
  newest: Option<u64>,
  /// The snapshot the window has not taken yet. Only the newest of them is of any use.
  snapshots: Vec<Snapshot>,
}

impl VisitorClient {
  /// The snapshots that arrived since the last call.
  pub(crate) fn poll(&mut self) -> Vec<Snapshot> {
    std::mem::take(&mut self.snapshots)
  }

  /// Whether the demo has said who it is.
  #[cfg_attr(target_family = "wasm", allow(dead_code))]
  pub(crate) fn welcomed(&self) -> bool {
    self.welcomed
  }

  /// Sends edits of the state. Whether they were sent is of no interest: the state comes back
  /// either way, and a window with no connection has none to come back.
  pub(crate) fn patch(&mut self, changes: Vec<DemoChange>) {
    self.send(
      Request::SetState {
        changes,
      },
      Pending::SetState,
    );
  }

  pub(crate) fn request(&mut self, request: DemoRequest) {
    let tag = match &request {
      DemoRequest::Start => Pending::Start,
      DemoRequest::SaveDataSource {
        ..
      } => Pending::SaveDataSource,
      DemoRequest::ConnectAnonymous {
        ..
      } => Pending::ConnectAnonymous,
    };
    self.send(Request::App(request), tag);
  }

  fn send(&mut self, request: Request<Demo>, tag: Pending) {
    if !self.wire.send(request, tag) {
      log::debug!("nothing was sent: this window is not connected");
    }
  }

  /// Keeps the newest of the snapshots that have arrived, and forgets the ones an older window
  /// already had. A window that has seen `rev` 7 is not interested in `rev` 5.
  fn take_snapshot(&mut self, snapshot: Snapshot) {
    if self.newest.is_some_and(|newest| snapshot.rev <= newest) {
      return;
    }
    self.newest = Some(snapshot.rev);
    self.snapshots = vec![snapshot];
  }

  fn on_reply(&mut self, reply: Reply<Demo>) {
    match reply {
      Reply::Welcome {
        snapshot,
        ..
      } => {
        self.welcomed = true;
        // A new instance counts from `rev` 0 again, whatever this window saw before.
        self.newest = None;
        self.snapshots.clear();
        self.take_snapshot(snapshot);
        // Nothing reads the machine until somebody asks it to. A window asks the moment it is
        // welcomed, so that opening one is enough to see a value.
        self.request(DemoRequest::Start);
      }
      Reply::State(snapshot) => self.take_snapshot(snapshot),
      // The identifiers name the session on the other machine. The demo does not use them, and
      // does not write them down: a log is read by more people than a window.
      Reply::App(DemoReply::SignedIn {
        ..
      }) => log::info!("signed in"),
      Reply::Error(error) => log::warn!("{}", sentence(&error.message)),
      // The rest is for a front-end that shows a device, a log or the printers. The demo has none.
      Reply::Ok
      | Reply::Printers {
        ..
      }
      | Reply::Log {
        ..
      }
      | Reply::Metrics(_)
      | Reply::Device(_)
      | Reply::Config {
        ..
      }
      // Logging in is not part of the demo: these answer requests it never makes.
      | Reply::Access(_)
      | Reply::Challenge(_)
      | Reply::Session(_)
      | Reply::Sessions {
        ..
      } => {}
    }
  }
}

impl Client for VisitorClient {
  type App = Demo;
  type Tag = Pending;

  fn wire(&mut self) -> &mut Wire<Demo, Pending> {
    &mut self.wire
  }

  fn message(&mut self, message: ServerMessage<Demo>, _tag: Option<Pending>) {
    match message {
      ServerMessage::Reply(reply) => self.on_reply(reply),
      ServerMessage::Event(Event::State(snapshot)) => self.take_snapshot(snapshot),
      // The tray's toggle is the transport's business, and the log is not shown here.
      ServerMessage::Event(_) => {}
    }
  }

  fn closed(&mut self) {
    self.welcomed = false;
    self.newest = None;
    log::warn!("the demo is gone");
  }
}
