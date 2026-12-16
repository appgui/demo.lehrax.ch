#!/usr/bin/env -S just --justfile
# demo. The recipes are the framework's; `just help` explains the words `run`, `build`, `release`
# and `check` take.

import 'Just_parts/compat.just'

# ----------------------------

import 'Just_parts/utils.just'

set quiet
set dotenv-load
set export
set positional-arguments

_:
  '{{just_executable}}' --justfile '{{justfile()}}' --list

# ----------------------------

# What the demo can be built with, as its Cargo.toml maps each onto the framework's features.
capabilities := "ui_client_native	the window of the desktop
ui_client_web	the page for browsers
own_notification	tray icon and notifications"

default_native_features := "ui_client_native own_notification"
default_android_features := "own_notification ui_client_web"
