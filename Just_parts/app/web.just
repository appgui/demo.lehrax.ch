#!/usr/bin/env -S just --justfile
# The web (ui/web/<ui>/): the wasm bundles of the UIs, built for the app to embed and serve,
# or as a static bundle for any file host (`just release web`). Imported by app.just.

web_bundle_dir := "target/web_bundle"

# Where the wasm bundles are built, one folder a UI. The pages embed them from here and serve them
# as /pkg/, so nothing built lives among the sources.
web_pkg_dir := "target/web_pkg"

# Builds the crate `ui_<ui>` for the browser into target/web_pkg/<ui>, which the app embeds.
[script]
_web_pkg $ui:
  #!/usr/bin/env sh
  wasm_bindgen=$('{{just_executable}}' _web_tools)
  echo "Building web bundle for ui_$ui"
  cargo build -p "ui_$ui" --release --target {{wasm_target}}
  "$wasm_bindgen" --target web --out-dir "{{web_pkg_dir}}/$ui" --out-name "ui_$ui" \
    "target/{{wasm_target}}/release/ui_$ui.wasm"

# The bundles the capabilities in `features` ask for.
[script]
_web_pkgs $features:
  #!/usr/bin/env sh
  for ui in $('{{just_executable}}' _web_uis); do
    case " $features " in *" ui_${ui}_web "*) just _web_pkg "$ui" ;; esac
  done

# The visitor UI as plain static files in target/web_bundle, for a CDN or any file server.
[script]
_web $verb: _icons
  #!/usr/bin/env sh
  # No app is needed to host it. The page only shows the UI: it connects to a running core that is
  # named in the address, e.g. https://cdn.example/?server=192.168.1.20:8080 (the page's own host
  # if none). Browsers allow ws:// only from http:// pages, so a https page needs an instance
  # behind wss://. The core also refuses pages it did not serve itself (platform_web,
  # `origin_allowed`).
  page={{pages_dir}}/client
  [ -f "$page/index.html" ] || { echo "just: there is no visitor page ($page/index.html)" >&2; exit 1; }
  case "$verb" in
    check) exec cargo check -p ui_client --target {{wasm_target}} ;;
    run)
      echo 'just: web is a set of files; to run an instance that serves them: just run native ui_client_web' >&2
      exit 1
      ;;
  esac
  '{{just_executable}}' _web_pkg client

  # Assembled beside the old bundle and swapped in last, so a failure leaves the old one intact.
  staging="{{web_bundle_dir}}.new"
  rm -rf "$staging"
  mkdir -p "$staging/pkg"
  find "$page" -maxdepth 1 -type f -exec cp {} "$staging/" \;
  cp "{{web_pkg_dir}}/client"/*.js "{{web_pkg_dir}}/client"/*.wasm "$staging/pkg/"
  rm -rf "{{web_bundle_dir}}"
  mv "$staging" "{{web_bundle_dir}}"

  du -sh "{{web_bundle_dir}}"
  echo "Static bundle: {{web_bundle_dir}}"
