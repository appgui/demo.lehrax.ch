# How the demo is built

The demo reads one machine's uptime, CPU temperature and free memory, and shows the reading in a
window, a browser page or a phone app. It exists to show how an application is put together on the
framework ([`appgui.lehrax.ch`](../../appgui.lehrax.ch)); its folders follow the framework's
[application layout](../../appgui.lehrax.ch/docs/application_layout.md).

## The parts

| Part                  | Crate              | What it does                                                                                                                     |
| --------------------- | ------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| `controller/common/`  | `demo_monitor`     | The state every screen shows (`state.rs`), the requests only the demo has (`app.rs`), and the logic that keeps the state current |
| `controller/desktop/` | `demo`             | The program: a core, a tray icon, a window for each screen that is opened, and the web page served to browsers                   |
| `controller/android/` | `platform_android` | The same core and the same window in one process, as an APK                                                                      |
| `ui/common/slint/`    |                    | Everything that is drawn: one Slint definition for the window and the page                                                       |
| `ui/common/client/`   | `ui_client`        | The Rust beside it: it keeps the window and the demo in agreement (`mirror.rs`) and chooses the language                         |
| `ui/web/client/`      |                    | What a browser loads: the page and the loader of the wasm bundle, which is built into `target/`                                  |

## What the state is

`DemoState` holds what a screen needs and nothing else: which reading is shown (`display_mode`), the
reading itself, already written for people (`display_value`), the colour scheme (`theme_mode`), and
where the reading comes from (`source_mode`, and `source_url` for another machine). Every field
travels to every screen, so that several windows and a browser show the same thing.

A screen asks for three things (`DemoRequest`): `Start`, which makes the demo read the machine,
`SaveDataSource`, which switches between this machine and another one, and `ConnectAnonymous`, which
signs in against a server that hands out anonymous tokens. Nonsense is dropped by the state, not
answered with an error.

## Where the readings come from

- **This machine** (`local.rs`): uptime and free memory from the system. The temperature is that of
  the sensor that names the processor; on Android, of the first thermal zone that sounds like the
  processor and gives a sane figure. A machine without one shows `--`.
- **Another machine** (`remote.rs`): `GET {address}/` once a second, with two seconds to answer.
  The reply names the machine's `uptime`, `cpu_temperature_c` and `ram_free`. What it leaves out is
  `--`, and so does a machine that does not answer; that is not an emergency, so it is only logged
  at the debug level.

The reading is taken on threads of its own, every tenth of a second, so that no request is held up
by the machine. When free memory falls below 500 MiB the demo warns, as a notification when the build has
`own_notification`, and in the log otherwise.

## Where a screen runs

One core answers every screen. How a screen reaches it depends on the platform:

- **Desktop window:** a process of its own, started by the program, over a local socket
  (`ui_client::run_attached`). The tray can bring a window back or close it.
- **Browser:** a page the program serves, talking to the core over a WebSocket.
- **Android:** the window and the core are one process (`ui_client::run_with`).

## Texts and language

The texts are in `translations/<code>.yaml`: English is the source, and the build fails when
Finnish or Swedish has a key more or fewer, or a different `{n}`. The window follows the language of
the system (`LC_ALL`, `LC_MESSAGES` or `LANG`; in a browser `navigator.language`) and falls back to
English; the list in the settings changes it for as long as the window is open. What the core says in
its log, its notifications and its error messages is English: they are for whoever runs the demo, and
a screen is not told in which language to speak.

## The identity

Who the demo is (`id`, title, icons, the crates that log) is stated once, in
`[workspace.metadata.appgui]` of the root `Cargo.toml`. `controller/common/build.rs` turns it into the
constants `demo_monitor::branding::{IDENTITY, ICONS, LOG_TARGETS}`, which every other crate reads.

## Settings

An instance keeps its settings in `~/.config/demo/settings.toml` (`source` and `remote_url`) and its
identity in `~/.config/demo/instance_id`. A phone keeps both where Android puts private application
data.
