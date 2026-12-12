use gpui::{App, Hsla, WindowAppearance, rgb};
use std::borrow::Cow;

pub const FONT_FAMILY: &str = "Geist";

pub fn load_fonts(cx: &App) {
    // GPUI selects the closest available face by weight.
    let faces: &[&'static [u8]] = &[
        include_bytes!("../assets/fonts/Geist-Regular.ttf"),
        include_bytes!("../assets/fonts/Geist-Medium.ttf"),
        include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    ];
    cx.text_system()
        .add_fonts(faces.iter().copied().map(Cow::Borrowed).collect())
        .expect("embedded Geist fonts must load");
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub popover: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub destructive: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub sidebar: Hsla,
    pub chart: [Hsla; 5],
}

impl Theme {
    pub fn from_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            background: rgb(0xffffff).into(),
            foreground: rgb(0x202124).into(),
            card: rgb(0xfafafb).into(),
            popover: rgb(0xffffff).into(),
            primary: rgb(0x232427).into(),
            primary_foreground: rgb(0xffffff).into(),
            secondary: rgb(0xeeeff1).into(),
            muted: rgb(0xf5f5f7).into(),
            muted_foreground: rgb(0x62646b).into(),
            accent: rgb(0xe9eaed).into(),
            destructive: rgb(0xb32c3a).into(),
            border: rgb(0xdfe0e4).into(),
            input: rgb(0x91939a).into(),
            ring: rgb(0x3569ae).into(),
            sidebar: rgb(0xf7f7f8).into(),
            chart: [0x364e69, 0x6b8ca5, 0x60867f, 0x8b789e, 0xa27d5f].map(|v| rgb(v).into()),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            background: rgb(0x0b0b0b).into(),
            foreground: rgb(0xf1f1f1).into(),
            card: rgb(0x171717).into(),
            popover: rgb(0x202020).into(),
            primary: rgb(0xededed).into(),
            primary_foreground: rgb(0x171717).into(),
            secondary: rgb(0x282828).into(),
            muted: rgb(0x1c1c1c).into(),
            muted_foreground: rgb(0xababab).into(),
            accent: rgb(0x303030).into(),
            destructive: rgb(0xff98a0).into(),
            border: rgb(0x323232).into(),
            input: rgb(0x747474).into(),
            ring: rgb(0xc6c6c6).into(),
            sidebar: rgb(0x111111).into(),
            chart: [0xcccccc, 0x77a1bd, 0x83b2a8, 0xb399c6, 0xc4a083].map(|v| rgb(v).into()),
        }
    }
}
