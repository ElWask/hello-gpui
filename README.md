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

There are three kinds of tests:

- **Unit tests** call a function and check the result.
- **UI tests** click the buttons in a simulated window.
- **Screenshot tests** (Windows only) draw the real window in each theme, without showing it,
  and compare it with the saved pictures in `tests/screenshots`.

They don't check minimising, closing and dragging, which the operating system handles.

### The screenshot report

After each run, open `target/screenshot-report.html`. It shows the expected picture, the actual
one and the differences in red. If you changed the look on purpose, save new pictures, look at
them, and commit them with your change:

```powershell
$env:UPDATE_SCREENSHOTS = 1; cargo test looks_right; $env:UPDATE_SCREENSHOTS = $null
```

The saved pictures were made with Windows display scaling at 100%. With another scaling the
window has more pixels, so the screenshot tests fail.

## Download the app

On every push, GitHub checks the formatting and runs the tests. If they pass, it builds the app.
Open the run in the repository's **Actions** tab and scroll down to **Artifacts**:

- `hello-gpui.exe` for Windows.
- `hello-gpui-mac.zip` for Macs with an Apple chip. Unzip it to get the app.
- `screenshot-report.html`, which is there even when a test failed.

The apps are not signed with a paid certificate, so Windows and macOS warn you the first time.
On a Mac, you can allow the app in System Settings, under Privacy & Security.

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

The title bar is hidden. Drag the empty space at the top to move the window,
and use the small buttons in the top right corner to minimise or close it. On a Mac,
the usual red, yellow and green buttons stay in the top left corner instead.

## Files

| File | What it does |
| --- | --- |
| `src/main.rs` | Starts the app and opens the window |
| `src/hello_view.rs` | The window's data, behaviour and appearance |
| `src/theme.rs` | The colours of the light and dark theme |
| `src/window_controls.rs` | The drag area and the minimise and close buttons |
| `src/screenshot_tests.rs` | Takes a picture of each theme and compares it |
| `src/screenshot_tests/` | Writes the screenshot report |
| `tests/screenshots/` | The saved pictures |
| `assets/logo.svg` | The logo shown in the window |
| `assets/sun.svg`, `assets/moon.svg` | The icons of the theme button |
| `assets/icon.ico`, `assets/icon.icns` | The same crab as a Windows and a Mac icon |
| `app.rc` | Tells Windows which icon to store in the `.exe` |
| `build.rs` | Runs before the app compiles and adds the icon |
| `packaging/Info.plist` | Tells a Mac the app's name and icon |
| `.github/workflows/ci.yml` | Tells GitHub how to test and build the app |
| `Cargo.toml` | The project's name and the libraries it uses |

Both icons were converted from `logo.svg` by hand. If you change the logo,
they do not update by themselves.
