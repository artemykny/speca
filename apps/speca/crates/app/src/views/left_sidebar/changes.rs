use std::rc::Rc;

use super::{Activity, CHILD_PADDING, PANEL_INSET, heading, meta, navigation, scrollable, stack};
use components::{Icon, Item, Theme, Tooltip, TreeItem};
use gpui::{
    AnyElement, App, Div, FontWeight, Hsla, Role, SharedString, Stateful, Window, div, prelude::*,
    px,
};

pub struct ChangeRow {
    pub name: &'static str,
    pub label: SharedString,
    pub status: SharedString,
    pub detail: SharedString,
    pub icon: (Icon, Hsla),
    pub selected: bool,
}

pub struct ChangeGroup {
    pub label: SharedString,
    pub summary: SharedString,
    pub expanded: bool,
    pub iteration: Option<usize>,
    pub selected: bool,
    pub rows: Vec<ChangeRow>,
}

pub(super) enum Action {
    Toggle(SharedString, bool),
    Open(usize),
    Select(&'static str),
}

type Listener = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

impl ChangeRow {
    fn render(
        self,
        action: Option<Listener>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let name = self.name;
        let item = Item::compact(self.label, self.icon.0, self.icon.1).action(
            meta(self.status.clone(), t)
                .id("change-status")
                .role(Role::Label)
                .aria_label(self.status)
                .debug_selector(move || format!("change-status-{name}")),
        );
        let trigger = item
            .render_selectable(name, self.selected, t)
            .debug_selector(move || format!("select-{name}"))
            .aria_description(self.detail.clone())
            .pl(px(CHILD_PADDING))
            .when_some(action, |s, action| {
                s.on_click(move |_, w, cx| action(&Action::Select(name), w, cx))
            });
        Tooltip::new(name, trigger, self.detail).render(t, window, cx)
    }
}

impl ChangeGroup {
    fn render(
        self,
        action: Option<Listener>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let Self {
            label,
            summary,
            expanded,
            iteration,
            selected,
            rows,
        } = self;
        let toggle = {
            let action = action.clone();
            let key = label.clone();
            move |w: &mut Window, cx: &mut App| {
                if let Some(handler) = &action {
                    handler(&Action::Toggle(key.clone(), !expanded), w, cx);
                }
            }
        };
        let header = if let Some(number) = iteration {
            let open = action.clone();
            let selector = label.clone();
            TreeItem::new(label.clone(), label.clone(), 0)
                .branch(expanded, move |_, w, cx| toggle(w, cx))
                .on_activate(move |_, w, cx| {
                    if let Some(handler) = &open {
                        handler(&Action::Open(number), w, cx);
                    }
                })
                .selected(selected)
                .full_row_highlight()
                .text_color(t.muted_foreground)
                .render_row(t)
                .debug_selector(move || format!("group-{selector}"))
                .h(px(25.))
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .aria_description(summary.clone())
                .child(
                    meta(summary, t)
                        .flex_1()
                        .text_right()
                        .text_size(px(11.))
                        .font_weight(FontWeight::NORMAL),
                )
        } else {
            heading(label.clone(), summary, expanded, t).on_click(move |_, w, cx| toggle(w, cx))
        };
        stack()
            .id(label.clone())
            .role(Role::Group)
            .aria_label(label)
            .child(header)
            .when(expanded, |s| {
                s.child(
                    stack().children(
                        rows.into_iter()
                            .map(|row| row.render(action.clone(), t, window, cx)),
                    ),
                )
            })
    }
}

pub fn changes_panel(
    groups: Vec<ChangeGroup>,
    toolbar: Option<AnyElement>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    render(groups, toolbar, None, t, window, cx)
}

pub(super) fn render(
    groups: Vec<ChangeGroup>,
    toolbar: Option<AnyElement>,
    action: Option<Listener>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let list = stack()
        .gap(px(8.))
        .when(groups.is_empty(), |s| {
            s.child(
                meta("No changes to review", t)
                    .p_2()
                    .debug_selector(|| "changes-empty".into()),
            )
        })
        .children(
            groups
                .into_iter()
                .map(|group| group.render(action.clone(), t, window, cx)),
        );
    let body = div()
        .size_full()
        .flex()
        .flex_col()
        .when_some(toolbar, |panel, toolbar| {
            panel.child(
                div()
                    .flex_none()
                    .px(px(PANEL_INSET))
                    .py(px(4.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(toolbar),
            )
        })
        .child(scrollable(div().id("changes-list").flex_1().min_h_0()).child(list));
    navigation(Activity::Changes, body, t)
}
