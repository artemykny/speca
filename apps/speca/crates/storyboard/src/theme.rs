mod menu;

use crate::{preview::Tooltip, sidebar::action};
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, Hsla, Pixels, Role, Size, Stateful,
    Window, div, prelude::*, px, rgb,
};
use std::rc::Rc;

/// The viewer's colors and controls. Each catalog can use its own design system.
#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub background: Hsla,
    pub foreground: Hsla,
    pub popover: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub destructive: Hsla,
    pub border: Hsla,
    pub ring: Hsla,
    pub sidebar: Hsla,
    pub changed: Hsla,
    pub font_family: Option<&'static str>,
    pub widgets: &'static dyn Widgets,
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        let color = |light, night| rgb(if dark { night } else { light }).into();
        Self {
            dark,
            background: color(0xffffff, 0x15171b),
            foreground: color(0x191b21, 0xf6f7fa),
            popover: color(0xffffff, 0x20232b),
            primary: color(0x1e293b, 0xf1f5f9),
            primary_foreground: color(0xffffff, 0x111827),
            secondary: color(0xeceef1, 0x282c33),
            muted: color(0xf5f6f7, 0x202329),
            muted_foreground: color(0x596171, 0xa9b1be),
            accent: color(0xe5eaf2, 0x353c47),
            destructive: color(0xb12c43, 0xff94a1),
            border: color(0xdce0e7, 0x363a42),
            ring: color(0x346ab0, 0x84b0ff),
            sidebar: color(0xf8f9fb, 0x1c1e24),
            changed: color(0x346ab0, 0x84b0ff),
            font_family: None,
            widgets: &Native,
        }
    }

    pub(crate) fn focus_ring(self, opacity: f32) -> BoxShadow {
        BoxShadow::new(px(0.), px(0.), self.ring.opacity(opacity)).spread_radius(px(3.))
    }

    pub(crate) fn surface_ring(self) -> BoxShadow {
        let color = self.foreground.opacity(if self.dark { 0.1 } else { 0.05 });
        BoxShadow::new(px(0.), px(0.), color).spread_radius(px(1.))
    }

    pub(crate) fn popup_shadows(self) -> Vec<BoxShadow> {
        self.widgets.popup_shadows(self)
    }
}

#[derive(Clone, Copy)]
pub enum Symbol {
    ArrowClockwise,
    ArrowRight,
    Box,
    Button,
    Check,
    ChevronDown,
    ChevronRight,
    Close,
    Collapse,
    Colors,
    Copy,
    Expand,
    GitDiff,
    Grid,
    Layers,
    Moon,
    PanelLeft,
    Reset,
    Search,
    Sidebar,
    Sun,
    Warning,
}

pub type Listener<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

pub struct Choice {
    pub id: &'static str,
    pub labels: &'static [&'static str],
    pub selected: usize,
    pub select: Listener<usize>,
}

pub struct InputField {
    pub id: ElementId,
    pub value: String,
    pub invalid: bool,
    pub change: Listener<String>,
}

pub struct SizeMenu {
    pub requested: Size<Option<Pixels>>,
    pub available: Size<Pixels>,
    pub align_start: bool,
    pub resize: Listener<Size<Option<Pixels>>>,
}

/// Replace individual viewer widgets while keeping the gallery's interaction logic.
pub trait Widgets: Sync {
    fn section_icon(&self, section: crate::Section, size: f32, color: Hsla) -> AnyElement {
        self.symbol(section.icon(), size, color)
    }

    fn symbol(&self, symbol: Symbol, size: f32, color: Hsla) -> AnyElement {
        let glyph = match symbol {
            Symbol::ArrowClockwise => "↻",
            Symbol::ArrowRight => "→",
            Symbol::Box => "◇",
            Symbol::Button => "↖",
            Symbol::Check => "✓",
            Symbol::ChevronDown => "⌄",
            Symbol::ChevronRight => "›",
            Symbol::Close => "×",
            Symbol::Collapse => "↙",
            Symbol::Colors => "◐",
            Symbol::Copy => "⧉",
            Symbol::Expand => "↗",
            Symbol::GitDiff => "◫",
            Symbol::Grid => "⊞",
            Symbol::Layers => "≡",
            Symbol::Moon => "☾",
            Symbol::PanelLeft => "◧",
            Symbol::Reset => "↺",
            Symbol::Search => "⚲",
            Symbol::Sidebar => "▣",
            Symbol::Sun => "☼",
            Symbol::Warning => "⚠",
        };
        div()
            .flex_none()
            .text_size(px(size))
            .text_color(color)
            .child(glyph)
            .into_any_element()
    }

