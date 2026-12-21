//! The colours of the app, in a light and a dark version.

use gpui::WindowAppearance;

/// An `enum` is a type whose value is exactly one of the listed variants.
///
/// `derive` asks the compiler to write common code for us:
/// `Clone` and `Copy` let us pass the value around freely, like a number.
#[derive(Clone, Copy)]
pub enum Theme {
    Light,
    Dark,
}

/// The colours a theme provides, as hexadecimal RGB like in CSS.
/// `u32` is an unsigned 32-bit integer.
pub struct Colors {
    pub background: u32,
    pub text: u32,
    pub button: u32,
    pub button_hover: u32,
    pub button_text: u32,
}

impl Theme {
    /// Picks the theme that matches the system setting.
    pub fn from_system(appearance: WindowAppearance) -> Self {
        // `|` means "or": two patterns can share one result.
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Theme::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Theme::Dark,
        }
    }

    /// Returns the other theme. It does not change the current one.
    pub fn opposite(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }

    /// The colours to draw with.
    pub fn colors(self) -> Colors {
        match self {
            Theme::Light => Colors {
                background: 0xeff1f5,
                text: 0x4c4f69,
                button: 0x1e66f5,
                button_hover: 0x1a56d0,
                button_text: 0xffffff,
            },
            Theme::Dark => Colors {
                background: 0x1e1e2e,
                text: 0xcdd6f4,
                button: 0x89b4fa,
                button_hover: 0xb4befe,
                button_text: 0x1e1e2e,
            },
        }
    }
}
