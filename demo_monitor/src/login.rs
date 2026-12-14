//! Signing in without a password, against a server that hands out anonymous tokens.
//!
//! Two calls, as the demo has always made them: `GET {address}/` asks for a token, then
//! `POST {address}/` trades that token for a session. Neither identifier nor token is logged.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How long a single call may take. The sign-in happens on the thread of the connection that asked
/// for it, so a slow server only leaves that one screen waiting.
pub const TIMEOUT: Duration = Duration::from_secs(5);

/// The identifiers a server gives a signed-in visitor. The demo does not use them; it only hands
/// them to the screen that asked, which may want them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
  pub session_uuid: String,
  pub user_uuid: String,
}

/// What a server answers on `GET {address}/`.
#[derive(Debug, Deserialize)]
struct Health {
  anonymous_token: Option<String>,
}

/// What the demo sends on `POST {address}/`.
#[derive(Debug, Serialize)]
struct SignIn {
  token: String,
}

fn agent() -> ureq::Agent {
  ureq::AgentBuilder::new().timeout(TIMEOUT).build()
}

/// Asks `address` for an anonymous token and trades it for a session.
///
/// An empty address is refused here, so that the caller never sends a request to nowhere.
pub fn anonymous(address: &str) -> Result<Session, String> {
  let address = address.trim();
  if address.is_empty() {
    return Err("no address to sign in at".to_owned());
  }
  let base = address.trim_end_matches('/');
  let agent = agent();

  let health: Health = agent
    .get(&format!("{base}/"))
    .call()
    .map_err(|error| format!("the server at {address} did not answer: {error}"))?
    .into_json()
    .map_err(|error| format!("the server at {address} did not answer a health check: {error}"))?;
  let token = health
    .anonymous_token
    .filter(|token| !token.trim().is_empty())
    .ok_or_else(|| format!("the server at {address} does not hand out anonymous tokens"))?;

  let session: Session = agent
    .post(&format!("{base}/"))
    .send_json(SignIn {
      token,
    })
    .map_err(|error| format!("the server at {address} refused the sign-in: {error}"))?
    .into_json()
    .map_err(|error| {
      format!("the server at {address} answered the sign-in with something else: {error}")
    })?;
  if session.session_uuid.trim().is_empty() || session.user_uuid.trim().is_empty() {
    return Err(format!("the server at {address} signed nobody in"));
  }
  Ok(session)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_empty_address_is_refused_without_a_request() {
    for address in ["", "   "] {
      let error = anonymous(address).expect_err("nothing to ask");
      assert!(error.contains("no address"), "{error}");
    }
  }

  #[test]
  fn a_server_that_is_not_there_is_an_error_that_says_where_it_asked() {
    let error = anonymous("https://demo.invalid/").expect_err("no server is there");
    assert!(error.contains("demo.invalid"), "{error}");
  }

  #[test]
  fn a_session_needs_both_identifiers_to_mean_anything() {
    let session: Session = serde_json::from_str(r#"{"session_uuid":"s","user_uuid":"u"}"#).unwrap();
    assert_eq!(
      session,
      Session {
        session_uuid: "s".into(),
        user_uuid: "u".into()
      }
    );
  }
}
