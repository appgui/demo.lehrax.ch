#!/usr/bin/env -S just --justfile
# Android (controller/android/): the APK, and the log of the phone. Imported by app.just.

[positional-arguments]
[script]
_android $verb $profile $features *options:
  #!/usr/bin/env sh
  die() { printf 'just: %s\n' "$*" >&2; exit 1; }
  # The options of the app follow the three named parameters.
  shift 3
  has() {
    case " $features " in
      *" $1 "*) return 0 ;;
      *) return 1 ;;
    esac
  }

  # What the app is started with, spelt as for the desktop app. The values go through the shell of
  # the phone, so only addresses and ports are let through.
  listen=''
  admin_port=''
  while [ $# -gt 0 ]; do
    option=$1
    shift
    case $option in
      --listen=*) listen=${option#*=} ;;
      --admin-listen=*) admin_port=${option#*=} ;;
      --listen | --admin-listen)
        [ $# -gt 0 ] || die "$option needs a value"
        if [ "$option" = --listen ]; then listen=$1; else admin_port=$1; fi
        shift
        ;;
      *) die "on Android only --listen and --admin-listen apply, not $option" ;;
    esac
  done
  if [ -n "$listen" ]; then
    has ui_client_web || die "--listen needs the ui_client_web capability"
    case $listen in
      *[!0-9.:]*) die "--listen takes a port or an IPv4 address with a port, not $listen" ;;
      *:*) ;;
      *) listen="127.0.0.1:$listen" ;;
    esac
  fi
  if [ -n "$admin_port" ]; then
    has ui_admin_web || die "--admin-listen needs the ui_admin_web capability"
    case $admin_port in
      *[!0-9]*) die "--admin-listen takes a port on Android (it listens on the phone only)" ;;
    esac
  fi

  # Which key signs the APK. A debug build uses the SDK's debug key by itself.
  if [ "$verb" != check ] && [ "$profile" = release ]; then
    if [ "$verb" = release ]; then
      [ -n "${CARGO_APK_RELEASE_KEYSTORE:-}" ] && [ -n "${CARGO_APK_RELEASE_KEYSTORE_PASSWORD:-}" ] \
        || die "a release APK needs your signing key: set CARGO_APK_RELEASE_KEYSTORE and CARGO_APK_RELEASE_KEYSTORE_PASSWORD (in .env)"
    elif [ -z "${CARGO_APK_RELEASE_KEYSTORE:-}" ]; then
      # An optimised build to try out, not to hand out: the debug key will do.
      CARGO_APK_RELEASE_KEYSTORE="$HOME/.android/debug.keystore"
      CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
      [ -f "$CARGO_APK_RELEASE_KEYSTORE" ] || die "no debug key yet: make one debug build first (just build android)"
    fi
    # cargo-apk2 runs in the crate's directory.
    case $CARGO_APK_RELEASE_KEYSTORE in
      /*) ;;
      *) CARGO_APK_RELEASE_KEYSTORE="$PWD/$CARGO_APK_RELEASE_KEYSTORE" ;;
    esac
    export CARGO_APK_RELEASE_KEYSTORE CARGO_APK_RELEASE_KEYSTORE_PASSWORD
  fi

  '{{just_executable}}' _icons
  '{{just_executable}}' _android_setup_check
  eval "$('{{just_executable}}' _android_exports)"
  list=$(printf '%s' "$features" | tr ' ' ',')

  if [ "$verb" = check ]; then
    set -- -p platform_android --target {{android_target}} --no-default-features --features "$list"
    if [ "$profile" = release ]; then set -- --release "$@"; fi
    exec cargo check "$@"
  fi

  '{{just_executable}}' _web_pkgs "$features"

  package=$('{{just_executable}}' _android_metadata package)
  apk="target/$profile/apk/$('{{just_executable}}' _android_metadata apk_name).apk"
  # What exists afterwards was made by this run.
  rm -f "$apk"
  set -- --lib --target {{android_target}} --no-default-features --features "$list"
  if [ "$profile" = release ]; then set -- --release "$@"; fi
  # Not `cargo apk2`: cargo prefers a copy in ~/.cargo/bin to the one on the PATH.
  if ! '{{just_executable}}' _x86 {{android_dir}} cargo-apk2 apk2 build "$@"; then
    # cargo-apk2 signs with the apksigner script of the SDK, which needs /bin/bash. Where there is
    # none (NixOS and the like) it stops after aligning the package; sign it here instead.
    if [ -e /bin/bash ] || [ ! -f "$apk" ]; then exit 1; fi
    printf 'No /bin/bash here, hence the error above: signing %s with bash from the PATH\n' "$apk"
    signer="$ANDROID_HOME/build-tools/$ANDROID_BUILD_TOOLS_VERSION/apksigner"
    if [ "$profile" = release ]; then
      bash "$signer" sign --ks "$CARGO_APK_RELEASE_KEYSTORE" \
        --ks-pass env:CARGO_APK_RELEASE_KEYSTORE_PASSWORD "$apk"
    else
      bash "$signer" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android "$apk"
    fi
  fi
  printf 'APK: %s (%s)\n' "$apk" "$features"
  [ "$verb" = run ] || exit 0

  adb install -r "$apk"
  # The options are read at the start, so a running app is stopped first.
  adb shell am force-stop "$package"
  set -- -n "$package/$('{{just_executable}}' _android_metadata activity)"
  if [ -n "$listen" ]; then set -- "$@" --es listen "$listen"; fi
  if [ -n "$admin_port" ]; then set -- "$@" --es admin "$admin_port"; fi
  adb shell am start "$@"

  case $listen in
    '' | 127.*) ;;
    *)
      echo "The visitor page is open to the network with no login: trusted networks only."
      address=$(adb shell ip -f inet addr show wlan0 | sed -n 's/.*inet \([0-9.]*\)\/.*/\1/p' | head -n 1)
      if [ -n "$address" ]; then printf 'Visitor page: http://%s:%s\n' "$address" "${listen##*:}"; fi
      ;;
  esac
  if [ -n "$admin_port" ]; then
    adb forward "tcp:$admin_port" "tcp:$admin_port"
    printf 'Admin page: http://127.0.0.1:%s (stop forwarding: adb forward --remove tcp:%s)\n' \
      "$admin_port" "$admin_port"
  fi
  echo "Follow the log with: just log"

