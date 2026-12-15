fn main() {
  // What a rebuild must notice: the UI itself, its texts and the window icon.
  for path in [
    "src",
    "../slint",
    "../../../translations",
    "../../../Cargo.lock",
    "../../../assets/icon_window.png",
  ] {
    println!("cargo:rerun-if-changed={path}");
  }
  app_build::build_date();
  app_build::compile_ui("../slint/client.slint", Some("../../../translations"));
}
