use super::{Action, CHILD_PADDING, Entry, Handler, Name, group_heading, meta, stack, tip};
use components::{
    Button, ButtonSize, ButtonVariant, ContextMenu, DropdownMenu, DropdownMenuSize, Icon, Item,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip,
};
use gpui::{App, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px, relative};

#[derive(Clone, Copy)]
pub enum Version {
    Recorded { recorded: u32, current: u32 },
    Added(u32),
    Removed(u32),
    Updated { old: u32, new: u32 },
}

pub struct Reference {
    pub entity: Entry,
    pub version: Version,
    pub field: Option<Name>,
    pub unresolved: bool,
}

pub struct References {
    pub rows: Vec<Reference>,
    pub expanded: bool,
}

fn add_dependency(
    available: Vec<MenuItem>,
    t: Theme,
    action: Option<Handler>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let trigger = Button::new("add-dependency", "Add dependency")
        .size(ButtonSize::IconExtraSmall)
        .variant(ButtonVariant::Ghost)
        .icon(Icon::Plus)
        .icon_color(t.muted_foreground)
        .disabled(available.is_empty())
        .popup_trigger()
        .render(t)
        .debug_selector(|| "add-dependency".into());
    let Some(action) = action.filter(|_| !available.is_empty()) else {
        return trigger;
    };
    DropdownMenu::new("available-dependencies", trigger, available)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(move |index, window, cx| action(&Action::Add(*index), window, cx))
        .render(t, window, cx)
}

