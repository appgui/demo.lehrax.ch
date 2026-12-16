//! The window of the demo. On a desktop, `run_attached`: a window of a running demo, in a process
//! of its own, talking to it over a local socket (on Windows, a loopback port). On a phone, `run_with`: the core of the same
//! process. In a browser, `main`, which the page starts.
//!
//! All three show the same [`MainWindow`] and go through the same [`Host`], so what a person can
//! do is the same wherever the demo runs.

// A window behind a connection: a browser tab, or a desktop window of a running demo.
#[cfg(any(target_family = "wasm", all(any(unix, windows), not(target_os = "android"))))]
mod client;
#[cfg(any(target_family = "wasm", all(any(unix, windows), not(target_os = "android"))))]
mod connected;
mod host;
mod mirror;
#[cfg(not(target_family = "wasm"))]
mod native;

use std::rc::Rc;
use std::time::Duration;

use host::Host;
use mirror::Mirror;
use slint::ComponentHandle;

/// The code Slint generates is not ours to restructure, so the size lints skip it.
mod generated {
  #![allow(clippy::cognitive_complexity, clippy::too_many_lines, clippy::excessive_nesting)]

  slint::include_modules!();
}
pub use generated::*;

/// How often the window looks at what the demo has said, and sends what the person edited.
const TICK: Duration = Duration::from_millis(20);
/// How long a new window waits for the demo to welcome it.
#[cfg(all(any(unix, windows), not(target_os = "android")))]
const WELCOME_WITHIN: Duration = Duration::from_secs(5);

/// Shows a window of the demo that listens on `socket`, and blocks until it is closed or the demo
/// is gone. `app_id` is the name a desktop knows the app by (its desktop file without
/// `.desktop`), which makes the window show the installed icon and group with the app's
/// notifications.
#[cfg(all(any(unix, windows), not(target_os = "android")))]
pub fn run_attached(socket: &std::path::Path, app_id: &str) -> Result<(), String> {
  use appgui::platform::desktop::local_socket::{Attached, link::Kind};

  let attached =
    Attached::connect(socket, Kind::Visitor, "native window", client::VisitorClient::default())?;
  // The demo says who it is, and what the window needs to know to start.
  attached.wait(WELCOME_WITHIN, |client| client.welcomed())?;

  let host = Rc::new(connected::ConnectedHost {
    connection: attached.clone(),
  });
  let ui = MainWindow::new().map_err(|error| error.to_string())?;
  // Needs the windowing platform, which the window above brought up, and must come before the
  // window is shown.
  if let Err(error) = slint::set_xdg_app_id(app_id) {
    log::warn!("cannot set the application id: {error}");
  }
  // From now on the tray can bring this window back or close it.
  attached.follow(ui.as_weak());
  let _timer = wire(&ui, host);
  log::info!("window shown");
  ui.run().map_err(|error| error.to_string())
}

/// Shows the window of the core of this process, and blocks until it is closed. The windowing
/// backend must be set up before (on Android: by `appgui::platform::mobile::android::run`).
#[cfg(not(target_family = "wasm"))]
pub fn run_with(core: demo_monitor::Core) -> Result<(), slint::PlatformError> {
  let ui = MainWindow::new()?;
  let _timer = wire(&ui, Rc::new(native::LocalHost::new(core)));
  log::info!("window shown");
  ui.run()
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() -> Result<(), wasm_bindgen::JsValue> {
  let to_js = |error: slint::PlatformError| wasm_bindgen::JsValue::from_str(&error.to_string());

  appgui::platform::web::browser::init_log(demo_monitor::branding::IDENTITY.id);
  log::info!("page started");

  let browser =
    appgui::platform::web::browser::Browser::connect("browser", client::VisitorClient::default())?;
  let host = Rc::new(connected::ConnectedHost {
    connection: browser,
  });
  let ui = MainWindow::new().map_err(to_js)?;
  let timer = wire(&ui, host);
  ui.run().map_err(to_js)?;

  // In a browser `run` returns at once, but the window and the timer must live on.
  std::mem::forget((ui, timer));
  Ok(())
}

/// Connects the window to the demo. The returned timer drives everything: keep it alive for as
/// long as the window is shown.
fn wire(ui: &MainWindow, host: Rc<dyn Host>) -> slint::Timer {
  let mirror = Mirror::new(ui, host);
  mirror.start_language();

  ui.on_select_language({
    let mirror = Rc::clone(&mirror);
    move |index| mirror.select_language(index)
  });

  ui.on_set_display_mode({
    let mirror = Rc::clone(&mirror);
    move |mode| mirror.set_display_mode(mode)
  });
  ui.on_set_theme_mode({
    let mirror = Rc::clone(&mirror);
    move |mode| mirror.set_theme_mode(mode)
  });
  ui.on_toggle_fullscreen({
    let mirror = Rc::clone(&mirror);
    move || mirror.toggle_fullscreen()
  });
  ui.on_quit({
    let mirror = Rc::clone(&mirror);
    move || mirror.quit()
  });
  ui.on_connect_anonymous({
    let mirror = Rc::clone(&mirror);
    move |server_url| mirror.connect_anonymous(&server_url)
  });
  ui.on_save_data_source({
    let mirror = Rc::clone(&mirror);
    move |mode, url| mirror.save_data_source(mode, &url)
  });

  let timer = slint::Timer::default();
  timer.start(slint::TimerMode::Repeated, TICK, {
    let mirror = Rc::clone(&mirror);
    move || mirror.tick()
  });

  // Shows what the demo has right away, instead of after the first tick.
  mirror.tick();
  timer
}
