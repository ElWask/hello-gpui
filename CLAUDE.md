# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

A small GPUI desktop app whose owner is using it to learn Rust. Keep the code simple, and keep the
comments that explain Rust and GPUI ideas in plain English where they first appear. When behaviour
or files change, update `README.md` too: it has a Mermaid diagram of the update loop and a file table.

## Commands

```powershell
cargo run                            # build and open the app
cargo test                           # all tests
cargo test theme_button_switches     # tests whose name contains this text
cargo test looks_right               # only the screenshot tests
cargo fmt --check                    # CI fails if this does
cargo clippy --all-targets           # lint (not part of CI)
```

CI (`.github/workflows/ci.yml`) runs the format check and tests on Windows. If they pass, it builds a
release `.exe` and a Mac `.app` and uploads them as artifacts. It uses `--locked`, so commit
`Cargo.lock` whenever dependencies change.

- `cargo build` and `cargo run` fail with "Access is denied" while the app is open, because Windows
  locks the `.exe`. `cargo test` works with the app open.
- `link.exe` fails with LNK1104 if the path to the project is very long (260 characters or more for
  output files). Set `CARGO_TARGET_DIR` to a short folder in that case.

## Architecture

`main.rs` opens one window and picks the starting `Theme` from the system setting. `HelloView`
(`hello_view.rs`) owns all state and draws everything. Every change follows the same loop: a click
handler made with `cx.listener` calls a `&mut self` method, which changes a field and calls
`cx.notify()`, and GPUI then calls `render` again. Without `cx.notify()` the screen goes stale;
`changes_ask_for_a_redraw` tests this.

**Title bar:** `main.rs` hides the Windows one with `appears_transparent`. `HelloView::header` replaces
it, using the pieces in `window_controls.rs`. Those have no click handlers: `window_control_area` tells
Windows which area drags, minimises or closes. The header's children sit side by side on purpose. A
clickable element placed inside the drag area would be treated as part of the title bar.

On macOS the system draws its own window buttons at the top left, so `header` leaves room for them and
skips ours. The Mac version is only built in CI; nobody has checked how it looks.

**Icons:** the SVGs are compiled in with `include_bytes!` and drawn with `img()`, so their colours come
from the files, not from `Theme`. The sun only appears on the dark theme and the moon on the light one.
Buttons that only show a symbol need `.role(Role::Button)` and `.aria_label(...)`.

**App icon:** `build.rs` compiles `app.rc`, which embeds `assets/icon.ico` in the `.exe`. It must keep
resource ID 1, the one GPUI loads. CI puts `assets/icon.icns` and `packaging/Info.plist` in the Mac
`.app`. Both icons were converted from `logo.svg` by hand and do not update with it.

## Tests

Tests sit in a `#[cfg(test)]` module at the bottom of each file. UI tests use `#[gpui::test]` with a
simulated window, and find elements by the name given in `.debug_selector(...)`, which does nothing in
the real app. The `test-support` feature they need is enabled only in `[dev-dependencies]`.

`screenshot_tests.rs` checks how each theme looks. It starts the real app with a hidden window, because
GPUI cannot take screenshots without a window on Windows, and compares it with
`tests/screenshots/*.png`. Any visual change makes it fail: look at `target/screenshot-report.html`,
and if the change is intended, run the tests once with `UPDATE_SCREENSHOTS=1` and commit the new
pictures. They were made at 100% display scaling.

No test covers minimise, close or dragging. Run the app for those.

## GPUI version

GPUI is pre-1.0 and its API changes between releases, so many examples online do not match 0.3.0.
Check the source in `~/.cargo/registry/src/*/gpui-0.3.0`, which includes an `examples` folder.
