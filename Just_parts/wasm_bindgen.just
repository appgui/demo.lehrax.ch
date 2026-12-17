#!/usr/bin/env -S just --justfile
# The wasm target, and the wasm-bindgen CLI that matches Cargo.lock. Imported by the framework's
# Justfile and by app.just.

wasm_target := "wasm32-unknown-unknown"

# Prints the path of a wasm-bindgen CLI that matches the version in Cargo.lock.
[script]
_web_tools:
  #!/usr/bin/env sh
  # Takes the one on PATH (the nix shell has it), else installs one into .tools (git-ignored).
  # Chatter goes to stderr.
  cargo fetch --locked --target {{wasm_target}} >&2
  version=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
  for tool in "$(command -v wasm-bindgen || true)" .tools/bin/wasm-bindgen; do
    [ -x "$tool" ] || continue
    if [ "$("$tool" --version | cut -d' ' -f2)" = "$version" ]; then
      echo "$tool"
      exit 0
    fi
  done
  echo "Installing wasm-bindgen-cli $version ..." >&2
  cargo install wasm-bindgen-cli --version "$version" --root .tools --locked >&2
  echo .tools/bin/wasm-bindgen
