# demo

[![License: AGPL-3.0-or-later](https://img.shields.io/badge/License-AGPL--3.0--or--later-green.svg?style=flat)](LICENSE)

A monitoring demo built on [appgui.lehrax.ch](https://appgui.lehrax.ch), in Rust and Slint: one
core, one window on the desktop and the same screens as a page in a browser.

The demo shows the uptime of a machine, warns when memory runs low, and can be pointed at a remote
instance instead of the local one. A browser page connects to whichever core serves it.

## Dev dependencies

- [Nix](https://nixos.org) package manager with flakes:
  the dev shell in `flake.nix` has everything the build needs.
- [Just](https://github.com/casey/just#installation) command runner.

The project is developed inside its dev shell, at all times:

```sh
just sh # nix develop
```

## Running

```sh
just run                         # choose the target and the capabilities
just run native ui_client_native # the desktop window
just run native ui_client_web -- --listen 0.0.0.0:8080 --headless
just run android # a connected phone
```

`just help` explains the words `run`, `build`, `release` and `check` take. The `ui_client_web` run
builds an instance that serves the page at `http://<host>:8080/`; `--headless` leaves out the
window and the tray icon, for a machine without a desktop. `0.0.0.0` opens the page to the local
network, and there is no login.

## Building

```sh
just build native ui_client_native    # target/debug/demo
just release                          # target/release/demo
just release web                      # the page as static files
just release android                  # a signed APK
just release windows ui_client_native # target/x86_64-pc-windows-gnu/release/demo.exe
just install_desktop                  # the release binary, the icon, the menu entry
```

`just release web` writes `target/web_bundle`, a set of files for a CDN or any file server. Such a
page shows the interface only: it connects to a core named in the address, for example
`https://cdn.example/?server=192.168.1.20:8080`, and a core refuses a page it did not serve itself.
To try the page as the core serves it, run the instance above.

A release APK is signed with your key: put `CARGO_APK_RELEASE_KEYSTORE` and
`CARGO_APK_RELEASE_KEYSTORE_PASSWORD` in `.env`. Without them a debug key is used.

## Capabilities

| Capability         | Brings                               |
| ------------------ | ------------------------------------ |
| `ui_client_native` | the Slint window of the desktop      |
| `ui_client_web`    | the page a browser loads             |
| `own_notification` | the tray icon and the memory warning |

`ui_client_native` takes `own_notification` with it. Android always builds the visitor window and
takes `own_notification ui_client_web`.

## Checks

```sh
just check native # type check
just check web    # the same for the browser
just test         # the tests of this app
just lint         # secrets, formatting and clippy: desktop, browser and Android
just fmt          # dprint and rustfmt over the repository
just secrets      # no secret in git, in the history or one `git add` from it
just audit        # known advisories in the dependencies
just clean
```

Run `just secrets` before every commit. It fails if an ignore rule for secrets is missing, if a
file named like a secret is tracked, unignored or in the history, or if `gitleaks` finds a secret
inside a file. It recognises file names and well-known kinds of token, so it cannot promise to find
a short password typed into ordinary source.

## Platforms

| Platform | Folder                | State                                     |
| -------- | --------------------- | ----------------------------------------- |
| Linux    | `controller/desktop/` | the main target                           |
| Android  | `controller/android/` | arm64                                     |
| Browser  | `ui/web/client/`      | the page a running demo serves            |
| Windows  | `controller/desktop/` | x86_64, built from Linux; the window runs |

macOS is not verified. iOS is not supported.

### Windows

`just release windows ui_client_native` builds `demo.exe` for `x86_64-pc-windows-gnu` with the MinGW
compiler of the dev shell: nothing is installed on Windows to build it, and it cannot be started
from the machine that built it. Copy it to Windows, or start it in WSL, where a Windows program
runs as it does anywhere. The window talks to its core over a port of the loopback address, which
only this machine can reach: the core writes the port and a random token, new at every start, to
`%APPDATA%\demo\run\core.sock` in the profile of the user, and a connection that does not present
the token is refused.

The window opens, shows the uptime and joins a running instance if there is one. Not verified:
the tray icon and the memory warning, and the web page (`ui_client_web`) on Windows. The program
still has a console window, because the release build is not yet marked as a Windows application.

## Layout

The folders follow the framework's
[application layout](../appgui.lehrax.ch/docs/application_layout.md). How the parts fit, where the
readings come from and how the texts are chosen is in [docs/architecture.md](docs/architecture.md).
An instance keeps its settings in `~/.config/demo/settings.toml` and its identity in
`~/.config/demo/instance_id`.

## Translations

The window is in English, Finnish and Swedish, from `translations/<code>.yaml`. It follows the
language of the system, and the settings dialog changes it.

## Licence

AGPL-3.0-or-later. See [LICENSE](LICENSE).
