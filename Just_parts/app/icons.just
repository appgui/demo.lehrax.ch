#!/usr/bin/env -S just --justfile
# Icons: every picture of the app's face is made from the SVGs in assets/. Imported by app.just; the
# application states `icon_plate`, the colour of the plate in assets/icon.svg, in
# [workspace.metadata.appgui] of its root Cargo.toml.
#
#   assets/icon.svg        the full icon (a plate with the picture on it): launcher, favicon, window, binary
#   assets/icon_glyph.svg  the picture without the plate: tray, adaptive launcher foreground
#   assets/icon_mono.svg   one colour (white, transparent): status bars and the themed launcher icon
#   assets/icon_awake_glyph.svg, icon_awake_mono.svg
#                          shown in the tray and the status bar while the host is kept awake
#
# The SVGs are the source of truth: everything made from them is git-ignored (see .gitignore) and made
# again when missing or older than an SVG, by `_icons`, which the build recipes depend on. Needs
# ImageMagick with its SVG delegate (the nix shell has it). What is written by hand stays committed:
# the web manifest, the desktop entry and the Android resource XML.

# Renders the icons from assets/*.svg: assets/, the web pages and the Android res/.
[script]
icons_make:
  #!/usr/bin/env sh
  command -v magick >/dev/null || { echo "icons_make: ImageMagick (magick) is not installed" >&2; exit 1; }

  # render <svg> <pixels> <png>: a square, transparent PNG without metadata.
  render() {
    density=$(awk -v n="$2" 'BEGIN { printf "%.4f", 72 * n / 512 }')
    magick -background none -density "$density" "$1" -resize "$2x$2!" -strip \
      -define png:exclude-chunks=date,time "$3"
  }
  # on_plate <svg> <pixels> <png>: the same on the opaque plate colour (iOS fills transparency black).
  on_plate() {
    render "$1" "$2" "$3"
    magick "$3" -background "$plate" -alpha remove -alpha off -strip "$3"
  }

  name=$('{{just_executable}}' _name)
  plate=$('{{just_executable}}' _appgui icon_plate)
  uis=$('{{just_executable}}' _web_uis)
  mkdir -p assets/linux
  full=assets/icon.svg
  glyph=assets/icon_glyph.svg
  mono=assets/icon_mono.svg
  awake_glyph=assets/icon_awake_glyph.svg
  awake_mono=assets/icon_awake_mono.svg

  # The binary and the window. The window icon is small on purpose: it is compiled into the UI.
  render "$full" 512 assets/icon.png
  render "$full" 128 assets/icon_window.png
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  for n in 16 24 32 48 64 128 256; do render "$full" "$n" "$tmp/$n.png"; done
  magick "$tmp/16.png" "$tmp/24.png" "$tmp/32.png" "$tmp/48.png" "$tmp/64.png" "$tmp/128.png" "$tmp/256.png" assets/icon.ico

  # The tray: the picture alone, so it reads on a dark and on a light panel. The StatusNotifierItem
  # and the Windows notification area scale it themselves; 64 px is enough for both.
  render "$glyph" 64 assets/icon_tray.png
  render "$awake_glyph" 64 assets/icon_tray_awake.png

  # Linux: the hicolor theme layout, installed by `just install_desktop`.
  for n in 32 48 64 128 256 512; do
    mkdir -p "assets/linux/hicolor/${n}x${n}/apps"
    render "$full" "$n" "assets/linux/hicolor/${n}x${n}/apps/$name.png"
  done
  mkdir -p assets/linux/hicolor/scalable/apps
  cp "$full" "assets/linux/hicolor/scalable/apps/$name.svg"

  # The web pages (embedded in the app; `just release web` copies the visitor one). The visitor page
  # can be installed; the others have the icon of the tab only.
  for ui in $uis; do
    page={{pages_dir}}/$ui
    cp "$full" "$page/icon.svg"
    magick "$tmp/16.png" "$tmp/32.png" "$tmp/48.png" "$page/favicon.ico"
    if [ "$ui" = client ]; then
      render "$full" 192 "$page/icon_192.png"
      render "$full" 512 "$page/icon_512.png"
      on_plate "$full" 180 "$page/apple_touch_icon.png"
    fi
  done

  # Android. The adaptive launcher icon is 108 dp square and only the middle 66 dp are sure to be
  # seen, so the picture is drawn at 72 % of the canvas. The status-bar icon is 24 dp, one colour.
  # density dp-scale: mdpi 1, hdpi 1.5, xhdpi 2, xxhdpi 3, xxxhdpi 4
  [ ! -d {{android_dir}} ] || for entry in mdpi:1 hdpi:1.5 xhdpi:2 xxhdpi:3 xxxhdpi:4; do
    d=${entry%%:*}; scale=${entry##*:}
    canvas=$(awk -v s="$scale" 'BEGIN { printf "%d", 108 * s }')
    inner=$(awk -v c="$canvas" 'BEGIN { printf "%d", c * 0.72 }')
    small=$(awk -v s="$scale" 'BEGIN { printf "%d", 24 * s }')
    res={{android_dir}}/res
    mkdir -p "$res/mipmap-$d" "$res/drawable-$d"
    for pair in "$glyph:ic_launcher_foreground" "$mono:ic_launcher_monochrome"; do
      render "${pair%%:*}" "$inner" "$tmp/inner.png"
      magick "$tmp/inner.png" -background none -gravity center -extent "${canvas}x${canvas}" -strip \
        "$res/mipmap-$d/${pair##*:}.png"
    done
    render "$mono" "$small" "$res/drawable-$d/ic_stat_notify.png"
    render "$awake_mono" "$small" "$res/drawable-$d/ic_stat_awake.png"
  done

  echo "Icons rendered from assets/*.svg."

# Makes the icons if they are missing or older than their SVGs or this file; otherwise says nothing.
[script]
_icons:
  #!/usr/bin/env sh
  # The build recipes depend on this, so a fresh clone builds without a separate step.
  newest=assets/icon.ico
  fresh=1
  for ui in $('{{just_executable}}' _web_uis); do
    [ -f "{{pages_dir}}/$ui/favicon.ico" ] || fresh=0
  done
  if [ -d {{android_dir}} ] && [ ! -f {{android_dir}}/res/drawable-xxxhdpi/ic_stat_awake.png ]; then fresh=0; fi
  if [ "$fresh" = 1 ] && [ -f "$newest" ] \
    && [ -f assets/icon_tray_awake.png ] \
    && [ -z "$(find assets/icon*.svg "{{source_file()}}" -newer "$newest")" ]; then
    exit 0
  fi
  '{{just_executable}}' icons_make
