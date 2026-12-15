use appgui_build::Pages;

fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  let enabled = |feature: &str| std::env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();
  // Only the package for a phone embeds them; elsewhere this library is empty.
  let android = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "android");

  appgui_build::pages(&[Pages {
    table: "VISITOR_PAGES",
    folder: (android && enabled("UI_CLIENT_WEB")).then_some("../../ui/web/client"),
    bundle: (android && enabled("UI_CLIENT_WEB")).then_some("../../target/web_pkg/client"),
  }]);
}
