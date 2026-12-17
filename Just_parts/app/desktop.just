#!/usr/bin/env -S just --justfile
# The desktop (controller/desktop/): build and run, AppImage, and the menu entry. Imported by app.just.

[positional-arguments]
[script]
_desktop $verb $profile $target $features *options: _icons
  #!/usr/bin/env sh
  shift 4
  name=$('{{just_executable}}' _name)
  # The browser bundles are embedded into the app, so they come first. `check` embeds nothing.
  if [ "$verb" != check ]; then
    '{{just_executable}}' _web_pkgs "$features"
  fi
  case $verb in
    run | check) cargo_verb=$verb ;;
    *) cargo_verb=build ;;
  esac
  list=$(printf '%s' "$features" | tr ' ' ',')
  # Built up in front of the options of the app, which only `run` takes.
  if [ "$verb" = run ]; then set -- -- "$@"; fi
  set -- --features "$list" "$@"
  if [ "$target" != native ]; then set -- --target "$target" "$@"; fi
  if [ "$profile" = release ]; then set -- --release "$@"; fi
  cargo "$cargo_verb" -p "$name" "$@"

  if [ "$verb" = build ] || [ "$verb" = release ]; then
    binary="target/$profile/$name"
    [ "$target" = native ] || binary="target/$target/$profile/$name"
    # A Windows program ends in .exe, whichever machine built it.
    case $target in
      *-windows-*) binary="$binary.exe" ;;
      native) case $(uname -s) in MINGW* | MSYS* | CYGWIN* | Windows_NT) binary="$binary.exe" ;; esac ;;
    esac
    printf 'Built %s (%s)\n' "$binary" "$features"
  fi

[private]
_appimage $profile $features:
  #!/usr/bin/env sh
  set -eu
  [ "$(uname -s)" = Linux ] || { echo "just: an AppImage is made on Linux" >&2; exit 1; }
  command -v appimagetool >/dev/null 2>&1 || { echo "just: appimagetool is not on the PATH" >&2; exit 1; }
  '{{just_executable}}' _desktop build "$profile" native "$features"
  name=$('{{just_executable}}' _name)
  out=target/appimage
  app="$out/AppDir"
  rm -rf "$app"
  mkdir -p "$app/usr/bin" "$app/usr/share/applications" "$app/usr/share/icons"
  cp "target/$profile/$name" "$app/usr/bin/"
  cp -r assets/linux/hicolor "$app/usr/share/icons/"
  cp "assets/linux/hicolor/256x256/apps/$name.png" "$app/"
  # The entry sits at the top of an AppDir as well as in its usual place, and starts AppRun.
  sed 's|^Exec=.*|Exec=AppRun|' "assets/$name.desktop" > "$app/$name.desktop"
  cp "$app/$name.desktop" "$app/usr/share/applications/"
  printf '#!/bin/sh\nexec "$(dirname "$0")/usr/bin/%s" "$@"\n' "$name" > "$app/AppRun"
  chmod +x "$app/AppRun"
  appimagetool "$app" "$out/$name.AppImage"
  printf 'AppImage: %s\n' "$out/$name.AppImage"

# Linux: gives the app its icon and a menu entry for this user.
[script]
install_desktop $binary="": _icons
  #!/usr/bin/env sh
  # A desktop picks the icon of a window, of the task bar and of the notifications by the
  # application id (the package name), which the desktop file carries. Writes under XDG_DATA_HOME
  # (~/.local/share) only.
  name=$('{{just_executable}}' _name)
  binary=$(realpath -e "${binary:-target/release/$name}") \
    || { echo "install_desktop: no binary there (just release first)" >&2; exit 1; }
  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p "$data/applications" "$data/icons"
  cp -r assets/linux/hicolor "$data/icons/"
  sed "s|^Exec=.*|Exec=$binary|" "assets/$name.desktop" > "$data/applications/$name.desktop"
  if command -v gtk-update-icon-cache >/dev/null; then
    gtk-update-icon-cache -q -t "$data/icons/hicolor" \
      || echo "install_desktop: the icon cache was not refreshed" >&2
  fi
  if command -v update-desktop-database >/dev/null; then
    update-desktop-database -q "$data/applications" \
      || echo "install_desktop: the menu database was not refreshed" >&2
  fi
  echo "Installed the icon and the menu entry under $data (Exec=$binary)."

# Takes what install_desktop put in place away again.
uninstall_desktop:
  #!/usr/bin/env sh
  name=$('{{just_executable}}' _name)
  data="${XDG_DATA_HOME:-$HOME/.local/share}"
  rm -f "$data/applications/$name.desktop"
  if [ -d "$data/icons/hicolor" ]; then
    find "$data/icons/hicolor" -name "$name.*" -delete
  fi
  echo "Removed the menu entry and the icons of $name from $data."