# What the Android crate's Cargo.toml says: package, apk_name or the activity.
[private]
_android_metadata $key:
  #!/usr/bin/env sh
  case "$key" in
    activity) query='.application.activity[0].name' ;;
    *) query=".$key" ;;
  esac
  cargo metadata --no-deps --format-version 1 \
    | jq -er ".packages[] | select(.name == \"platform_android\") | .metadata.android$query"

# Runs a command in `dir`, where the x86_64 tools of the SDK work.
[no-exit-message]
[script]
_x86 $dir *command:
  #!/usr/bin/env sh
  # Google ships none for ARM Linux: they need an x86_64 emulator there (FEX), and with the 16 KiB
  # pages of Apple Silicon FEX only runs inside a microVM (muvm).
  dir=$(realpath "$dir")
  shift
  if [ "$(uname -s)-$(uname -m)" != Linux-aarch64 ] || [ "$(getconf PAGESIZE)" = 4096 ]; then
    cd "$dir"
    exec "$@"
  fi
  command -v muvm >/dev/null 2>&1 \
    || { echo "just: the Android tools need muvm and FEX on this machine" >&2; exit 1; }
  # The microVM shares the files but little of the environment: these are handed over.
  pass=''
  for name in ANDROID_HOME ANDROID_SDK_ROOT ANDROID_NDK_HOME ANDROID_NDK_ROOT ANDROID_JAR \
    ANDROID_PLATFORM ANDROID_BUILD_TOOLS_VERSION JAVA_HOME DEV CARGO_BUILD_JOBS CARGO_TARGET_DIR \
    CARGO_APK_RELEASE_KEYSTORE CARGO_APK_RELEASE_KEYSTORE_PASSWORD; do
    if printenv "$name" >/dev/null; then pass="$pass -e $name"; fi
  done
  # It starts in the home directory, and shows output only on a terminal.
  if [ -t 1 ]; then
    exec muvm $pass -- sh -c 'cd "$1" && shift && exec "$@"' sh "$dir" "$@"
  fi
  mkdir -p target
  log=$(mktemp "$PWD/target/muvm.XXXXXX")
  status=0
  muvm $pass -- sh -c 'exec > "$1" 2>&1; cd "$2" && shift 2 && exec "$@"' sh "$log" "$dir" "$@" \
    > /dev/null 2>&1 || status=$?
  cat "$log"
  rm -f "$log"
  exit "$status"

# The log of the app on the attached Android device.
log:
  tag=$('{{just_executable}}' _name)
  # A phone with logging turned off in its developer options drops the lines of every app. This
  # lets those of this one through until the phone restarts.
  adb shell setprop "log.tag.$tag" VERBOSE
  adb logcat -s "$tag" RustStdoutStderr AndroidRuntime
