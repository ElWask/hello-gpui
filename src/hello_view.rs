//! The content of the window: a logo, a greeting and a button that counts clicks.
//!
//! The file has three parts:
//!   1. `struct HelloView`           - the data (state)
//!   2. `impl HelloView`             - our own functions that work on that data
//!   3. `impl Render for HelloView`  - how the data becomes something on screen

// `std` is Rust's standard library, which is always available.
use std::sync::Arc;

use gpui::{Context, Image, ImageFormat, SharedString, Window, div, img, prelude::*, px, rgb};

// `include_bytes!` copies the file into the program while it compiles,
// so the finished app does not need the .svg file next to it.
// `&[u8]` is a "slice": a borrowed view of a list of bytes.
const LOGO_SVG: &[u8] = include_bytes!("../assets/logo.svg");

// Colours as hexadecimal RGB, like in CSS. `const` values are fixed at compile time,
// and `u32` is an unsigned 32-bit integer.
const BACKGROUND: u32 = 0x1e1e2e;
const TEXT: u32 = 0xcdd6f4;
const BUTTON: u32 = 0x89b4fa;
const BUTTON_HOVER: u32 = 0xb4befe;
const BUTTON_TEXT: u32 = 0x1e1e2e;

// ---------------------------------------------------------------------------
// 1. The data
// ---------------------------------------------------------------------------

/// Everything the view needs to remember.
///
/// `pub` makes the struct visible to other files. Its fields have no `pub`,
/// so only this file can touch them.
pub struct HelloView {
    /// The logo. `Arc` lets several owners share one value without copying it:
    /// here, our view and GPUI both use the same image.
    logo: Arc<Image>,
    /// Who we greet. `SharedString` is GPUI's text type; it is cheap to copy around.
    name: SharedString,
    /// How many times the button was clicked.
    clicks: u32,
}

// ---------------------------------------------------------------------------
// 2. Our own functions
// ---------------------------------------------------------------------------

impl HelloView {
    /// Creates a view. `Self` is short for `HelloView`.
    ///
    /// `&'static str` is text written directly in the source code, like "World".
    pub fn new(name: &'static str) -> Self {
        // The last expression without a semicolon is the return value.
        Self {
            // `.to_vec()` copies the bytes into a `Vec`, Rust's growable list,
            // because the image wants to own its data.
            logo: Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO_SVG.to_vec())),
            // `.into()` converts the `&str` into the field's type, `SharedString`.
            name: name.into(),
            clicks: 0,
        }
    }

    /// Runs when the button is clicked.
    ///
    /// `&mut self` means this function is allowed to change the view.
    fn add_click(&mut self, cx: &mut Context<Self>) {
        self.clicks += 1;

        // Tell GPUI that the data changed, so it draws the view again.
        // Without this line the number on screen would not update.
        cx.notify();
    }

    /// Text for the counter. `&self` means this function only reads the view.
    fn clicks_label(&self) -> String {
        // `match` compares a value with several patterns. The compiler makes sure
        // that every case is covered; `_` means "anything else".
        match self.clicks {
            0 => "Not clicked yet".to_string(),
            1 => "Clicked once".to_string(),
            // `format!` builds a String. The `!` marks it as a macro.
            _ => format!("Clicked {} times", self.clicks),
        }
    }
}

// ---------------------------------------------------------------------------
// 3. Drawing
// ---------------------------------------------------------------------------

/// `Render` is a trait defined by GPUI. By implementing it we promise that
/// `HelloView` has a `render` function, which GPUI calls when it needs to draw.
impl Render for HelloView {
    // `impl IntoElement` means "returns some type that can become a UI element".
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A `div` is a box, as in HTML. Each method returns the box again,
        // which is why the calls can be chained.
        div()
            // Layout: fill the window and stack the children in a centred column.
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            // Colours
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            // Children are drawn in the order they are added.
            // `.clone()` on an `Arc` is cheap: it adds an owner, it doesn't copy the image.
            .child(img(self.logo.clone()).size(px(96.0)))
            .child(
                div()
                    .text_size(px(32.0))
                    .child(format!("Hello, {}!", self.name)),
            )
            .child(self.clicks_label())
            .child(
                div()
                    // GPUI needs an id to track clicks on an element.
                    .id("click-button")
                    .px_4() // horizontal padding
                    .py_2() // vertical padding
                    .rounded_md()
                    .bg(rgb(BUTTON))
                    .text_color(rgb(BUTTON_TEXT))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(BUTTON_HOVER)))
                    // `cx.listener` gives the closure access to our view as `this`.
                    .on_click(cx.listener(|this, _event, _window, cx| this.add_click(cx)))
                    .child("Click me"),
            )
    }
}
