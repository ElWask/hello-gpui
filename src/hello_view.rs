//! The content of the window: a logo, a greeting, a button that counts
//! clicks and a button that switches between the light and dark theme.
//!
//! The file has three parts:
//!   1. `struct HelloView`           - the data (state)
//!   2. `impl HelloView`             - our own functions that work on that data
//!   3. `impl Render for HelloView`  - how the data becomes something on screen

// `std` is Rust's standard library, which is always available.
use std::sync::Arc;

use gpui::{
    Context, Div, Image, ImageFormat, Role, SharedString, Window, div, img, prelude::*, px, rgb,
};

use crate::theme::Theme;
use crate::window_controls::{close_button, drag_area, minimise_button};

// `include_bytes!` copies the file into the program while it compiles,
// so the finished app does not need the .svg files next to it.
// `&[u8]` is a "slice": a borrowed view of a list of bytes.
const LOGO_SVG: &[u8] = include_bytes!("../assets/logo.svg");
const SUN_SVG: &[u8] = include_bytes!("../assets/sun.svg");
const MOON_SVG: &[u8] = include_bytes!("../assets/moon.svg");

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
    /// The two icons of the theme button.
    sun: Arc<Image>,
    moon: Arc<Image>,
    /// Who we greet. `SharedString` is GPUI's text type; it is cheap to copy around.
    name: SharedString,
    /// How many times the button was clicked.
    clicks: u32,
    /// Which colours to draw with.
    theme: Theme,
}

// ---------------------------------------------------------------------------
// 2. Our own functions
// ---------------------------------------------------------------------------

impl HelloView {
    /// Creates a view. `Self` is short for `HelloView`.
    ///
    /// `&'static str` is text written directly in the source code, like "World".
    pub fn new(name: &'static str, theme: Theme) -> Self {
        // The last expression without a semicolon is the return value.
        Self {
            logo: load_svg(LOGO_SVG),
            sun: load_svg(SUN_SVG),
            moon: load_svg(MOON_SVG),
            // `.into()` converts the `&str` into the field's type, `SharedString`.
            name: name.into(),
            clicks: 0,
            // Short for `theme: theme`.
            theme,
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

    /// Runs when the theme button is clicked.
    fn switch_theme(&mut self, cx: &mut Context<Self>) {
        self.theme = self.theme.opposite();
        cx.notify();
    }

    /// The icon of the theme you would switch to.
    fn theme_icon(&self) -> Arc<Image> {
        // `.clone()` on an `Arc` is cheap: it adds an owner, it doesn't copy the image.
        match self.theme {
            Theme::Light => self.moon.clone(),
            Theme::Dark => self.sun.clone(),
        }
    }

    /// The row at the top of the window, in place of the Windows title bar.
    fn header(&self, cx: &mut Context<Self>) -> Div {
        // `cfg!` is true or false depending on the system the app is built for.
        // A Mac always draws its own close and minimise buttons, in the top left corner.
        let is_mac = cfg!(target_os = "macos");

        div()
            // `absolute` takes the row out of the column, so we can pin it to the top.
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(32.0))
            .flex()
            .items_center()
            .child(
                div()
                    .id("theme-button")
                    // A name the tests use to find the button. Does nothing in the real app.
                    .debug_selector(|| "theme-button".into())
                    // The button only shows an icon, so give screen readers a name to announce.
                    .role(Role::Button)
                    .aria_label("Switch theme")
                    .px_3()
                    .opacity(0.6)
                    .hover(|style| style.opacity(1.0))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _event, _window, cx| this.switch_theme(cx)))
                    .child(img(self.theme_icon()).size(px(18.0))),
            )
            .child(drag_area())
            // `when` only applies the change if the condition is true.
            .when(is_mac, |row| row.pl(px(72.0)))
            .when(!is_mac, |row| {
                row.child(minimise_button()).child(close_button())
            })
    }

    /// GPUI loads images in the background. The screenshot tests wait until they are ready.
    #[cfg(all(test, target_os = "windows"))]
    pub fn images_are_loaded(&self, window: &mut Window, cx: &mut gpui::App) -> bool {
        [&self.logo, &self.sun, &self.moon]
            .into_iter()
            .all(|image| image.clone().get_render_image(window, cx).is_some())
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

/// Turns the bytes of an SVG file into an image that GPUI can draw.
/// This function stands outside `impl` because it does not need a `HelloView`.
fn load_svg(bytes: &[u8]) -> Arc<Image> {
    // `.to_vec()` copies the bytes into a `Vec`, Rust's growable list,
    // because the image wants to own its data.
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}

// ---------------------------------------------------------------------------
// 3. Drawing
// ---------------------------------------------------------------------------

/// `Render` is a trait defined by GPUI. By implementing it we promise that
/// `HelloView` has a `render` function, which GPUI calls when it needs to draw.
impl Render for HelloView {
    // `impl IntoElement` means "returns some type that can become a UI element".
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = self.theme.colors();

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
            .bg(rgb(colors.background))
            .text_color(rgb(colors.text))
            // Children are drawn in the order they are added.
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
                    .debug_selector(|| "click-button".into())
                    .px_4() // horizontal padding
                    .py_2() // vertical padding
                    .rounded_md()
                    .bg(rgb(colors.button))
                    .text_color(rgb(colors.button_text))
                    .cursor_pointer()
                    // `move` gives the closure its own copy of the colour it uses,
                    // because GPUI calls it after this function has finished.
                    .hover(move |style| style.bg(rgb(colors.button_hover)))
                    // `cx.listener` gives the closure access to our view as `this`.
                    .on_click(cx.listener(|this, _event, _window, cx| this.add_click(cx)))
                    .child("Click me"),
            )
            .child(self.header(cx))
    }
}

