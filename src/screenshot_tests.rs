//! Screenshot tests: draw the real window, once per theme, and compare it with a
//! saved picture in `tests/screenshots`.
//!
//! The window is never shown on screen. After each run, open
//! `target/screenshot-report.html` to see the pictures side by side.
//!
//! If you changed the look on purpose, save new pictures with:
//!     $env:UPDATE_SCREENSHOTS = 1; cargo test looks_right; $env:UPDATE_SCREENSHOTS = $null

mod report;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use gpui::{App, InputEvent, MouseMoveEvent, point, prelude::*, px};
use image::{Rgba, RgbaImage};

use crate::{WINDOW_SIZE, hello_view::HelloView, theme::Theme, window_options};

/// Graphics cards draw text edges slightly differently, so we allow small differences.
/// A pixel counts as different if its red, green or blue is off by more than this (0-255).
const COLOR_TOLERANCE: u8 = 8;
/// The test fails if more than this share of all pixels is different.
const MAX_DIFFERENT_PERCENT: f64 = 0.05;

#[test]
fn light_theme_looks_right() {
    check_screenshot("light", Theme::Light);
}

#[test]
fn dark_theme_looks_right() {
    check_screenshot("dark", Theme::Dark);
}

fn check_screenshot(name: &str, theme: Theme) {
    // Rust runs tests at the same time, but only one of these apps should be open at once.
    // A `Mutex` lets one test through and makes the other wait.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);

    let actual = take_screenshot(theme);
    let path = saved_screenshot(name);

    if std::env::var_os("UPDATE_SCREENSHOTS").is_some() {
        actual.save(&path).expect("could not save the screenshot");
        return;
    }

    let expected = image::open(&path)
        .expect("no saved screenshot: run once with UPDATE_SCREENSHOTS")
        .to_rgba8();
    let (difference, percent) = compare(&expected, &actual);
    let passed = percent <= MAX_DIFFERENT_PERCENT;
    report::add(name, passed, percent, [&expected, &actual, &difference]);

    assert!(
        passed,
        "the {name} theme looks different: {percent:.2}% of the pixels changed. \
         Expected {:?} pixels, got {:?}. See target/screenshot-report.html",
        expected.dimensions(),
        actual.dimensions(),
    );
}

fn saved_screenshot(name: &str) -> PathBuf {
    // `env!` reads a value while compiling: here, the folder that contains Cargo.toml.
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/screenshots/{name}.png"))
}

/// Starts the real app with a hidden window and returns a picture of it.
fn take_screenshot(theme: Theme) -> RgbaImage {
    // The app fills this in, and we read it after the app has closed.
    let screenshot = Rc::new(RefCell::new(None));
    let result = screenshot.clone();

    gpui_platform::application().run(move |cx: &mut App| {
        let mut options = window_options(cx);
        options.show = false;
        options.focus = false;

        // `async` code can wait without blocking the app, which is still loading the images.
        cx.spawn(async move |cx| {
            let window = cx
                .open_window(options, move |_, cx| {
                    cx.new(|_| HelloView::new("World", theme))
                })
                .await
                .expect("could not open the window");

            // Windows ignores the size in `options` until the window is shown, so set it here.
            window
                .update(cx, |_, window, _| window.resize(WINDOW_SIZE))
                .expect("the window was closed");

            // Try up to 100 times, which is 5 seconds.
            for _ in 0..100 {
                let ready = window.update(cx, |view, window, cx| {
                    window.viewport_size() == WINDOW_SIZE && view.images_are_loaded(window, cx)
                });
                if ready.expect("the window was closed") {
                    let picture = cx.update_window(window.into(), |_, window, cx| {
                        // Pretend that the mouse is outside the window, wherever it really is,
                        // so that no button is drawn as if you point at it.
                        let mouse_outside = MouseMoveEvent {
                            position: point(px(-1.0), px(-1.0)),
                            ..Default::default()
                        };
                        window.dispatch_event(mouse_outside.to_platform_input(), cx);
                        window.draw(cx).clear(cx);
                        window.render_to_image()
                    });
                    // The first `expect` is for a closed window, the second for failed drawing.
                    let picture = picture.expect("the window was closed");
                    *result.borrow_mut() = Some(picture.expect("could not draw the window"));
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });

    screenshot.take().expect("the window was not ready in time")
}

/// Returns a picture with the different pixels in red, and how many there are in percent.
fn compare(expected: &RgbaImage, actual: &RgbaImage) -> (RgbaImage, f64) {
    if expected.dimensions() != actual.dimensions() {
        return (actual.clone(), 100.0);
    }

    let mut different = 0;
    let picture = RgbaImage::from_fn(actual.width(), actual.height(), |x, y| {
        let (a, b) = (expected.get_pixel(x, y), actual.get_pixel(x, y));
        // `zip` walks through both lists together: red with red, green with green...
        let is_different =
            a.0.iter()
                .zip(b.0)
                .any(|(a, b)| a.abs_diff(b) > COLOR_TOLERANCE);
        if is_different {
            different += 1;
            Rgba([255, 0, 60, 255])
        } else {
            // Show unchanged pixels very faintly, so you can see where the red ones are.
            let gray = (u32::from(b[0]) + u32::from(b[1]) + u32::from(b[2])) / 3;
            let faint = 215 + (gray * 40 / 255) as u8;
            Rgba([faint, faint, faint, 255])
        }
    });

    let total = actual.width() * actual.height();
    (picture, 100.0 * f64::from(different) / f64::from(total))
}
