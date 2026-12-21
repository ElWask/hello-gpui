//! The program starts here. This file opens a window;
//! `hello_view.rs` decides what is drawn inside it, and `theme.rs` holds the colours.

// `mod` adds another file to the program: `mod hello_view` loads `src/hello_view.rs`.
mod hello_view;
mod theme;
mod window_controls;

// `use` brings names into scope, so we can write `App` instead of `gpui::App`.
// `prelude::*` imports GPUI's common traits (a trait is a set of methods a type can have).
use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

// `crate` means "this project".
use crate::{hello_view::HelloView, theme::Theme};

/// Every Rust program begins by running `main`.
fn main() {
    // `|cx| { ... }` is a closure: a function without a name.
    // GPUI calls it once the app is ready, and passes in `cx`, the "context",
    // which is our handle for asking GPUI to do things.
    //
    // `&mut App` is a mutable reference: we borrow the `App` and may change it,
    // but we do not own it.
    application().run(|cx: &mut App| {
        open_main_window(cx);

        // Bring the app to the front.
        cx.activate(true);
    });
}

/// Opens one window in the centre of the screen, showing a `HelloView`.
fn open_main_window(cx: &mut App) {
    // `let` creates a variable. Variables cannot change unless you write `let mut`.
    // `None` means "no particular display", so GPUI uses the main one.
    let bounds = Bounds::centered(None, size(px(480.0), px(320.0)), cx);

    let options = WindowOptions {
        // This setting is optional, so its value is wrapped in `Some(...)`.
        // Rust uses `Some` / `None` where other languages use null.
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        // Hide the Windows title bar. `window_controls.rs` draws what replaces it.
        titlebar: Some(TitlebarOptions {
            // Windows still shows the title in the taskbar.
            title: Some("Hello GPUI".into()),
            appears_transparent: true,
            ..Default::default()
        }),
        // Use the default value for every other field.
        ..Default::default()
    };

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