fn version_tip(title: String, recorded: u32, current: u32) -> Div {
    stack()
        .max_w(px(236.))
        .min_w(px(124.))
        .py(px(2.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .pb(px(4.))
                .child(title),
        )
        .children(
            [("Recorded", recorded), ("Current", current)].map(|(label, version)| {
                div()
                    .flex()
                    .justify_between()
                    .gap(px(18.))
                    .debug_selector(move || format!("dependency-{label}-{version:04x}"))
                    .child(div().opacity(0.8).child(label))
                    .child(format!("@{version:04x}"))
            }),
        )
}

pub(super) enum Relation<'a> {
    DependsOn(Option<Vec<MenuItem>>),
    UsedBy(&'a Entry),
}

impl References {
    pub(super) fn render(
        self,
        relation: Relation,
        t: Theme,
        action: Option<Handler>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let (label, available, source) = match relation {
            Relation::DependsOn(available) => ("Depends on", available, None),
            Relation::UsedBy(entity) => ("Used by", None, Some(entity)),
        };
        let can_remove = available.is_some();
        let count = self
            .rows
            .iter()
            .filter(|r| !matches!(r.version, Version::Recorded { .. }))
            .count();
        let summary = match count {
            0 => String::new(),
            1 => "1 change".to_owned(),
            _ => format!("{count} changes"),
        };
        let heading = group_heading(label, summary, self.expanded, t, action.clone()).flex_1();
        let header = div()
            .flex()
            .items_center()
            .child(heading)
            .when_some(available, |s, items| {
                s.child(add_dependency(items, t, action.clone(), window, cx))
            });
        stack()
            .id(label)
            .role(Role::Group)
            .aria_label(label)
            .child(header)
            .when(self.expanded, |s| {
                s.when(self.rows.is_empty(), |s| {
                    s.child(meta("None", t).pl(px(CHILD_PADDING)).line_height(px(22.)))
                })
                .children(
                    self.rows
                        .into_iter()
                        .map(|row| row.render(source, can_remove, t, action.clone(), window, cx)),
                )
            })
    }
}

impl Reference {
    fn version_badge(&self, label: &str, reverse: bool, t: Theme) -> (Div, String, Div) {
        let name = self.entity.name;
        let version_text = |v| meta(format!("@{v:04x}"), t);
        let change = || {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .debug_selector(move || format!("review-dependency-{name}"))
        };
        let detail;
        let badge = match self.version {
            Version::Recorded { .. } if self.unresolved => {
                detail = format!("{label} no longer exists.");
                meta("Unresolved", t)
                    .text_color(t.destructive)
                    .debug_selector(move || format!("relation-unresolved-{name}"))
            }
            Version::Recorded { recorded, current } => {
                let title = match self.entity.kind {
                    _ if reverse => format!("{} uses {label}", self.entity.label),
                    "Folder" => format!("Parent · {label}"),
                    "Entity type" => format!("Type definition · {label}"),
                    _ => label.to_string(),
                };
                detail = format!("{title}. Recorded @{recorded:04x}. Current @{current:04x}.");
                let badge =
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .gap(px(6.))
                        // Align field names in Used by across current and outdated references.
                        .when(reverse && self.field.is_some(), |s| s.min_w(px(62.)))
                        .when(recorded != current, |s| {
                            s.child(
                                Icon::Warning
                                    .render(14., t.chart[4])
                                    .debug_selector(move || format!("relation-warning-{name}")),
                            )
                        })
                        .child(version_text(recorded).debug_selector(move || {
                            format!("relation-version-{name}-{recorded:04x}")
                        }));
                return (badge, detail, version_tip(title, recorded, current));
            }
            Version::Updated { old, new } => {
                detail = format!("Update {label} from @{old:04x} to @{new:04x}");
                change()
                    .child(version_text(old))
                    .child(Icon::ArrowRight.render(13., t.muted_foreground))
                    .child(
                        version_text(new)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.foreground),
                    )
            }
            Version::Added(value) | Version::Removed(value) => {
                let (action, symbol, color) = if matches!(self.version, Version::Added(_)) {
                    ("Add", Icon::Plus, t.chart[2])
                } else {
                    ("Remove", Icon::Minus, t.destructive)
                };
                detail = format!("{action} dependency {label}@{value:04x}");
                change()
                    .rounded(px(4.))
                    .px(px(4.))
                    .bg(color.opacity(0.13))
                    .child(symbol.render(12., color))
                    .child(version_text(value).text_color(t.foreground))
            }
        };
        let hint = tip(detail.clone());
        (badge, detail, hint)
    }

    fn render(
        self,
        source: Option<&Entry>,
        can_remove: bool,
        t: Theme,
        action: Option<Handler>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let related = &self.entity;
        let name = related.name;
        let (icon, tint) = related.icon;
        let reverse = source.is_some();
        let target = source.unwrap_or(related);
        let label = match self.field {
            Some(field) => format!("{}.{field}", target.label).into(),
            None => target.label.clone(),
        };
        let destination = if reverse {
            related.label.clone()
        } else {
            label.clone()
        };
        let mut item = Item::compact(related.label.clone(), icon, tint);
        if let Some(field) = self.field {
            item = item.title_suffix(
                div()
                    .flex_none()
                    .max_w(relative(0.5))
                    .truncate()
                    .text_color(t.muted_foreground)
                    .when(reverse, |s| s.ml_auto().pl(px(4.)))
                    .debug_selector(move || format!("relation-field-{name}"))
                    .child(format!(".{field}")),
            );
        }
        if related.external {
            item = item.action(Icon::Lock.render(13., t.muted_foreground));
        }
        let (badge, detail, content) = self.version_badge(&label, reverse, t);
        let item = item.action(badge);
        let trigger = if self.unresolved {
            item.render(t)
                .id(name)
                .aria_label(format!("Unresolved reference to {label}"))
        } else {
            item.render_selectable(name, false, t)
                .aria_label(format!("Open {destination}"))
                .when_some(action.clone(), |row, action| {
                    let open = if reverse {
                        Action::OpenOwner(name)
                    } else {
                        Action::OpenDependency(name)
                    };
                    row.on_click(move |_, window, cx| action(&open, window, cx))
                })
        }
        .debug_selector(move || format!("relation-{name}"))
        .aria_description(detail)
        .pl(px(CHILD_PADDING));
        let tooltip = if let Some(action) = action.filter(|_| can_remove) {
            let menu = ContextMenu::new(
                ("dependency".into(), name),
                trigger,
                [MenuItem::new(0, "Remove dependency").destructive(true)],
            )
            .size(DropdownMenuSize::Small)
            .on_select(move |_, window, cx| action(&Action::Remove(name), window, cx))
            .render(t, window, cx)
            .w_full();
            Tooltip::new(name, menu, content).for_child()
        } else {
            Tooltip::new(name, trigger, content)
        };
        tooltip.render(t, window, cx)
    }
}
