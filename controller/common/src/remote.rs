//! Reading another machine over HTTP, the way the demo always has.

use std::time::Duration;

use serde::Deserialize;

/// How long a single read may take, so that a machine that stopped answering cannot slow the demo
/// down. Two seconds is the whole budget of one round of the poll.
pub const TIMEOUT: Duration = Duration::from_secs(2);
/// How often the other machine is asked, when it is asked at all.
pub const INTERVAL: Duration = Duration::from_secs(1);

/// An agent with [`TIMEOUT`] on every call, made once and reused: the connections are kept alive,
/// which is what makes a one-second round of the poll cheap.
pub fn agent() -> ureq::Agent {
  ureq::AgentBuilder::new().timeout(TIMEOUT).build()
}

/// What the other machine says about itself, from `GET {address}/`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Station {
  pub uptime: Option<String>,
  pub cpu_temperature_c: Option<String>,
  pub ram_free: Option<String>,
}

/// The whole body. `station` is absent, or empty, on a machine that has nothing to say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Report {
  #[serde(default)]
  pub station: Option<Station>,
}

/// Asks `address` once and hands back what it says about itself.
///
/// The address is used as it comes: the demo only appends a path, it does not decide where to go.
pub fn fetch(agent: &ureq::Agent, address: &str) -> Result<Station, String> {
  let url = format!("{}/", address.trim_end_matches('/'));
  let report: Report = agent
    .get(&url)
    .call()
    .map_err(|error| format!("the machine at {address} did not answer: {error}"))?
    .into_json()
    .map_err(|error| format!("the machine at {address} answered something else: {error}"))?;
  Ok(report.station.unwrap_or_default())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_body_without_station_is_not_an_error() {
    let report: Report = serde_json::from_str("{}").unwrap();
    assert_eq!(report.station, None);
  }

  #[test]
  fn a_reading_the_machine_left_out_is_none_and_not_a_gap() {
    let station: Station =
      serde_json::from_str(r#"{"uptime":"01:00:00:00","ram_free":null}"#).unwrap();
    assert_eq!(station.uptime.as_deref(), Some("01:00:00:00"));
    assert_eq!(station.cpu_temperature_c, None);
    assert_eq!(station.ram_free, None);
  }

  #[test]
  fn a_machine_that_cannot_be_reached_is_an_error_that_says_where_it_asked() {
    // `.invalid` never resolves, so this needs no machine of its own.
    let error = fetch(&agent(), "https://demo.invalid/").expect_err("no machine is there");
    assert!(error.contains("demo.invalid"), "{error}");
  }
}
