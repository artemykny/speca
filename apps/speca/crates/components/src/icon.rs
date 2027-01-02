use gpui::{Hsla, Styled, Svg, px, svg};

macro_rules! icons {
    ($($name:ident => $asset:literal),+ $(,)?) => {
        #[derive(Clone, Copy)]
        pub enum Icon {
            $($name,)+
        }

        impl Icon {
            pub const ALL: &[(Self, &str)] = &[$((Self::$name, stringify!($name)),)+];

            fn data(self) -> &'static [u8] {
                match self {
                    $(Self::$name => include_bytes!(concat!("../assets/icons/", $asset, ".svg")),)+
                }
            }
        }
    };
}

// Phosphor Icons 2.1.10, matching the design system.
icons! {
    Layers => "stack",
    Colors => "palette",
    Type => "text-t",
    Button => "cursor-click",
    Checkbox => "check-square",
    Toggle => "toggle-right",
    Tag => "tag",
    Tabs => "tabs",
    PanelLeft => "sidebar-simple",
    Search => "magnifying-glass",
    Eye => "eye",
    Close => "x",
    ChevronRight => "caret-right",
    ChevronDown => "caret-down",
    Check => "check-bold",
    Plus => "plus",
    ArrowRight => "arrow-right",
    Reset => "arrow-counter-clockwise",
    Grid => "squares-four",
    Expand => "corners-out",
    Collapse => "corners-in",
    Sun => "sun",
    Moon => "moon",
    Branch => "git-branch",
    File => "file",
    Folder => "folder",
    Lock => "lock",
    Box => "cube",
    ArrowDown => "arrow-down",
    ArrowUp => "arrow-up",
    Copy => "copy",
    Chat => "chat",
    Paperclip => "paperclip",
    ThumbsUp => "thumbs-up",
    ThumbsDown => "thumbs-down",
    Play => "play",
    Stop => "stop",
    CheckCircle => "check-circle",
    Code => "code",
    Warning => "warning",
    Clock => "clock",
    ChevronLeft => "caret-left",
    Pencil => "pencil",
    Info => "info",
    XCircle => "xcircle",
    Spinner => "spinner",
    ChevronUp => "caret-up",
    More => "dots-three",
    ArrowLeft => "arrow-left",
    ChartBar => "chart-bar",
    Table => "table",
    Rows => "rows",
    Columns => "columns",
    Keyboard => "keyboard",
    User => "user",
    Minus => "minus",
    TextB => "text-b",
    TextAlignLeft => "text-align-left",
    TextAlignCenter => "text-align-center",
    TextAlignRight => "text-align-right",
    FileText => "file-text",
    Robot => "robot",
    ArrowClockwise => "arrow-clockwise",
    ArrowSquareOut => "arrow-square-out",
    ChatCircle => "chat-circle",
    DownloadSimple => "download-simple",
    Gear => "gear",
    Lightning => "lightning-fill",
    GitCommit => "git-commit",
    GitDiff => "git-diff",
    Square => "square",
    Sidebar => "sidebar",
    CheckRegular => "check",
}

impl Icon {
    pub fn render(self, size: f32, color: Hsla) -> Svg {
        svg()
            .data(self.data())
            .size(px(size))
            .flex_none()
            .text_color(color)
    }
}
