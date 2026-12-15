fn main() {
  // What a rebuild must notice: the UI itself, the messages it speaks and the window icon.
  for path in ["src", "../slint", "../../../Cargo.lock", "../../../assets/icon_window.png"] {
    println!("cargo:rerun-if-changed={path}");
  }
  app_build::build_date();
  // The demo has no translations of its own.
  app_build::compile_ui("../slint/client.slint", None);
}
