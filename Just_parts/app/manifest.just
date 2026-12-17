#!/usr/bin/env -S just --justfile
# What an application is, read from its own files: the identity in [workspace.metadata.appgui] of its
# root Cargo.toml (`jq`), and the web UIs it has a page for in ui/web/. Imported by app.just.

# The application's id, which is also the name of its desktop package and binary.
_name:
  '{{just_executable}}' _appgui id

# A value of [workspace.metadata.appgui].
[script]
_appgui $key:
  #!/usr/bin/env sh
  cargo metadata --no-deps --format-version 1 \
    | jq -er --arg key "$key" '.metadata.appgui[$key] // empty' \
    || { echo "just: set $key in [workspace.metadata.appgui] of Cargo.toml" >&2; exit 1; }

# The UIs with a web page, one a line, the visitor UI (`client`) first.
[script]
_web_uis:
  #!/usr/bin/env sh
  # A UI has a page when its folder in ui/web/ holds an index.html.
  for dir in {{pages_dir}}/*/; do
    [ -d "$dir" ] || continue
    [ -f "${dir}index.html" ] || echo "just: warning: ${dir} has no index.html, so it is not a page and is skipped" >&2
  done
  [ ! -f {{pages_dir}}/client/index.html ] || echo client
  for page in {{pages_dir}}/*/index.html; do
    [ -f "$page" ] || continue
    ui=${page%/index.html}
    ui=${ui##*/}
    [ "$ui" = client ] || echo "$ui"
  done

# The capabilities those pages are, in the same order.
[script]
_web_capabilities:
  #!/usr/bin/env sh
  for ui in $('{{just_executable}}' _web_uis); do echo "ui_${ui}_web"; done

# Fails with every disagreement between Cargo.toml and the files that repeat the application's name; run by `just lint`.
[script]
_identity:
  #!/usr/bin/env sh
  # Those files are the desktop entry (assets/<id>.desktop: Exec, Icon, StartupWMClass are the id)
  # and the web manifests of the pages (`name` is the title).
  id=$('{{just_executable}}' _name)
  title=$('{{just_executable}}' _appgui title)
  bad=0
  entry=assets/$id.desktop
  if [ -f "$entry" ]; then
    exec_name=$(sed -n 's/^Exec=//p' "$entry" | head -n 1 | cut -d ' ' -f 1)
    exec_name=${exec_name##*/}
    for pair in "Exec:$exec_name" "Icon:$(sed -n 's/^Icon=//p' "$entry" | head -n 1)" \
      "StartupWMClass:$(sed -n 's/^StartupWMClass=//p' "$entry" | head -n 1)"; do
      if [ "${pair#*:}" != "$id" ]; then
        echo "identity: $entry has ${pair%%:*}=${pair#*:}, but the id in Cargo.toml is $id" >&2
        bad=1
      fi
    done
  fi
  for manifest in {{pages_dir}}/*/manifest.webmanifest; do
    [ -f "$manifest" ] || continue
    name=$(jq -r '.name // empty' "$manifest")
    if [ "$name" != "$title" ]; then
      echo "identity: $manifest has name \"$name\", but the title in Cargo.toml is \"$title\"" >&2
      bad=1
    fi
  done
  [ "$bad" = 0 ] || exit 1