// ---------------------------------------------------------------------------
// Tests: run them with `cargo test`
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{Modifiers, TestAppContext, VisualTestContext};

    use super::*;

    /// Clicks the middle of the element with this `debug_selector` name.
    fn click(cx: &mut VisualTestContext, name: &'static str) {
        // `expect` stops the test with this message if the element was not drawn.
        let bounds = cx.debug_bounds(name).expect("element is not on screen");
        cx.simulate_click(bounds.center(), Modifiers::default());
    }

    #[test]
    fn label_matches_the_number_of_clicks() {
        let mut view = HelloView::new("Test", Theme::Dark);
        assert_eq!(view.clicks_label(), "Not clicked yet");

        view.clicks = 1;
        assert_eq!(view.clicks_label(), "Clicked once");

        view.clicks = 2;
        assert_eq!(view.clicks_label(), "Clicked 2 times");
    }

    // `#[gpui::test]` gives the test a simulated app, `cx`.
    // Its windows are not shown on screen.
    #[gpui::test]
    fn click_button_counts_clicks(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| HelloView::new("Test", Theme::Dark));

        click(cx, "click-button");
        click(cx, "click-button");

        view.read_with(cx, |view, _| {
            assert_eq!(view.clicks, 2);
            assert_eq!(view.theme, Theme::Dark);
        });
    }

    #[gpui::test]
    fn theme_button_switches_there_and_back(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| HelloView::new("Test", Theme::Dark));

        click(cx, "click-button");
        click(cx, "theme-button");
        view.read_with(cx, |view, _| {
            assert_eq!(view.theme, Theme::Light);
            // Switching the theme must not reset the counter.
            assert_eq!(view.clicks, 1);
        });

        click(cx, "theme-button");
        view.read_with(cx, |view, _| assert_eq!(view.theme, Theme::Dark));
    }

    /// Forgetting `cx.notify()` changes the data but leaves the old text on screen.
    #[gpui::test]
    fn changes_ask_for_a_redraw(cx: &mut TestAppContext) {
        let (view, cx) = cx.add_window_view(|_, _| HelloView::new("Test", Theme::Dark));

        // `Rc` shares the counter between this test and the closure,
        // and `Cell` allows changing it while it is shared.
        let redraws = Rc::new(Cell::new(0));
        let counter = redraws.clone();
        let _subscription =
            cx.update(|_, cx| cx.observe(&view, move |_, _| counter.set(counter.get() + 1)));

        view.update(cx, |view, cx| view.add_click(cx));
        assert_eq!(redraws.get(), 1);

        view.update(cx, |view, cx| view.switch_theme(cx));
        assert_eq!(redraws.get(), 2);
    }
}
