mod references;
mod workspace;

pub use references::{Reference, References, Version};
pub(crate) use workspace::panel;
pub use workspace::section;

use super::left_sidebar::{CHILD_PADDING, heading, meta, stack};
use components::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuSize, Icon, MenuItem,
    OverlayAlign, OverlaySide, Placement, Theme, Tooltip, UiText,
};
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use references::Relation;
use std::rc::Rc;

type Name = &'static str;

/// Display values for an entity or a reference to it. The stable key can differ
/// from the title, e.g. for a declaration inside a file.
pub struct Entry {
    pub name: Name,
    pub label: SharedString,
    pub kind: Name,
    pub icon: (Icon, Hsla),
    pub external: bool,
}

pub enum Status {
    Fresh,
    Outdated(String),
    Invalid(String),
    External,
}

impl Status {
    fn from_reasons(invalid: Option<String>, outdated: Option<String>) -> Self {
        match (invalid, outdated) {
            (Some(reason), _) => Self::Invalid(reason),
            (_, Some(reason)) => Self::Outdated(reason),
            _ => Self::Fresh,
        }
    }

    fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        let (status, icon, tint, reason) = match self {
            Self::Invalid(reason) => ("Invalid", Icon::XCircle, t.destructive, reason),
            Self::Outdated(reason) => ("Outdated", Icon::Warning, t.chart[4], reason),
            Self::Fresh => (
                "Fresh",
                Icon::CheckCircle,
                t.chart[2],
                "All dependencies are current.".into(),
            ),
            Self::External => return meta("External", t).into_any_element(),
        };
        let indicator = div()
            .id("freshness")
            .role(Role::Status)
            .tab_index(0)
            .aria_label(status)
            .aria_description(reason.clone())
            .debug_selector(move || format!("status-{status}"))
            .flex()
            .items_center()
            .gap(px(4.))
            .rounded(px(4.))
            .focus_visible(|s| s.shadow(vec![t.focus_ring(1.)]))
            .child(icon.render(13., tint))
            .child(meta(status, t));
        Tooltip::new("freshness-tip", indicator, tip(reason))
            .render(t, window, cx)
            .into_any_element()
    }
}

pub fn freshness(
    t: Theme,
    invalid_reason: Option<String>,
    outdated_reason: Option<String>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    Status::from_reasons(invalid_reason, outdated_reason).render(t, window, cx)
}

#[derive(Default)]
pub struct Autonomy {
    pub selected: usize,
    pub inherited_independence: bool,
}

/// A custom entity can supply an additional section above the standard controls.
pub struct Inspector {
    pub entity: Entry,
    pub version: u32,
    pub status: Status,
    pub extension: Option<AnyElement>,
    pub autonomy: Option<Autonomy>,
    pub depends_on: References,
    pub used_by: References,
    /// None hides the add button. An empty list disables it.
    pub available: Option<Vec<MenuItem>>,
}

enum Action {
    Expand(Name, bool),
    Autonomy(usize),
    Add(usize),
    Remove(Name),
    OpenDependency(Name),
    OpenOwner(Name),
    SearchByType,
}

type Handler = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

fn tip(text: String) -> Div {
    div().max_w(px(174.)).child(text)
}

