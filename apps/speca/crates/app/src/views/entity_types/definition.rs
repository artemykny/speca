use super::{
    Cx, Draft, Name, action, column, count,
    editor::{Editor, Member},
    heading, muted, notice, row, show,
};
use crate::{
    WorkspaceScreen,
    models::{
        fields::Kind,
        inspector::{
            Group,
            types::{Source, Update},
        },
    },
};
use components::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapsible, FieldSet, Icon, Table,
    TableColumn, TableRow,
};
use gpui::{Div, FontWeight, Role, div, prelude::*, px};

pub(in crate::views) fn definition(name: Name, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let catalog = &g.sidebar.catalog;
    let t = g.theme;
    let package = catalog.library.owner(name);
    let sdk = catalog.sdk_definition(name);
    let custom = catalog.custom_type(name);
    let source = match package {
        Some(p) if sdk => p.name.to_owned(),
        Some(p) => format!("{} · {}", p.name, p.origin()),
        None => custom.map_or("Built-in", |ty| ty.package).to_owned(),
    };
    let (icon, tint) = custom.map_or((Icon::Tag, t.chart[3]), |ty| (ty.icon, t.blue()));
    let mut header = row()
        .flex_wrap()
        .child(icon.render(18., tint))
        .child(heading(name))
        .child(muted(source, t));
    if sdk {
        let message = "The SDK manages this entity type. You can’t edit it here.";
        return column().gap_2().child(header).child(
            row()
                .id("sdk-definition")
                .role(Role::Label)
                .aria_label(message)
                .debug_selector(|| "sdk-definition".into())
                .child(Icon::Lock.render(14., t.muted_foreground))
                .child(muted(message, t)),
        );
    }

    let editable = package.is_some_and(|p| p.source == Source::Local) && g.can_edit(name, cx);
    let model = g.session().inspector.read(cx);
    let usage = count(model.instances(name).count());
    header = header.child(
        muted(usage.clone(), t)
            .id("type-usage")
            .role(Role::Label)
            .aria_label(usage)
            .ml_auto(),
    );
    let mut body = column().gap_4().child(header).children(notice(name, g, cx));
    let schema = catalog.schema(name);
    for (group, title) in [
        (Some(Group::Brief), "Brief fields"),
        (Some(Group::Content), "Content fields"),
        (None, "Children"),
    ] {
        let members: Vec<_> = match group {
            Some(group) => schema
                .fields
                .iter()
                .filter(|f| f.group == group)
                .copied()
                .map(Member::Field)
                .collect(),
            None => schema.children.iter().copied().map(Member::Child).collect(),
        };
        if members.is_empty() && !editable {
            continue;
        }
        let section = format!("definition-{name}-{title}");
        let expanded = g.expanded(&section, true);
        let toggle = Collapsible::new("heading", title, expanded)
            .on_change(cx.listener(move |g, open: &bool, _, cx| {
                g.set_expanded(&section, *open);
                cx.notify();
            }))
            .render_compact_trigger(t)
            .debug_selector(move || format!("toggle-{title}"))
            .gap(px(7.))
            .pr_2()
            .font_weight(FontWeight::SEMIBOLD)
            .child(muted(members.len().to_string(), t).font_weight(FontWeight::NORMAL));
        let header = row().justify_between().child(toggle).when(editable, |s| {
            let add = if group.is_some() {
                "Add field"
            } else {
                "Add child"
            };
            s.child(
                action(title, add, Icon::Plus)
                    .aria_label(format!("{add} to {title}"))
                    .on_click(cx.listener(move |g, _, _, cx| {
                        g.set_expanded(&format!("definition-{name}-{title}"), true);
                        show(g, Draft::Member(Editor::new(name, group)), cx)
                    }))
                    .render(t)
                    .text_color(t.muted_foreground)
                    .debug_selector(move || format!("type-add-{title}")),
            )
        });
        body = body.child(
            FieldSet::group(title, title)
                .gap(px(2.))
                .flex_none()
                .child(header)
                .when(expanded, |s| {
                    if members.is_empty() {
                        let description = match group {
                            Some(Group::Brief) => "Describe what this entity should cover.",
                            Some(Group::Content) => "Define the information this entity stores.",
                            None => "Add a named child or a collection of entities.",
                        };
                        return s.child(muted(description, t).pl(px(6.)));
                    }
                    let (kind, mode) = if group.is_some() {
                        ("Value type", "Requirement")
                    } else {
                        ("Entity type", "Structure")
                    };
                    let mut columns = vec![
                        TableColumn::flex("Name", 1., px(84.)),
                        TableColumn::flex(kind, 1., px(108.)),
                        TableColumn::flex(mode, 0.55, px(100.)),
                    ];
                    if editable {
                        columns.push(TableColumn::from(""));
                    }
                    let mut table = Table::new("members", columns);
                    for member in members {
                        table = table.row(member_row(name, member, editable, g, cx));
                    }
                    s.child(table.render(t).aria_label(title))
                }),
        );
    }
    if editable {
        body = body.child(
            row().child(
                Button::new("remove-type", "Remove type…")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::ExtraSmall)
                    .on_click(cx.listener(move |g, _, _, cx| {
                        let mut package = g.sidebar.catalog.library.owner(name).unwrap().clone();
                        package.types.retain(|ty| ty.name != name);
                        show(
                            g,
                            Draft::Confirm {
                                target: g.sidebar.catalog.library.root,
                                title: format!("Remove {name}?"),
                                action: "Remove type",
                                update: Update::local(package),
                            },
                            cx,
                        );
                    }))
                    .render(t)
                    .text_color(t.destructive)
                    .debug_selector(|| "remove-type".into()),
            ),
        );
    }
    body
}

