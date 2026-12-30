# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Smooth is a replacement for the Windows 11 taskbar, Start menu, Alt+Tab and quick settings: one native Rust program drawn by the Windows compositor. It builds and runs on Windows only.

`docs/DESIGN.md` is the authority on how things work and why; read its section on an area before changing that area. `CONTRIBUTING.md` covers languages and releases.

## Commands

Needs Rust 1.90+ and the Visual Studio C++ build tools.

```powershell
cargo build -p smooth-shell --profile fast      # day-to-day build: seconds, runs like the release
target\fast\smooth.exe --try                    # run beside the real taskbar, taking no keys
target\fast\smooth.exe --quit                   # end the running copy
target\fast\smooth.exe --restore                # bring the Windows taskbar back if something went wrong

cargo fmt --all
cargo clippy --workspace --all-targets          # CI runs with RUSTFLAGS=-Dwarnings and --locked
cargo test --workspace
cargo test -p smooth-core --lib quickadd::      # the tests of one module
cargo test -p smooth-shell everything_has_a_translation   # one test

cargo run -p smooth-platform --example probe -- <part>    # print what the platform layer sees
```

Always use `--try` while developing: without it the program hides the taskbar and takes over keys.

Look at a view without opening a window (it has made-up data from `shell/src/render.rs`, and the command names texts that were cut off):

```powershell
target\fast\smooth.exe --render home out.png [light] [de] [scale=1.5] [wall=picture.jpg]
```

A change to a view should be checked dark, light, and once in `de` or `ru`, whose texts are longer. View names are listed in `docs/DESIGN.md` under "Trying things".

Environment variables: `SMOOTH_HOME` (data folder instead of `%LOCALAPPDATA%\Smooth`; copies with different folders can run at once), `SMOOTH_SCREEN=1` (only that monitor, counted from 0), `SMOOTH_TEST=1` (takes neither focus nor clipboard).

## Architecture

Crates, from the bottom up: `motion` (springs), `shapes` (colours, rectangles), `compose` (glass, text, animation on the compositor), `core` (all logic that needs no Windows), `platform` (Windows APIs: windows, keys, sound, network, taskbar, tray), `shell` (the program, binary `smooth`). `compose` knows nothing of the shell, `platform` draws nothing, `core` has no Windows in it. `motion`, `shapes` and `compose` are MIT/Apache-2.0, the rest GPL-3.0: do not move GPL code into those three.

### The loop (`shell/src/app.rs`)

One mutable `App` on one thread, without locks. Window procedures (`win.rs`) only queue an `Ev`. Slow work runs on other threads (`jobs.rs`, `platform`) and answers with a `Msg` through `Link`. `App::main_loop` drains both into `App::event` and `App::message`, runs due `Tick` timers, and then `settle` repaints. Do not block in this thread or do work inside a window procedure.

- Changing `State` (`state.rs`) does not repaint by itself: set the matching `topic::*` bits in `self.dirty`. A surface repaints only if `views::topics(what)` includes one of them.
- `App::demand` starts and stops costly sources (sound levels, statistics…) by what is on screen. Anything new that polls belongs there.
- Change settings through `App::set(|cfg| …)`, which compares old and new, applies the consequences and schedules saving.

### Views (`shell/src/views/`, `ui.rs`)

- `What` (`state.rs`) names everything that can be shown in a piece of glass. `views/mod.rs` dispatches on it for topics, size, title and drawing, so a new surface needs an arm in each.
- A view is `fn(&mut Ui)`. It only reads state, draws, and in the same pass records clickable spots with an `Act` and an accessible name. Hit testing, keyboard focus, hover and screen readers (`uia.rs`) all use that record.
- An `Act` is carried out in `acts.rs`; `input.rs` turns pointer and keys into acts.
- `surface.rs` is one piece of glass with its content, `overlay.rs` is everything on one monitor (a click-through showing window and an invisible input window).
- Movement is declared and carried out by the compositor, never drawn frame by frame. To set a moving value at once, use `glass::put`.

## Rules that must hold

- The taskbar can always be brought back. Code near it must survive `taskkill /F` on any line; see "Taskbar" in DESIGN.md (`platform/src/taskbar.rs`, `shell/src/guard.rs`).
- Nothing runs while nothing happens: no frames, no polling for what can announce itself. After changing timers or animations, check the processor time of an idle copy.
- The keyboard hook thread (`platform/src/keys.rs`) runs only its small state machine; Windows removes a hook that is slow.
- No injection or hooks inside other processes, no changed system files.
- Logic belongs in `core` with a test; a testable bug gets a test that failed before the fix.
- `unsafe` stays in `platform`, `compose` and the few window files of `shell`.
- New dependencies need a reason. The `windows` crate is pinned to 0.62.2 on purpose.
- Older versions update themselves by relying on the release file name `smooth.exe` and the `--version` output `Smooth x.y.z`. Neither may change.

## Texts

Interface texts go through `tr("…")` with the English text as key. Every new or changed key needs a line in **every** file in `crates/core/src/lang/` except `en.txt`; `everything_has_a_translation` scans the shell sources and fails otherwise. A sentence with a value is one text with `{}`, never joined pieces. The product name comes from `smooth_core::APP`.

## Releases

The version in `Cargo.toml` (and `Cargo.lock`, via `cargo check`), the top `## x.y.z` section of `CHANGELOG.md` and the tag `vx.y.z` must agree. Pushing the tag publishes, and every running copy offers the new version within six hours. The program shows the changelog section to users and renders only headings, lists and plain sentences.