fn identity(doc: &Entry, version: u32, status: AnyElement, t: Theme) -> Div {
    let (symbol, tint) = doc.icon;
    stack()
        .px(px(12.))
        .pt(px(12.))
        .pb(px(8.))
        .gap(px(3.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(symbol.render(16., tint))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(doc.label.clone())
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(meta(format!("@{version:04x}"), t)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .pl(px(22.))
                .gap(px(4.))
                .child(meta(doc.kind, t).flex_1())
                .child(status),
        )
}

fn autonomy(
    policy: Autonomy,
    t: Theme,
    action: Option<Handler>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let selected = policy.selected;
    let inherited = if policy.inherited_independence {
        "Inherit · Act independently"
    } else {
        "Inherit · Ask first"
    };
    let policies = [inherited, "Ask first", "Act independently"];
    let trigger = Button::new("policy", policies[selected])
        .aria_label("Agent autonomy")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .popup_trigger()
        .render(t)
        .flex_shrink_1()
        .min_w_0()
        .h(px(26.))
        .px(px(5.))
        .font_weight(FontWeight::NORMAL)
        .aria_value(policies[selected])
        .debug_selector(|| "agent-autonomy".into())
        .child(Icon::ChevronDown.render(13., t.muted_foreground));
    let menu = trigger.when_some(action, |trigger, action| {
        let items = policies.iter().enumerate().map(|(i, &policy)| {
            let item = MenuItem::new(i, policy);
            if selected == i {
                item.icon(Icon::CheckRegular)
            } else {
                item.inset(true)
            }
        });
        DropdownMenu::new("autonomy", trigger, items)
            .size(DropdownMenuSize::Small)
            .placement(Placement {
                align: OverlayAlign::End,
                ..Placement::new(OverlaySide::Bottom)
            })
            .on_select(move |index, window, cx| action(&Action::Autonomy(*index), window, cx))
            .render(t, window, cx)
            .min_w_0()
    });
    div()
        .flex()
        .items_center()
        .pl(px(6.))
        .gap(px(4.))
        .child(meta("Autonomy", t).text_size(px(12.)).flex_none())
        .child(menu.ml_auto())
}

fn group_heading(
    label: Name,
    summary: String,
    expanded: bool,
    t: Theme,
    action: Option<Handler>,
) -> Stateful<Div> {
    heading(label, summary, expanded, t).when_some(action, |s, action| {
        s.on_click(move |_, window, cx| action(&Action::Expand(label, !expanded), window, cx))
    })
}

/// The same disclosure and alignment for injected sections and built-in groups.
pub fn section_view(
    label: Name,
    expanded: bool,
    content: impl IntoElement,
    t: Theme,
) -> Stateful<Div> {
    section_with(label, expanded, content, heading(label, "", expanded, t))
}

fn section_with(
    label: Name,
    expanded: bool,
    content: impl IntoElement,
    heading: Stateful<Div>,
) -> Stateful<Div> {
    stack()
        .id(label)
        .role(Role::Group)
        .aria_label(label)
        .child(heading)
        .when(expanded, |s| s.child(content))
}

impl Inspector {
    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        window.with_element_namespace("right-sidebar", |window| {
            self.render_with("right-sidebar".into(), t, None, window, cx)
        })
    }

    fn render_with(
        self,
        id: ElementId,
        t: Theme,
        action: Option<Handler>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let Self {
            entity: source,
            version,
            status,
            extension,
            autonomy: policy,
            depends_on,
            used_by,
            available,
        } = self;
        let header = identity(&source, version, status.render(t, window, cx), t);
        let mut body = stack()
            .gap(px(8.))
            .when_some(extension, |s, extension| {
                s.child(
                    stack()
                        .id("entity-extension")
                        .debug_selector(|| "sidebar-extension".into())
                        .child(extension)
                        .pb(px(10.))
                        .border_b_1()
                        .border_color(t.border),
                )
            })
            .when_some(policy, |s, policy| {
                s.child(autonomy(policy, t, action.clone(), window, cx))
            });
        if !source.external || !depends_on.rows.is_empty() {
            body = body.child(depends_on.render(
                Relation::DependsOn(available),
                t,
                action.clone(),
                window,
                cx,
            ));
        }
        if source.kind == "Entity type" {
            let expanded = used_by.expanded;
            let kind = source.name;
            let mut search = Button::new("search-by-type", format!("All entities of type {kind}"))
                .icon(Icon::Search)
                .icon_color(t.blue())
                .variant(ButtonVariant::Link)
                .size(ButtonSize::ExtraSmall)
                .wrap(true);
            if let Some(action) = action.clone() {
                search =
                    search.on_click(move |_, window, cx| action(&Action::SearchByType, window, cx));
            }
            let search = search
                .render(t)
                .pl(px(CHILD_PADDING))
                .py_1()
                .gap(px(6.))
                .text_color(t.blue())
                .debug_selector(|| "search-by-type".into());
            let heading = group_heading("Used by", String::new(), expanded, t, action);
            body = body.child(section_with("Used by", expanded, search, heading));
        } else {
            body = body.child(used_by.render(Relation::UsedBy(&source), t, action, window, cx));
        }
        let details = div()
            .id("entity-details")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(6.))
            .py(px(6.))
            .child(body);
        div()
            .id(id)
            .role(Role::Complementary)
            .debug_selector(|| "right-sidebar".into())
            .aria_label(source.label)
            .size_full()
            .flex()
            .flex_col()
            .bg(t.sidebar)
            .text_color(t.foreground)
            .compact_text()
            .child(header)
            .child(details)
    }
}
