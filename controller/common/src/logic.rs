//! The demo's logic: what it keeps beside the shared state, and the reading that fills it.

use std::time::{Duration, Instant};

use appgui::core::{Answer, Logic, WeakCore};
use appgui::protocol::{ErrorCode, ProtocolError};

#[cfg(feature = "notification")]
use crate::branding::{ICONS, IDENTITY};

use crate::app::Demo;
use crate::app::{DemoReply, DemoRequest};
use crate::local;
use crate::remote;
use crate::settings::{self, Settings, Source};
use crate::state::{
  DISPLAY_MEMORY, DISPLAY_TEMPERATURE, DemoState, LOW_MEMORY_MIB, MAX_URL_CHARS, NO_VALUE,
  SOURCE_REMOTE,
};

/// The core of the demo, as the threads and the front-ends hold it.
pub type Core = appgui::core::Core<Monitor>;

/// How often the machine is read. The window shows a second-hand value; a tenth of a second keeps
/// the digits moving without asking much of the machine.
const TICK: Duration = Duration::from_millis(100);
/// A mebibyte, for the memory line.
const MIB: u64 = 1_048_576;

/// What the demo keeps beside the state every screen shows. It lives in the core, under the same
/// lock as the state, so a round of the reading and the state it produces change together.
#[derive(Debug)]
pub struct Monitor {
  /// The data source of the last run, and of this one until it is changed.
  pub settings: Settings,
  /// Whether the reading is under way, so that a second window asking for it starts nothing twice.
  pub started: bool,
  /// What the other machine last said, and `None` while the demo reads its own machine.
  pub station: Option<remote::Station>,
  /// The reading of the last round and the mode it belonged to, so that a mode the person picks is
  /// filled in at once instead of at the next round.
  pub last: Option<(u8, String)>,
}

impl Default for Monitor {
  fn default() -> Self {
    Self {
      settings: settings::load(),
      started: false,
      station: None,
      last: None,
    }
  }
}

impl Logic for Monitor {
  type App = Demo;

  fn request(core: &Core, by: &str, request: DemoRequest) -> Result<Answer<Demo>, ProtocolError> {
    match request {
      DemoRequest::Start => start(core, by),
      DemoRequest::SaveDataSource {
        mode,
        url,
      } => save_data_source(core, mode, &url),
      DemoRequest::ConnectAnonymous {
        server_url,
      } => sign_in(&server_url),
    }
  }
}

/// Takes the settings of the last run into the state and starts the reading. Idempotent: a second
/// window asking changes nothing, so several windows may ask.
fn start(core: &Core, by: &str) -> Result<Answer<Demo>, ProtocolError> {
  let settings = core.commit(|session| {
    if session.logic.started {
      None
    } else {
      session.logic.started = true;
      session.state.source_mode = session.logic.settings.source.code();
      session.state.source_url = session.logic.settings.remote_url.clone();
      Some(session.logic.settings.clone())
    }
  });
  let Some(settings) = settings else {
    log::debug!("{by} asked for the reading, which is already running");
    return Ok(Answer::ok());
  };
  log::info!(
    "the demo reads {}",
    match settings.source {
      Source::Local => "this machine".to_owned(),
      Source::Remote => format!("the machine at {}", settings.remote_url),
    }
  );
  spawn(core, "demo reading", read_machine)?;
  spawn(core, "demo remote", poll_machine)?;
  Ok(Answer::ok())
}

/// Runs `work` on a thread of its own, so that a request is never held up by the machine.
fn spawn(
  core: &Core,
  name: &'static str,
  work: fn(WeakCore<Monitor>),
) -> Result<(), ProtocolError> {
  let weak = core.downgrade();
  std::thread::Builder::new()
    .name(name.to_owned())
    .spawn(move || work(weak))
    .map(|_| ())
    .map_err(|e| ProtocolError::new(ErrorCode::Internal, format!("cannot start {name}: {e}")))
}

/// The thread that keeps the state up to date, one [`TICK`] at a time.
fn read_machine(core: WeakCore<Monitor>) {
  let mut memory = local::Memory::new();
  let mut was_low = false;
  loop {
    let Some(core) = core.upgrade() else {
      // The instance is over; nothing is left to tell.
      return;
    };
    let free = memory.free_bytes();
    if went_low(free, was_low) {
      notify("Low Memory Warning", &format!("Available RAM: {}", free / MIB));
    }
    was_low = free < LOW_MEMORY_MIB * MIB;
    core.update(|session| {
      let value = reading_of(session.state, session.logic, free);
      let now = (session.state.display_mode, value.clone());
      if session.logic.last.as_ref() == Some(&now) {
        return None;
      }
      session.logic.last = Some(now);
      session.state.display_value = value;
      Some(())
    });
    std::thread::sleep(TICK);
  }
}

