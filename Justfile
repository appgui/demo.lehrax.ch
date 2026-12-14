#!/usr/bin/env -S just --justfile
# demo. The recipes are the framework's; `just help` explains the words `run`, `build`, `release`
# and `check` take.

set dotenv-load
set export
set shell := ["sh", "-eu", "-c"]

_:
  just --list

# What the demo can be built with, as its Cargo.toml maps each onto the framework's features.
capabilities := "ui_client_native	the window of the desktop
ui_client_web	the page for browsers
own_notification	tray icon and notifications"

# Which crate builds the bundle of a web capability, the visitor UI first.
web_packages := "ui_client_web=ui_client"

default_native_features := "ui_client_native own_notification"
default_android_features := "own_notification ui_client_web"

# The framework is checked out beside this repository.
import "../appgui.lehrax.ch/Just_parts/app.just"