    fn popup_shadows(&self, theme: Theme) -> Vec<BoxShadow> {
        vec![theme.surface_ring()]
    }

    fn spinner(&self, theme: Theme, size: f32) -> AnyElement {
        self.symbol(Symbol::ArrowClockwise, size, theme.muted_foreground)
    }

    fn section_hint(
        &self,
        theme: Theme,
        _name: &'static str,
        button: Stateful<Div>,
        label: String,
        _window: &mut Window,
        _cx: &mut App,
    ) -> AnyElement {
        button
            .tooltip(move |_, cx| cx.new(|_| Tooltip(label.clone().into(), theme)).into())
            .into_any_element()
    }

    fn tabs(&self, theme: Theme, choice: Choice) -> Stateful<Div> {
        div()
            .id(choice.id)
            .flex()
            .gap_1()
            .children(choice.labels.iter().enumerate().map(|(i, &label)| {
                let select = choice.select.clone();
                action(("option", i), label, theme)
                    .px_2()
                    .py_1()
                    .aria_selected(i == choice.selected)
                    .when(i == choice.selected, |s| s.bg(theme.accent))
                    .child(label)
                    .on_click(move |_, window, cx| select(&i, window, cx))
            }))
    }

    fn composition(&self, theme: Theme, choice: Choice) -> Stateful<Div> {
        self.tabs(theme, choice)
    }

    fn select(
        &self,
        theme: Theme,
        choice: Choice,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        menu::select(theme, choice, window, cx)
    }

    /// The default field edits at the end of the value. Catalogs can supply
    /// their own text editor for selection, cursor movement and IME support.
    fn input(
        &self,
        theme: Theme,
        field: InputField,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Stateful<Div> {
        div()
            .id(field.id)
            .role(Role::TextInput)
            .aria_value(field.value.clone())
            .tab_index(0)
            .cursor_text()
            .w_full()
            .min_w(px(88.))
            .max_w(px(280.))
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(if field.invalid {
                theme.destructive
            } else {
                theme.border
            })
            .focus(|s| s.shadow(vec![theme.focus_ring(0.3)]))
            .truncate()
            .text_ellipsis_start()
            .child(field.value.clone())
            .on_key_down(move |event, window, cx| {
                let key = &event.keystroke;
                let command = key.modifiers.platform || key.modifiers.control;
                let mut value = field.value.clone();
                match key.key.as_str() {
                    "backspace" if command => value.clear(),
                    "backspace" => {
                        value.pop();
                    }
                    "v" if command => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            value.extend(text.lines());
                        }
                    }
                    _ if !command => {
                        let Some(text) = &key.key_char else { return };
                        if text.contains(char::is_control) {
                            return;
                        }
                        value.push_str(text);
                    }
                    _ => return,
                }
                if value != field.value {
                    (field.change)(&value, window, cx);
                }
                cx.stop_propagation();
                window.prevent_default();
            })
    }

    fn toggle(
        &self,
        theme: Theme,
        name: &'static str,
        on: bool,
        click: Listener<ClickEvent>,
    ) -> Stateful<Div> {
        action(name, name, theme)
            .px_2()
            .py_1()
            .bg(theme.secondary)
            .aria_selected(on)
            .child(if on { "On" } else { "Off" })
            .on_click(move |event, window, cx| click(event, window, cx))
    }

    fn size_menu(
        &self,
        theme: Theme,
        trigger: Stateful<Div>,
        menu: SizeMenu,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        menu::size_menu(theme, trigger, menu, window, cx)
    }
}

struct Native;
impl Widgets for Native {}