/// The thread that asks the other machine, one [`remote::INTERVAL`] at a time.
fn poll_machine(core: WeakCore<Monitor>) {
  let agent = remote::agent();
  loop {
    let Some(core) = core.upgrade() else {
      return;
    };
    let asked = Instant::now();
    let (address, wanted) = core.read(|state, monitor| {
      let wanted = monitor.started
        && state.source_mode == SOURCE_REMOTE
        && !state.source_url.trim().is_empty();
      (state.source_url.clone(), wanted)
    });
    let station = if wanted {
      match remote::fetch(&agent, &address) {
        Ok(station) => Some(station),
        Err(error) => {
          // A machine that is off is not an emergency; the reading it stands for becomes `--`.
          log::debug!("{error}");
          None
        }
      }
    } else {
      None
    };
    // Nothing is answered here: the reading above fills the state, and a station that says the same
    // as the last one changes nothing on screen.
    core.update(|session| {
      session.logic.station = station;
      // Nothing on screen comes straight from the station, so nothing is announced.
      None::<()>
    });
    if let Some(remaining) = remote::INTERVAL.checked_sub(asked.elapsed()) {
      std::thread::sleep(remaining);
    }
  }
}

/// Reads another machine from now on, and keeps it for the next run.
fn save_data_source(core: &Core, mode: u8, url: &str) -> Result<Answer<Demo>, ProtocolError> {
  let source = Source::from_code(mode);
  let url = url.trim();
  if url.is_empty() {
    return Err(ProtocolError::new(
      ErrorCode::BadRequest,
      "an address of another machine cannot be empty",
    ));
  }
  if url.chars().count() > MAX_URL_CHARS {
    return Err(ProtocolError::new(
      ErrorCode::BadRequest,
      "an address of another machine is too long",
    ));
  }
  let settings = core.commit(|session| {
    session.state.source_mode = source.code();
    session.state.source_url = url.to_owned();
    session.logic.settings.source = source;
    session.logic.settings.remote_url = url.to_owned();
    // The reading on screen belongs to the machine the demo was reading until now.
    session.logic.station = None;
    session.logic.last = None;
    session.logic.settings.clone()
  });
  // Outside the lock: writing a file while the whole instance waits is not the core's business.
  if let Err(error) = settings::save(&settings) {
    log::warn!("the data source cannot be kept for the next run: {error}");
  }
  log::info!(
    "the demo reads {}",
    match source {
      Source::Local => "this machine".to_owned(),
      Source::Remote => format!("the machine at {url}"),
    }
  );
  Ok(Answer::ok())
}

/// Signs in without a password against `server_url`.
///
/// This runs on the thread of the connection that asked, so the wait of a slow server leaves the
/// rest of the demo alone. The identifiers the server gives are handed back to that screen only.
fn sign_in(server_url: &str) -> Result<Answer<Demo>, ProtocolError> {
  match crate::login::anonymous(server_url) {
    Ok(session) => {
      log::info!("signed in");
      Ok(Answer::reply(DemoReply::SignedIn {
        session_uuid: session.session_uuid,
        user_uuid: session.user_uuid,
      }))
    }
    Err(error) => {
      log::warn!("the sign-in did not work: {error}");
      Err(ProtocolError::new(ErrorCode::Unavailable, &error))
    }
  }
}

/// Whether the memory went below the line this round, which is the moment to say so.
fn went_low(free: u64, was_low: bool) -> bool {
  free < LOW_MEMORY_MIB * MIB && !was_low
}

/// The reading of the mode on screen, already formatted for people.
fn reading_of(state: &DemoState, monitor: &Monitor, free: u64) -> String {
  match Source::from_code(state.source_mode) {
    Source::Local => match state.display_mode {
      DISPLAY_TEMPERATURE => local::temperature(),
      DISPLAY_MEMORY => local::memory_text(free),
      _ => local::uptime(),
    },
    Source::Remote => {
      let said = monitor.station.as_ref();
      let raw = said_of;
      match state.display_mode {
        DISPLAY_TEMPERATURE => warm(raw(said.and_then(|s| s.cpu_temperature_c.as_ref()))),
        DISPLAY_MEMORY => raw(said.and_then(|s| s.ram_free.as_ref())).to_owned(),
        _ => raw(said.and_then(|s| s.uptime.as_ref())).to_owned(),
      }
    }
  }
}

