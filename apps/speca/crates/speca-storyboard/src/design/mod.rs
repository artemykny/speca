use components::{
    Icon, Input, InputSize, OverlaySide, Placement, Select, Spinner, Switch, Tabs, Theme, Toggle,
    ToggleGroup, ToggleSize, ToggleVariant, Tooltip,
};
use gpui::{AnyElement, App, BoxShadow, ClickEvent, Div, Hsla, Stateful, Window, prelude::*, px};
use std::sync::LazyLock;
use storyboard::{
    Choice, InputField, Listener, Section, SizeMenu, Symbol, Theme as Palette, Widgets,
};

mod sizing;

pub fn theme(dark: bool) -> Theme {
    static LIGHT: LazyLock<Theme> = LazyLock::new(Theme::light);
    static DARK: LazyLock<Theme> = LazyLock::new(Theme::dark);
    if dark { *DARK } else { *LIGHT }
}

pub fn palette(dark: bool) -> Palette {
    let t = theme(dark);
    Palette {
        dark,
        background: t.background,
        foreground: t.foreground,
        popover: t.popover,
        primary: t.primary,
        primary_foreground: t.primary_foreground,
        secondary: t.secondary,
        muted: t.muted,
        muted_foreground: t.muted_foreground,
        accent: t.accent,
        destructive: t.destructive,
        border: t.border,
        ring: t.ring,
        sidebar: t.sidebar,
        changed: t.blue(),
        font_family: Some(components::FONT_FAMILY),
        widgets: &Design,
    }
}

struct Design;

impl Widgets for Design {
    fn section_icon(&self, section: Section, size: f32, color: Hsla) -> AnyElement {
        if section == Section::Scenarios {
            return Icon::Play.render(size, color).into_any_element();
        }
        self.symbol(section.icon(), size, color)
    }

    fn symbol(&self, symbol: Symbol, size: f32, color: Hsla) -> AnyElement {
        match symbol {
            Symbol::ArrowClockwise => Icon::ArrowClockwise,
            Symbol::ArrowRight => Icon::ArrowRight,
            Symbol::Box => Icon::Box,
            Symbol::Button => Icon::Button,
            Symbol::Check => Icon::Check,
            Symbol::ChevronDown => Icon::ChevronDown,
            Symbol::ChevronRight => Icon::ChevronRight,
            Symbol::Close => Icon::Close,
            Symbol::Collapse => Icon::Collapse,
            Symbol::Colors => Icon::Colors,
            Symbol::Copy => Icon::Copy,
            Symbol::Expand => Icon::Expand,
            Symbol::GitDiff => Icon::GitDiff,
            Symbol::Grid => Icon::Grid,
            Symbol::Layers => Icon::Layers,
            Symbol::Moon => Icon::Moon,
            Symbol::PanelLeft => Icon::PanelLeft,
            Symbol::Reset => Icon::Reset,
            Symbol::Search => Icon::Search,
            Symbol::Sidebar => Icon::Sidebar,
            Symbol::Sun => Icon::Sun,
            Symbol::Warning => Icon::Warning,
        }
        .render(size, color)
        .into_any_element()
    }

    fn popup_shadows(&self, t: Palette) -> Vec<BoxShadow> {
        theme(t.dark).popup_shadows()
    }

    fn spinner(&self, t: Palette, size: f32) -> AnyElement {
        Spinner::new()
            .size(size)
            .color(t.muted_foreground)
            .render(theme(t.dark))
            .into_any_element()
    }

    fn section_hint(
        &self,
        t: Palette,
        name: &'static str,
        button: Stateful<Div>,
        label: String,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        Tooltip::new(name, button, label)
            .placement(Placement::new(OverlaySide::Right))
            .render(theme(t.dark), window, cx)
            .into_any_element()
    }

    fn tabs(&self, t: Palette, choice: Choice) -> Stateful<Div> {
        Tabs::new(choice.id, choice.labels, choice.selected)
            .on_select(move |i, w, cx| (choice.select)(i, w, cx))
            .render(theme(t.dark))
    }

    fn composition(&self, t: Palette, choice: Choice) -> Stateful<Div> {
        let modes = choice.labels.iter().enumerate().map(|(i, &label)| {
            let select = choice.select.clone();
            Toggle::new(label, label, choice.selected == i)
                .on_click(move |_, w, cx| select(&i, w, cx))
        });
        ToggleGroup::new(choice.id, modes)
            .variant(ToggleVariant::Segmented)
            .size(ToggleSize::Small)
            .spacing(2.)
            .render(theme(t.dark))
    }

    fn select(
        &self,
        t: Palette,
        choice: Choice,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        Select::new(
            ("story-cases".into(), choice.id),
            choice.labels.iter().copied(),
        )
        .selected(choice.selected)
        .small(true)
        .on_select(move |i, w, cx| (choice.select)(i, w, cx))
        .render(theme(t.dark), window, cx)
    }

    fn input(
        &self,
        t: Palette,
        field: InputField,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        Input::new(field.id, field.value)
            .size(InputSize::Small)
            .invalid(field.invalid)
            .on_change(move |text, w, cx| (field.change)(text, w, cx))
            .render(theme(t.dark), window, cx)
            .min_w(px(88.))
            .max_w(px(280.))
    }

    fn toggle(
        &self,
        t: Palette,
        name: &'static str,
        on: bool,
        click: Listener<ClickEvent>,
    ) -> Stateful<Div> {
        Switch::new(name, on)
            .on_click(move |event, w, cx| click(event, w, cx))
            .render(theme(t.dark))
    }

    fn size_menu(
        &self,
        t: Palette,
        trigger: Stateful<Div>,
        menu: SizeMenu,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        sizing::render(theme(t.dark), trigger, menu, window, cx)
    }
}
