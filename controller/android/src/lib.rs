//! The Android package of the demo: what this application is made of. The app itself (lifecycle,
//! permissions, files) is the framework's `appgui::platform::mobile::android`.

#![cfg(target_os = "android")]

use appgui::platform::mobile::android::{AndroidApp, Application, Window};

/// `VISITOR_PAGES`, embedded by build.rs.
mod pages {
  include!(concat!(env!("OUT_DIR"), "/pages.rs"));
}

/// The whole of the demo's window: it is the core's own process, so there is nothing to hand over
/// but the core. It ends when the window is closed, which ends the app.
fn window(core: demo_monitor::Core, _window: Window) -> Result<(), String> {
  ui_client::run_with(core).map_err(|error| error.to_string())
}

/// Called by Android, on a thread of its own, when the activity starts. Returns when it ends.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
  // A phone has no home of its own: the settings live in the app's own directory, and have to be
  // found before the first core is made (the framework's `run` makes it).
  demo_monitor::set_settings_dir(app.internal_data_path());
  appgui::platform::mobile::android::run(
    app,
    Application {
      identity: &demo_monitor::branding::IDENTITY,
      log_targets: demo_monitor::branding::LOG_TARGETS,
      logic: demo_monitor::Monitor::default,
      window,
      visitor_pages: cfg!(feature = "ui_client_web").then_some(pages::VISITOR_PAGES),
      admin_pages: None,
    },
  );
}