/// What the other machine said about one thing, and `NO_VALUE` when it said nothing.
fn said_of(found: Option<&String>) -> &str {
  found.map(String::as_str).unwrap_or(NO_VALUE)
}

/// A temperature as the other machine sent it, with the degree the machine did not send.
fn warm(raw: &str) -> String {
  if raw.is_empty() || raw == NO_VALUE {
    NO_VALUE.to_owned()
  } else if raw.ends_with('C') {
    raw.to_owned()
  } else {
    format!("{raw}°C")
  }
}

/// Says the same words in the log always, and shows them to the person where the app may.
fn notify(summary: &str, body: &str) {
  log::warn!("{summary}: {body}");
  #[cfg(feature = "notification")]
  tell(summary, body);
}

#[cfg(feature = "notification")]
fn tell(summary: &str, body: &str) {
  let Some(icon) = ICONS.tray_png.or(ICONS.window_png) else {
    log::debug!("no icon to show with the notification");
    return;
  };
  let sender = appgui::notification::Sender {
    name: IDENTITY.name.unwrap_or(IDENTITY.id),
    desktop_entry: IDENTITY.id,
    icon_png: icon,
  };
  if let Err(error) = appgui::notification::notify(&sender, summary, body) {
    log::warn!("the notification could not be shown: {error}");
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_warning_is_said_once_at_the_crossing_and_not_again() {
    let plenty = 4_000 * MIB;
    let scarce = LOW_MEMORY_MIB * MIB - 1;
    assert!(!went_low(plenty, false), "a machine with memory is not a warning");
    assert!(went_low(scarce, false), "the first round below the line is");
    assert!(!went_low(scarce, true), "and it is not said every round after");
    assert!(!went_low(plenty, true), "memory coming back is not a warning");
    // The next round below the line is a crossing after all, and is said again.
    assert!(went_low(scarce, false), "a machine that filled up warns again");
    assert!(!went_low(LOW_MEMORY_MIB * MIB, false), "the line itself is not below it");
  }

  #[test]
  fn a_mode_that_was_not_asked_for_shows_the_uptime() {
    let state = DemoState {
      display_mode: 200,
      ..DemoState::default()
    };
    let monitor = Monitor::default();
    assert_eq!(reading_of(&state, &monitor, 0), local::uptime());
  }

  #[test]
  fn a_machine_that_says_nothing_shows_no_reading() {
    let monitor = Monitor {
      station: Some(remote::Station {
        uptime: None,
        cpu_temperature_c: Some("--".into()),
        ram_free: Some("1GB 2MB".into()),
      }),
      ..Monitor::default()
    };
    let mut state = DemoState {
      source_mode: SOURCE_REMOTE,
      ..DemoState::default()
    };
    assert_eq!(reading_of(&state, &monitor, 0), NO_VALUE, "no uptime was said");
    assert_eq!(reading_of(&state, &monitor, 0), NO_VALUE);
    state.display_mode = DISPLAY_TEMPERATURE;
    assert_eq!(reading_of(&state, &monitor, 0), NO_VALUE, "the machine said --");
    state.display_mode = DISPLAY_MEMORY;
    assert_eq!(reading_of(&state, &monitor, 0), "1GB 2MB");
  }

  #[test]
  fn a_degree_is_added_once() {
    assert_eq!(warm("42.5"), "42.5°C");
    assert_eq!(warm("42.5C"), "42.5C");
    assert_eq!(warm("42.5°C"), "42.5°C");
    assert_eq!(warm(""), NO_VALUE);
    assert_eq!(warm(NO_VALUE), NO_VALUE);
  }

  #[test]
  fn a_machine_that_is_off_leaves_the_reading_to_the_next_round() {
    let monitor = Monitor {
      station: None,
      ..Monitor::default()
    };
    let state = DemoState {
      source_mode: SOURCE_REMOTE,
      ..DemoState::default()
    };
    assert_eq!(reading_of(&state, &monitor, 0), NO_VALUE);
  }
}
