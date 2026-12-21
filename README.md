# hello-gpui

<img src="assets/logo.svg" alt="A smiling orange crab" width="96">

A small "Hello, World!" desktop app for learning Rust, built with
[GPUI](https://gpui.rs), the UI framework behind the Zed editor.
It shows a logo, a greeting and a button that counts clicks, in a light or dark theme.

## Run it

You need [Rust](https://rustup.rs) and, on Windows, the Microsoft C++ Build Tools.
From this folder:

```powershell
cargo run
```

The first build compiles all of GPUI, so it is much slower than later ones.
Close the app before you build again: Windows can't replace an `.exe` that is running.

## Test it

```powershell
cargo test
```

The tests sit at the bottom of `src/theme.rs` and `src/hello_view.rs`. Some call a function
and check the result; others click the buttons in a simulated window that never appears on screen.
They don't check colours or layout, or minimising, closing and dragging, which Windows handles.

On GitHub, `.github/workflows/ci.yml` checks the formatting, runs the tests and builds the app
on every push.

## How it works

```mermaid
flowchart TD
    subgraph start["Starting up: main.rs"]
        main["main()"] --> open["open_main_window()"]
        open --> create["HelloView::new()<br/>clicks = 0"]
    end

    subgraph view["While running: hello_view.rs"]
        render["render()<br/>describes the window"] --> screen["GPUI draws the window"]
        screen -->|"you click the button"| addClick["add_click()<br/>clicks += 1"]
        addClick --> notify["cx.notify()<br/>'my data changed'"]
        notify -->|"GPUI calls render() again"| render
    end

    create --> render
```

1. **Starting up:** `main` starts GPUI and opens a window. The window's content is a
   `HelloView`, a struct that holds the app's data: the logo, the name,
   the click count and the theme.
2. **Drawing:** GPUI calls `render`, which describes what the window should look like
   for the current data.
3. **Clicking:** the button calls `add_click`, which changes the data. `cx.notify()` tells
   GPUI about it, and GPUI calls `render` again.

The sun or moon button in the top left corner follows the same loop: it calls `switch_theme`,
which changes the theme instead of the click count. The app starts with the theme that
matches your system setting, and does not remember your choice after you close it.

The code never edits the text on screen directly. It changes the data, and the window follows.

The Windows title bar is hidden. Drag the empty space at the top to move the window,
and use the small buttons in the top right corner to minimise or close it.

## Files

| File | What it does |
| --- | --- |
| `src/main.rs` | Starts the app and opens the window |
| `src/hello_view.rs` | The window's data, behaviour and appearance |
| `src/theme.rs` | The colours of the light and dark theme |
| `src/window_controls.rs` | The drag area and the minimise and close buttons |
| `assets/logo.svg` | The logo shown in the window |
| `assets/sun.svg`, `assets/moon.svg` | The icons of the theme button |
| `assets/icon.ico` | The same crab as a Windows icon |
| `app.rc` | Tells Windows which icon to store in the `.exe` |
| `build.rs` | Runs before the app compiles and adds the icon |
| `.github/workflows/ci.yml` | Tells GitHub how to test the app |
| `Cargo.toml` | The project's name and the libraries it uses |

`icon.ico` was converted from `logo.svg` by hand. If you change the logo,
the icon does not update by itself.
