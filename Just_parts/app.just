#!/usr/bin/env -S just --justfile
# The recipes of an application built on these crates. Its Justfile imports this file and needs no
# more. `just help` explains the words `run`, `build`, `release` and `check` take.
#
# What an application says for itself, as variables of its own Justfile. They are the same variables
# this file sees, so they must not be set here as well:
#
#   capabilities             every capability, one a line, `name<TAB>what it is`
#   default_native_features  what a native run starts with when nothing is chosen
#   default_android_features the same for a run on a phone
#
# A capability is named after where it lives: `ui_<ui>_native` a window of the desktop,
# `ui_<ui>_web` a page for browsers, `own_<thing>` a device or a system service the app drives on
# its own. Which features they are, and what they bring with them, the application says in its
# Cargo.toml.
#
# Where things are in an application is fixed: docs/application_layout.md.

# What every project has, then what only applications have, one file a platform.
import "common.just"
import "android_sdk.just"
import "wasm_bindgen.just"
import "app/manifest.just"
import "app/icons.just"
import "app/desktop.just"
import "app/android.just"
import "app/web.just"

# What the framework has not ported to Android, so that a phone is never offered it.
not_on_android := "own_printer"

# Where the parts of an application are. The folders of the earlier layout, under platforms/, are
# still found, so an application moves when it chooses to.
desktop_dir := if path_exists("controller/desktop") == "true" { "controller/desktop" } else { "platforms/desktop" }
android_dir := if path_exists("controller/android") == "true" { "controller/android" } else { "platforms/android" }
pages_dir := if path_exists("ui/common") == "true" { "ui/web" } else { "platforms/web" }

# Build and start: just run [target] [capability...] [--release] [-- app options]
[no-exit-message]
run *args:
  '{{just_executable}}' _app run "$@"

# Debug build: just build [target] [capability...]
[no-exit-message]
build *args:
  '{{just_executable}}' _app build "$@"

# Production build: just release [target] [capability...]
[no-exit-message]
release *args:
  '{{just_executable}}' _app release "$@"

# Type check only: just check [target] [capability...]
[no-exit-message]
check *args:
  '{{just_executable}}' _app check "$@"

# What the words of run, build, release and check mean, and the capabilities of this application.
[script]
help:
  #!/usr/bin/env sh
  cat <<'TEXT'
  just run | build | release | check [target] [capability...] [--release] [-- options of the app]

  run      builds and starts the app (the options after -- go to it)
  build    makes a debug build
  release  makes the production build
  check    type-checks only and builds nothing

  The target comes first. Without one it is native.
    native    this machine
    web       the page for browsers, as files (release) or served by an instance
    android   a phone: an APK, or run on a connected one
    windows   a Windows program (x86_64-pc-windows-gnu) built from any machine;
              it cannot be run from here: start the .exe on Windows or in WSL
    appimage  a Linux AppImage (build and release only)
    a cargo triple, such as aarch64-apple-darwin, for any other target

  Capabilities say what the build can do. Without any, a terminal offers a list to
  mark, and a script gets the usual ones. `all` takes every one the target has.
  TEXT
  printf '\n'
  printf '%s\n' '{{capabilities}}' | while IFS="$(printf '\t')" read -r name what; do
    printf '    %-18s %s\n' "$name" "$what"
  done
  printf '\nThe usual ones: %s (native), %s (android).\n' '{{default_native_features}}' '{{default_android_features}}'

# Sorts the words into target, capabilities and profile, and hands over to the target's recipe.
[no-exit-message]
[script]
_app $verb *args:
  #!/usr/bin/env sh
  # The options after `--` are passed on untouched.
  # Capability lists are split on purpose; nothing in them is a file name pattern.
  set -euf
  die() { printf 'just: %s\n' "$*" >&2; exit 1; }
  add() {
    case " $features " in
      *" $1 "*) ;;
      *) features="${features:+$features }$1" ;;
    esac
  }

  shift
  profile=debug
  [ "$verb" = release ] && profile=release
  target=''
  features=''
  while [ $# -gt 0 ]; do
    argument=$1
    shift
    case $argument in
      --) break ;;
      --release) profile=release ;;
      -*) die "unknown option $argument (options of the app go after --)" ;;
      *)
        for word in $(printf '%s' "$argument" | tr ',' ' '); do
          if [ -z "$target" ]; then
            target=$word
            continue
          fi
          case $word in
            all) add all ;;
            *)
              if just _capability_names | grep -qx -- "$word"; then
                add "$word"
              else
                die "unknown capability $word (just help lists them)"
              fi
              ;;
          esac
        done
        ;;
    esac
  done
  # What is left in "$@" is for the app.
  [ $# -eq 0 ] || [ "$verb" = run ] || die "options for the app go with run only"

  case $target in
    '') target=native ;;
    aarch64-linux-android) target=android ;;
    # The Windows program that is built from any machine: the GNU one, which needs no Windows SDK.
    windows) target=x86_64-pc-windows-gnu ;;
    native | android | web | appimage | *-*-*) ;;
    *) die "unknown target $target: native, android, web, windows, appimage or a cargo triple (the target comes before the capabilities)" ;;
  esac
  case $target in
    *-windows-*)
      if [ "$verb" = run ]; then
        case $(uname -s) in
          MINGW* | MSYS* | CYGWIN* | Windows_NT) ;;
          *) die "a Windows program does not run on this machine: just release windows, then start target/$target/release/<name>.exe on Windows (in WSL too)" ;;
        esac
      fi
      ;;
  esac
  [ "$target" != appimage ] || [ "$verb" = build ] || [ "$verb" = release ] \
    || die "appimage can be built or released, not $verb"

  if [ -z "$features" ] && [ "$target" != web ]; then
    if [ -t 0 ] && [ -t 1 ] && command -v fzf >/dev/null 2>&1; then
      features=$('{{just_executable}}' _choose "$target") || die "nothing chosen"
      features=$(printf '%s' "$features" | tr '\n' ' ')
      printf 'Chosen: just %s %s %s\n' "$verb" "$target" "${features% }"
      features=${features% }
    elif [ "$target" = android ]; then
      features='{{default_android_features}}'
    else
      features='{{default_native_features}}'
    fi
  fi

  case " $features " in
    *" all "*)
      if [ "$target" = android ]; then
        features=$('{{just_executable}}' _offered android | cut -f1 | tr '\n' ' ')
      else
        features=$('{{just_executable}}' _capability_names | tr '\n' ' ')
      fi
      features=${features% }
      ;;
  esac

  # A production build never carries the developer tools, whatever .env says. Set rather than unset:
  # the recipes called from here load .env again, which does not override what is set.
  if [ "$verb" = release ]; then
    [ "${DEV:-}" != 1 ] || printf 'release: DEV=1 is ignored\n' >&2
    export DEV=0
  fi

  case $target in
    web)
      [ -z "$features" ] || die "web is the visitor page alone and takes no capabilities"
      '{{just_executable}}' _web "$verb"
      ;;
    android)
      chosen=$features
      features=''
      for feature in $chosen; do
        case $feature in
          *_native) die "Android has no window of its own: use the web page of the same UI" ;;
          own_printer) die "there is no printer support on Android yet" ;;
          # Always part of the Android app, so they are no features of its crate.
          own_inhibitor | own_notification) ;;
          *) add "$feature" ;;
        esac
      done
      '{{just_executable}}' _android "$verb" "$profile" "$features" "$@"
      ;;
    appimage) '{{just_executable}}' _appimage "$profile" "$features" ;;
    *) '{{just_executable}}' _desktop "$verb" "$profile" "$target" "$features" "$@" ;;
  esac

