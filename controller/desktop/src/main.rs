//! demo: what this application is made of. The process itself is the framework's
//! (`appgui::platform::desktop`).

use appgui::platform::desktop::{Application, RunWindow};

/// `VISITOR_PAGES`, embedded by build.rs.
mod pages {
  include!(concat!(env!("OUT_DIR"), "/pages.rs"));
}

#[cfg(all(any(unix, windows), feature = "ui_client_native"))]
const VISITOR_WINDOW: Option<RunWindow> =
  Some(|socket| ui_client::run_attached(socket, demo_monitor::branding::IDENTITY.id));
#[cfg(not(all(any(unix, windows), feature = "ui_client_native")))]
const VISITOR_WINDOW: Option<RunWindow> = None;

fn main() {
  appgui::platform::desktop::run(Application {
    identity: &demo_monitor::branding::IDENTITY,
    icons: demo_monitor::branding::ICONS,
    log_targets: demo_monitor::branding::LOG_TARGETS,
    logic: demo_monitor::Monitor::default(),
    visitor_window: VISITOR_WINDOW,
    admin_window: None,
    visitor_pages: cfg!(feature = "ui_client_web").then_some(pages::VISITOR_PAGES),
    admin_pages: None,
  });
}
