//! What the demo adds to the protocol: its own requests and replies.
//!
//! The state a screen shows is edited with the framework's `SetState` (see [`DemoChange`]), so the
//! requests here are only the things the state cannot do: starting the reading, keeping the data
//! source and signing in.

use appgui::protocol::{App, AppRequest, Permission};
use serde::{Deserialize, Serialize};

use crate::state::DemoState;

/// The demo, as the framework's types want an application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Demo;

impl App for Demo {
  type State = DemoState;
  type Request = DemoRequest;
  type Reply = DemoReply;
}

/// A request only the demo has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DemoRequest {
  /// Reads the machine and keeps the state up to date from now on, and takes the data source of
  /// the last run into the state. A screen sends this when it comes up; a second one changes
  /// nothing, so several windows may ask.
  Start,
  /// Reads another machine from now on. `mode` is `SOURCE_LOCAL` or `SOURCE_REMOTE`, `url` the
  /// address of that machine. Kept in the settings of the app, so the next run starts with it.
  SaveDataSource {
    mode: u8,
    url: String,
  },
  /// Signs in without a password against `server_url`, the address of a server that hands out
  /// anonymous tokens.
  ConnectAnonymous {
    server_url: String,
  },
}

impl AppRequest for DemoRequest {
  /// All of it is what a visitor may do: the demo has nothing to hide behind. The match is
  /// exhaustive on purpose, so that a new request cannot be added without deciding who may send it.
  fn needs(&self) -> &'static [Permission] {
    match self {
      DemoRequest::Start
      | DemoRequest::SaveDataSource {
        ..
      }
      | DemoRequest::ConnectAnonymous {
        ..
      } => &[Permission::Visit],
    }
  }
}

/// A reply only the demo has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DemoReply {
  /// The sign-in worked. The identifiers name the session on that server; the demo does not use
  /// them, and does not show or log them.
  SignedIn {
    session_uuid: String,
    user_uuid: String,
  },
}

pub type Request = appgui::protocol::Request<Demo>;
pub type Reply = appgui::protocol::Reply<Demo>;
pub type Event = appgui::protocol::Event<Demo>;
pub type ServerMessage = appgui::protocol::ServerMessage<Demo>;
pub type ClientEnvelope = appgui::protocol::ClientEnvelope<Demo>;
pub type ServerEnvelope = appgui::protocol::ServerEnvelope<Demo>;
pub type Snapshot = appgui::protocol::Snapshot<DemoState>;

#[cfg(test)]
mod tests {
  use super::*;
  use appgui::protocol::{Role, ServerEnvelope};

  #[test]
  fn every_request_round_trips_and_is_a_visitors_to_send() {
    let requests = [
      DemoRequest::Start,
      DemoRequest::SaveDataSource {
        mode: crate::state::SOURCE_REMOTE,
        url: "https://example.invalid/".into(),
      },
      DemoRequest::ConnectAnonymous {
        server_url: "https://example.invalid/".into(),
      },
    ];
    for request in requests {
      let request = Request::App(request.clone());
      let json = ClientEnvelope::new(1, request.clone()).to_json().unwrap();
      assert_eq!(ClientEnvelope::from_json(&json).unwrap().body, request, "{json}");
      assert!(request.allowed_for(Role::Visitor), "{json}");
      assert!(request.allowed_for(Role::Admin), "{json}");
      assert!(!request.allowed_for(Role::Observer), "{json}");
    }
  }

  #[test]
  fn a_reply_travels_as_it_is_written_here() {
    let reply = ServerEnvelope::reply_to(
      1,
      2,
      ServerMessage::Reply(Reply::App(DemoReply::SignedIn {
        session_uuid: "s".into(),
        user_uuid: "u".into(),
      })),
    );
    let json = r#"{"v":1,"id":2,"re":1,"body":{"kind":"reply","data":{"type":"signed_in","session_uuid":"s","user_uuid":"u"}}}"#;
    assert_eq!(reply.to_json().unwrap(), json);
    assert_eq!(ServerEnvelope::from_json(json).unwrap(), reply);
  }
}