fn member_row(ty: Name, member: Member, editable: bool, g: &WorkspaceScreen, cx: &Cx) -> TableRow {
    let t = g.theme;
    let name = member.name();
    let ((icon, tint), kind, mode) = match member {
        Member::Field(f) => (
            (super::kind_icon(f.kind), t.chart[1]),
            f.kind.label(),
            if f.optional { "Optional" } else { "Required" },
        ),
        Member::Child(child) => (
            child.kind.map_or((Icon::Box, t.muted_foreground), |kind| {
                g.sidebar.catalog.icon(kind, t)
            }),
            child.kind.unwrap_or("Any entity").to_string(),
            if child.named {
                "Named child"
            } else {
                "Collection"
            },
        ),
    };
    let label = format!("{name}, {kind}, {mode}");
    let mut value = column().flex_1().gap(px(2.)).child(kind);
    if let Member::Field(field) = member
        && let Kind::Choice(options) = field.kind.leaf()
    {
        let summary = if editable && options.len() > 3 {
            format!("{} and {} more", options[..2].join(", "), options.len() - 2)
        } else {
            options.join(", ")
        };
        value = value.child(muted(summary, t));
    }
    let requirement = match member {
        Member::Field(f) => {
            let variant = if f.optional {
                BadgeVariant::Secondary
            } else {
                BadgeVariant::Accent
            };
            row().child(Badge::new(mode).variant(variant).render(t))
        }
        Member::Child(_) => muted(mode, t),
    };
    let mut item = TableRow::new()
        .id(name)
        .cell(
            div()
                .debug_selector(move || format!("type-member-{name}"))
                .font_weight(FontWeight::MEDIUM)
                .child(name),
        )
        .cell(
            row()
                .gap(px(6.))
                .items_start()
                .child(div().pt(px(2.)).child(icon.render(15., tint)))
                .child(value),
        )
        .cell(requirement);
    if editable {
        item =
            item.cell(Icon::Pencil.render(13., t.muted_foreground))
                .aria_label(format!("Edit {label}"))
                .on_click(cx.listener(move |g, _, _, cx| {
                    show(g, Draft::Member(Editor::edit(ty, member)), cx)
                }));
    } else {
        item = item.aria_label(label);
    }
    item
}
