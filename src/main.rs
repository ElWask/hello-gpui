//! The program starts here. This file opens a window;
//! `hello_view.rs` decides what is drawn inside it, and `theme.rs` holds the colours.

// Don't open a black console window next to the finished app on Windows.
// Debug builds (`cargo run`) keep it, so you can still see messages there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// `mod` adds another file to the program: `mod hello_view` loads `src/hello_view.rs`.
mod hello_view;
mod theme;
mod window_controls;

// Only when testing, and only on Windows, where the saved screenshots were made.
#[cfg(all(test, target_os = "windows"))]
mod screenshot_tests;

// `use` brings names into scope, so we can write `App` instead of `gpui::App`.
// `prelude::*` imports GPUI's common traits (a trait is a set of methods a type can have).
use gpui::{
    App, Bounds, Pixels, QuitMode, Size, TitlebarOptions, WindowBounds, WindowOptions, prelude::*,
    px, size,
};
use gpui_platform::application;

// `crate` means "this project".
use crate::{hello_view::HelloView, theme::Theme};

/// Width and height. `px` means pixels, before Windows applies its display scaling.
const WINDOW_SIZE: Size<Pixels> = size(px(480.0), px(320.0));

/// Every Rust program begins by running `main`.
fn main() {
    // `|cx| { ... }` is a closure: a function without a name.
    // GPUI calls it once the app is ready, and passes in `cx`, the "context",
    // which is our handle for asking GPUI to do things.
    //
    // `&mut App` is a mutable reference: we borrow the `App` and may change it,
    // but we do not own it.
    application().run(|cx: &mut App| {
        // Mac apps normally stay open without a window. This one has nothing to do then.
        cx.set_quit_mode(QuitMode::LastWindowClosed);

        open_main_window(cx);

        // Bring the app to the front.
        cx.activate(true);
    });
}

/// Opens one window, showing a `HelloView`.
fn open_main_window(cx: &mut App) {
    let options = window_options(cx);

    // The second argument is a closure that creates the window's content.
    cx.open_window(options, |window, cx| {
        // Start with the theme that matches the system's light or dark setting.
        let theme = Theme::from_system(window.appearance());

        // `cx.new` hands our view over to GPUI, which owns it from then on.
        // `_cx` starts with an underscore because we don't use it.
        cx.new(|_cx| HelloView::new("World", theme))
    })
    // Let this finish in the background, and log the error if it fails.
    .detach_and_log_err(cx);
}

/// The window's settings: its size, its place in the centre of the screen and no title bar.
fn window_options(cx: &App) -> WindowOptions {
    // `let` creates a variable. Variables cannot change unless you write `let mut`.
    // `None` means "no particular display", so GPUI uses the main one.
    let bounds = Bounds::centered(None, WINDOW_SIZE, cx);

    // There is no semicolon after this value, so the function returns it.
    WindowOptions {
        // This setting is optional, so its value is wrapped in `Some(...)`.
        // Rust uses `Some` / `None` where other languages use null.
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        // Hide the title bar. `window_controls.rs` draws what replaces it.
        titlebar: Some(TitlebarOptions {
            // Windows still shows the title in the taskbar.
            title: Some("Hello GPUI".into()),
            appears_transparent: true,
            ..Default::default()
        }),
        // Use the default value for every other field.
        ..Default::default()
    }
}
