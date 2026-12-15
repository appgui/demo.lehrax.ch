use appgui_build::{Desktop, Pages};

fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  let enabled = |feature: &str| std::env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();

  // The web UI. Its icons and wasm bundle are made by the `just` build recipes.
  appgui_build::pages(&[Pages {
    table: "VISITOR_PAGES",
    folder: enabled("UI_CLIENT_WEB").then_some("../../ui/web/client"),
    bundle: enabled("UI_CLIENT_WEB").then_some("../../target/web_pkg/client"),
  }]);

  appgui_build::desktop_binary(&Desktop {
    windows: enabled("UI_CLIENT_NATIVE"),
    windows_icon: Some("../../assets/icon.ico"),
    title: "demo",
  });
}
