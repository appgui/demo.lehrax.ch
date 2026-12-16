#!/usr/bin/env -S just --justfile
# The recipes of an application built on appgui: `run`, `build`, `release` and `check` and what goes
# with them. They are carried by this repository, from the framework's Just_parts, and not imported
# from a checkout of the framework: the framework is a crate this application depends on.
# `just help` explains the words they take.

import "app.just"
