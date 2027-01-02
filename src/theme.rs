use gpui::{Rgba, rgb};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}
#[derive(Copy, Clone)]
pub struct Palette {
    pub root_bg: Rgba,
    pub button_accent: Rgba,
    pub button_secondary: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub border: Rgba
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            root_bg: rgb(0x0D0D0D),
            button_accent: rgb(0x0b2e8c),
            button_secondary: rgb(0x262626),
            text_primary: rgb(0xFFFFFF),
            text_secondary: rgb(0xCCCCCC),
            border: rgb(0x404040)
        }
    }

    pub fn light() -> Self {
        // TODO: light
        Self {
            root_bg: rgb(0x0D0D0D),
            button_accent: rgb(0x0b2e8c),
            button_secondary: rgb(0x262626),
            text_primary: rgb(0xFFFFFF),
            text_secondary: rgb(0xCCCCCC),
            border: rgb(0x404040)
        }
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}
