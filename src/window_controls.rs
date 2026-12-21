//! Replacements for the parts of the Windows title bar, which this app hides:
//! an area to drag the window with, and small minimise and close buttons.

use gpui::{Div, Role, WindowControlArea, div, prelude::*, px};

/// An invisible area that moves the window when you drag it.
pub fn drag_area() -> Div {
    div()
        // Take all the width that the other elements in the row leave free.
        .flex_1()
        .h_full()
        .window_control_area(WindowControlArea::Drag)
}

pub fn minimise_button() -> impl IntoElement {
    // "\u{2013}" is a character written as its Unicode number: a short dash.
    window_button("Minimise", "\u{2013}", WindowControlArea::Min)
}

pub fn close_button() -> impl IntoElement {
    // The multiplication sign, which looks like a small cross.
    window_button("Close", "\u{00d7}", WindowControlArea::Close)
}

/// The look both buttons share. There is no `pub`, so only this file can use it.
fn window_button(
    name: &'static str,
    symbol: &'static str,
    area: WindowControlArea,
) -> impl IntoElement {
    div()
        // Screen readers announce this as a button with this name.
        .id(name)
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.0))
        .h_full()
        // Faint until you point at it.
        .opacity(0.4)
        .hover(|style| style.opacity(1.0))
        // Windows minimises or closes the window for us when this area is clicked.
        .window_control_area(area)
        .child(symbol)
}
