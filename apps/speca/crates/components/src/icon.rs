use gpui::{Hsla, Styled, Svg, px, svg};

#[derive(Clone, Copy)]
pub enum Icon {
    Layers,
    Colors,
    Type,
    Button,
    Checkbox,
    Toggle,
    Tag,
    Tabs,
    PanelLeft,
    Search,
    Close,
    ChevronRight,
    ChevronDown,
    Check,
    Plus,
    ArrowRight,
    Reset,
    Grid,
    Expand,
    Collapse,
    Sun,
    Moon,
    Branch,
    File,
    Folder,
    Box,
}

impl Icon {
    pub fn render(self, size: f32, color: Hsla) -> Svg {
        // Phosphor Icons 2.1.10, matching the design system.
        let data: &[u8] = match self {
            Self::Layers => include_bytes!("../assets/icons/stack.svg"),
            Self::Colors => include_bytes!("../assets/icons/palette.svg"),
            Self::Type => include_bytes!("../assets/icons/text-t.svg"),
            Self::Button => include_bytes!("../assets/icons/cursor-click.svg"),
            Self::Checkbox => include_bytes!("../assets/icons/check-square.svg"),
            Self::Toggle => include_bytes!("../assets/icons/toggle-right.svg"),
            Self::Tag => include_bytes!("../assets/icons/tag.svg"),
            Self::Tabs => include_bytes!("../assets/icons/tabs.svg"),
            Self::PanelLeft => include_bytes!("../assets/icons/sidebar-simple.svg"),
            Self::Search => include_bytes!("../assets/icons/magnifying-glass.svg"),
            Self::Close => include_bytes!("../assets/icons/x.svg"),
            Self::ChevronRight => include_bytes!("../assets/icons/caret-right.svg"),
            Self::ChevronDown => include_bytes!("../assets/icons/caret-down.svg"),
            Self::Check => include_bytes!("../assets/icons/check-bold.svg"),
            Self::Plus => include_bytes!("../assets/icons/plus.svg"),
            Self::ArrowRight => include_bytes!("../assets/icons/arrow-right.svg"),
            Self::Reset => include_bytes!("../assets/icons/arrow-counter-clockwise.svg"),
            Self::Grid => include_bytes!("../assets/icons/squares-four.svg"),
            Self::Expand => include_bytes!("../assets/icons/corners-out.svg"),
            Self::Collapse => include_bytes!("../assets/icons/corners-in.svg"),
            Self::Sun => include_bytes!("../assets/icons/sun.svg"),
            Self::Moon => include_bytes!("../assets/icons/moon.svg"),
            Self::Branch => include_bytes!("../assets/icons/git-branch.svg"),
            Self::File => include_bytes!("../assets/icons/file.svg"),
            Self::Folder => include_bytes!("../assets/icons/folder.svg"),
            Self::Box => include_bytes!("../assets/icons/cube.svg"),
        };
        svg()
            .data(data)
            .size(px(size))
            .flex_none()
            .text_color(color)
    }
}