# The names of the capabilities this application has, one a line, in the order it lists them.
_capability_names:
  printf '%s\n' "{{capabilities}}" | cut -f1

# The capabilities offered for a target, as `name<TAB>what it is`.
[script]
_offered $target:
  #!/usr/bin/env sh
  # On a phone the windows of the desktop are not there, and keeping the host awake and the tray
  # belong to the app already.
  while IFS="$(printf '\t')" read -r name description; do
    [ -n "$name" ] || continue
    if [ "$target" = android ]; then
      case $name in
        *_native | own_inhibitor | own_notification) continue ;;
      esac
      case " {{not_on_android}} " in *" $name "*) continue ;; esac
    fi
    printf '%s\t%s\n' "$name" "$description"
  done <<'CAPABILITIES'
  {{capabilities}}
  CAPABILITIES

# The list to mark capabilities in, with the usual ones marked. Prints the marked ones, one a line.
[no-exit-message]
[script]
_choose $target:
  #!/usr/bin/env sh
  tab=$(printf '\t')
  offered=$('{{just_executable}}' _offered "$target")
  # The usual ones are marked already, by their place in the list.
  if [ "$target" = android ]; then
    usual='{{default_android_features}}'
  else
    usual='{{default_native_features}}'
  fi
  marks=''
  for name in $usual; do
    index=$(printf '%s\n' "$offered" | cut -f1 | grep -n -x -- "$name" | cut -d: -f1 || true)
    [ -n "$index" ] || { printf 'just: %s is not a capability of this app on %s\n' "$name" "$target" >&2; exit 1; }
    marks="${marks:+$marks+}pos($index)+select"
  done
  [ -n "$marks" ] || marks='pos(1)+select'
  # Not piped on: leaving with Esc must end the recipe with fzf's own status.
  marked=$(
    printf '%s\n' "$offered" \
      | fzf --multi --sync --layout=reverse --height=~100% --delimiter="$tab" --tabstop=20 \
        --prompt="capabilities for $target> " --header='Tab marks, Enter takes the marked ones, Esc leaves' \
        --bind="load:$marks"
  )
  printf '%s\n' "$marked" | cut -f1

# The tests of this app. The framework's crates are tested in the framework.
[script]
test: _icons
  #!/usr/bin/env sh
  web=
  if [ -d {{desktop_dir}} ]; then
    name=$('{{just_executable}}' _name)
    for capability in $('{{just_executable}}' _web_capabilities); do web="${web:+$web,}$name/$capability"; done
  fi
  cargo test --workspace --features "$web"

# Clippy for what the application has, with every capability at once: what `just lint` runs.
[script]
_clippy: _icons _identity
  #!/usr/bin/env sh
  # A platform without a folder of its own is not linted, and needs none of its tools.
  # This machine: every crate, with the capabilities of the desktop program where there is one.
  set --
  if [ -d {{desktop_dir}} ]; then
    name=$('{{just_executable}}' _name)
    set -- --features "$name/$('{{just_executable}}' _capability_names | tr '\n' ',')"
  fi
  cargo clippy --workspace --all-targets "$@" -- -D warnings

  # Windows: the desktop program with every capability, as cross-compiled from here.
  if [ -d {{desktop_dir}} ]; then
    cargo clippy -p "$name" --target {{windows_target}} --all-targets "$@" -- -D warnings
  fi

  for ui in $('{{just_executable}}' _web_uis); do
    cargo clippy -p "ui_$ui" --target {{wasm_target}} -- -D warnings
  done

  if [ -d {{android_dir}} ]; then
    eval "$('{{just_executable}}' _android_exports)"
    cargo clippy -p platform_android --target {{android_target}} -- -D warnings
    cargo clippy -p platform_android --target {{android_target}} --no-default-features -- -D warnings
  fi
