use gpui::{App, BoxShadow, Hsla, Styled, WindowAppearance, px, rgb};
use std::borrow::Cow;

#[cfg(target_os = "macos")]
pub const FONT_FAMILY: &str = "GeistMac";
#[cfg(not(target_os = "macos"))]
pub const FONT_FAMILY: &str = "Geist";

pub fn load_fonts(cx: &App) {
    #[cfg(target_os = "macos")]
    {
        use objc2_foundation::{NSDictionary, NSNumber, NSString, NSUserDefaults, ns_string};

        // Match the web system's grayscale antialiasing. Registration only supplies
        // a process-local fallback, so an explicit user preference still wins.
        let defaults = NSDictionary::<NSString>::from_slices(
            &[ns_string!("AppleFontSmoothing")],
            &[&*NSNumber::new_i32(0)],
        );
        // SAFETY: The dictionary contains a string key and a property-list number.
        unsafe { NSUserDefaults::standardUserDefaults().registerDefaults(&defaults) };
    }

    // GPUI selects the closest available face by weight.
    #[cfg(target_os = "macos")]
    let faces: &[&'static [u8]] = &[
        include_bytes!("../assets/fonts/GeistMac-Regular.ttf"),
        include_bytes!("../assets/fonts/GeistMac-Medium.ttf"),
        include_bytes!("../assets/fonts/GeistMac-SemiBold.ttf"),
    ];
    #[cfg(not(target_os = "macos"))]
    let faces: &[&'static [u8]] = &[
        include_bytes!("../assets/fonts/Geist-Regular.ttf"),
        include_bytes!("../assets/fonts/Geist-Medium.ttf"),
        include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    ];
    cx.text_system()
        .add_fonts(faces.iter().copied().map(Cow::Borrowed).collect())
        .expect("embedded Geist fonts must load");
}

/// The workspace's text metrics, independent of emphasis and color.
pub trait UiText: Styled {
    fn ui_text(self) -> Self {
        self.text_size(px(13.)).line_height(px(19.))
    }

    fn meta_text(self) -> Self {
        self.text_size(px(12.)).line_height(px(16.))
    }

    fn compact_text(self) -> Self {
        self.text_size(px(13.)).line_height(px(18.))
    }

    fn compact_meta_text(self) -> Self {
        self.text_size(px(11.5)).line_height(px(15.))
    }

    fn heading_text(self) -> Self {
        self.text_size(px(16.)).line_height(px(24.))
    }
}

impl<T: Styled> UiText for T {}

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
    pub const CONTROL_HEIGHT: f32 = 32.;
    pub const SMALL_CONTROL_HEIGHT: f32 = 28.;

    pub const RADIUS_LG: f32 = 8.;
    pub const RADIUS_SM: f32 = Self::RADIUS_LG * 0.6;
    pub const RADIUS_MD: f32 = Self::RADIUS_LG * 0.8;
    pub const RADIUS_XL: f32 = Self::RADIUS_LG * 1.4;
    pub const RADIUS_2XL: f32 = Self::RADIUS_LG * 1.8;
    pub const RADIUS_3XL: f32 = Self::RADIUS_LG * 2.2;
    pub const RADIUS_4XL: f32 = Self::RADIUS_LG * 2.6;

    pub fn blue(self) -> Hsla {
        if self.dark { self.chart[1] } else { self.ring }
    }

    pub fn selection_fill(self) -> Hsla {
        self.blue().opacity(if self.dark { 0.27 } else { 0.14 })
    }

    pub fn pressed_fill(self) -> Hsla {
        self.blue().opacity(if self.dark { 0.32 } else { 0.19 })
    }

    pub fn selection_text(self) -> Hsla {
        self.foreground
            .blend(self.blue().opacity(if self.dark { 0.25 } else { 0.55 }))
    }

    pub fn secondary_hover(self) -> Hsla {
        self.accent
    }

    pub fn focus_ring(self, opacity: f32) -> BoxShadow {
        BoxShadow::new(px(0.), px(0.), self.ring.opacity(opacity)).spread_radius(px(3.))
    }

    pub fn surface_ring(self) -> BoxShadow {
        let color = self.foreground.opacity(if self.dark { 0.1 } else { 0.05 });
        BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.))
    }

    pub fn shadow_lg(self) -> Vec<BoxShadow> {
        // GPUI takes the Gaussian standard deviation, half the CSS blur radius.
        let color = Hsla::from(rgb(0x141820));
        vec![
            BoxShadow::new(px(0.), px(2.), color.opacity(0.12))
                .blur_radius(px(2.5))
                .spread_radius(px(-2.)),
            BoxShadow::new(px(0.), px(12.), color.opacity(0.2))
                .blur_radius(px(18.))
                .spread_radius(px(-12.)),
        ]
    }

    pub fn shadow_xl(self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(16.), Hsla::from(rgb(0x0c1018)).opacity(0.28))
                .blur_radius(px(32.))
                .spread_radius(px(-16.)),
        ]
    }

    pub fn popup_shadows(self) -> Vec<BoxShadow> {
        let mut shadows = self.shadow_lg();
        shadows.push(self.surface_ring());
        shadows
    }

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
