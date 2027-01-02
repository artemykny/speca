use super::{
    Cx, Draft, Handler, Name, action, column, count,
    editor::{Editor, Member},
    heading, muted, notice, row, show, trigger,
};
use crate::{
    WorkspaceScreen,
    entities::kind_icon,
    models::{
        fields::{ChildField, Field, Kind, SchemaRef},
        inspector::{
            Group,
            types::{Source, Update},
        },
    },
};
use components::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Collapsible, FieldSet, Icon, Table,
    TableColumn, TableRow, Theme,
};
use gpui::{AnyElement, Div, FontWeight, Hsla, Role, SharedString, Stateful, div, prelude::*, px};
use std::rc::Rc;

enum Action {
    Toggle(Name, bool),
    Add(Option<Group>),
    Edit(Member),
    Remove,
}

impl Action {
    fn apply(&self, name: Name, g: &mut WorkspaceScreen, cx: &mut Cx) {
        match *self {
            Self::Toggle(title, open) => {
                g.set_expanded(&section_id(name, title), open);
                cx.notify();
            }
            Self::Add(group) => {
                g.set_expanded(&section_id(name, title(group)), true);
                show(g, Draft::Member(Editor::new(name, group)), cx);
            }
            Self::Edit(member) => show(g, Draft::Member(Editor::edit(name, member)), cx),
            Self::Remove => {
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
            }
        }
    }
}

fn section_id(name: Name, title: Name) -> String {
    format!("definition-{name}-{title}")
}

fn title(group: Option<Group>) -> Name {
    match group {
        Some(Group::Brief) => "Brief fields",
        Some(Group::Content) => "Content fields",
        None => "Children",
    }
}

fn header(name: Name, source: SharedString, (icon, tint): (Icon, Hsla), t: Theme) -> Div {
    row()
        .flex_wrap()
        .child(icon.render(18., tint))
        .child(heading(name))
        .child(muted(source, t))
}

pub(in crate::views) fn definition(name: Name, g: &WorkspaceScreen, cx: &Cx) -> Div {
    let catalog = &g.sidebar.catalog;
    let t = g.theme;
    let package = catalog.library.owner(name);
    if catalog.sdk_definition(name) {
        let custom = catalog.custom_type(name);
        let source = package
            .map(|p| p.name)
            .or_else(|| custom.map(|ty| ty.package))
            .unwrap_or("Built-in");
        let icon = custom.map_or((Icon::Tag, t.chart[3]), |ty| (ty.icon, t.blue()));
        let message = "The SDK manages this entity type. You can’t edit it here.";
        return column()
            .gap_2()
            .child(header(name, source.into(), icon, t))
            .child(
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
    let usage = g.session().inspector.read(cx).instances(name).count();
    let mut definition = TypeDefinition::new(
        SchemaRef {
            name,
            ..catalog.schema(name)
        },
        package.map(|p| (p.name, p.source)),
        usage,
        editable,
    );
    definition.notice = notice(name, g, cx);
    definition.expanded = GROUPS.map(|group| g.expanded(&section_id(name, title(group)), true));
    definition.on_action = Some(Rc::new(cx.listener(move |g, action: &Action, _, cx| {
        action.apply(name, g, cx);
    })));
    definition.render(t, |members| {
        members.table_with(t, |kind| catalog.icon(kind, t))
    })
}

const GROUPS: [Option<Group>; 3] = [Some(Group::Brief), Some(Group::Content), None];

/// A type's heading, disclosures and actions surround one table slot per visible section.
pub struct TypeDefinition<'a> {
    schema: SchemaRef<'a>,
    source: SharedString,
    usage: usize,
    editable: bool,
    notice: Option<Div>,
    expanded: [bool; 3],
    on_action: Option<Handler<Action>>,
}

impl<'a> TypeDefinition<'a> {
    pub fn new(
        schema: SchemaRef<'a>,
        package: Option<(Name, Source)>,
        usage: usize,
        editable: bool,
    ) -> Self {
        let source = match package {
            Some((name, source)) => format!("{} · {}", name, source.origin()).into(),
            None => "Built-in".into(),
        };
        Self {
            schema,
            source,
            usage,
            editable,
            notice: None,
            expanded: [true; 3],
            on_action: None,
        }
    }

    pub fn render(self, t: Theme, mut slot: impl FnMut(TypeMembers) -> AnyElement) -> Div {
        let usage = count(self.usage);
        let header = header(self.schema.name, self.source, (Icon::Tag, t.chart[3]), t).child(
            muted(usage.clone(), t)
                .id("type-usage")
                .role(Role::Label)
                .aria_label(usage)
                .ml_auto(),
        );
        let mut body = column().gap_4().child(header).children(self.notice);
        for (group, expanded) in GROUPS.into_iter().zip(self.expanded) {
            let mut members = match group {
                Some(group) => TypeMembers::fields(group, self.schema.fields, self.editable),
                None => TypeMembers::children(self.schema.children, self.editable),
            };
            if members.rows.is_empty() && !self.editable {
                continue;
            }
            members.on_action = self.on_action.clone();
            body = body.child(members.section(t, expanded, &mut slot));
        }
        body.when(self.editable, |s| {
            s.child(
                row().child(
                    Button::new("remove-type", "Remove type…")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::ExtraSmall)
                        .on_click(trigger(&self.on_action, Action::Remove))
                        .render(t)
                        .text_color(t.destructive)
                        .debug_selector(|| "remove-type".into()),
                ),
            )
        })
    }
}

/// A table of field requirements or child structures.
pub struct TypeMembers {
    group: Option<Group>,
    rows: Vec<Member>,
    editable: bool,
    on_action: Option<Handler<Action>>,
}

impl TypeMembers {
    pub fn fields(group: Group, fields: &[Field], editable: bool) -> Self {
        Self {
            group: Some(group),
            rows: fields
                .iter()
                .filter(|f| f.group == group)
                .copied()
                .map(Member::Field)
                .collect(),
            editable,
            on_action: None,
        }
    }

    pub fn children(children: &[ChildField], editable: bool) -> Self {
        Self {
            group: None,
            rows: children.iter().copied().map(Member::Child).collect(),
            editable,
            on_action: None,
        }
    }

    pub fn title(&self) -> Name {
        title(self.group)
    }

    pub fn render(self, t: Theme) -> Stateful<Div> {
        self.section(t, true, |members| members.table(t))
    }

    fn section(
        self,
        t: Theme,
        expanded: bool,
        slot: impl FnOnce(Self) -> AnyElement,
    ) -> Stateful<Div> {
        let title = self.title();
        let toggle = Collapsible::new("heading", title, expanded)
            .on_change(trigger(&self.on_action, Action::Toggle(title, !expanded)))
            .render_compact_trigger(t)
            .debug_selector(move || format!("toggle-{title}"))
            .gap(px(7.))
            .pr_2()
            .font_weight(FontWeight::SEMIBOLD)
            .child(muted(self.rows.len().to_string(), t).font_weight(FontWeight::NORMAL));
        let header = row()
            .justify_between()
            .child(toggle)
            .when(self.editable, |s| {
                let add = if self.group.is_some() {
                    "Add field"
                } else {
                    "Add child"
                };
                s.child(
                    action(title, add, Icon::Plus)
                        .aria_label(format!("{add} to {title}"))
                        .on_click(trigger(&self.on_action, Action::Add(self.group)))
                        .render(t)
                        .text_color(t.muted_foreground)
                        .debug_selector(move || format!("type-add-{title}")),
                )
            });
        FieldSet::group(title, title)
            .gap(px(2.))
            .flex_none()
            .child(header)
            .when(expanded, |s| s.child(slot(self)))
    }

    pub fn table(self, t: Theme) -> AnyElement {
        self.table_with(t, |kind| kind_icon(kind, t))
    }

    fn table_with(self, t: Theme, icon: impl Fn(Name) -> (Icon, Hsla)) -> AnyElement {
        if self.rows.is_empty() {
            let description = match self.group {
                Some(Group::Brief) => "Describe what this entity should cover.",
                Some(Group::Content) => "Define the information this entity stores.",
                None => "Add a named child or a collection of entities.",
            };
            return muted(description, t)
                .pl(px(6.))
                .debug_selector(|| "empty-type-members".into())
                .into_any_element();
        }
        let title = self.title();
        let (kind, mode) = if self.group.is_some() {
            ("Value type", "Requirement")
        } else {
            ("Entity type", "Structure")
        };
        let mut columns = vec![
            TableColumn::flex("Name", 1., px(84.)),
            TableColumn::flex(kind, 1., px(108.)),
            TableColumn::flex(mode, 0.55, px(100.)),
        ];
        if self.editable {
            columns.push(TableColumn::from(""));
        }
        let mut table = Table::new("members", columns);
        for member in self.rows {
            table = table.row(member_row(member, self.editable, t, &icon, &self.on_action));
        }
        table.render(t).aria_label(title).into_any_element()
    }
}

fn member_row(
    member: Member,
    editable: bool,
    t: Theme,
    icon: impl Fn(Name) -> (Icon, Hsla),
    on_action: &Option<Handler<Action>>,
) -> TableRow {
    let name = member.name();
    let ((icon, tint), kind, mode) = match member {
        Member::Field(f) => (
            (super::kind_icon(f.kind), t.chart[1]),
            f.kind.label(),
            if f.optional { "Optional" } else { "Required" },
        ),
        Member::Child(child) => (
            child.kind.map_or((Icon::Box, t.muted_foreground), icon),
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
        item = item
            .cell(Icon::Pencil.render(13., t.muted_foreground))
            .aria_label(format!("Edit {label}"))
            .on_click(trigger(on_action, Action::Edit(member)));
    } else {
        item = item.aria_label(label);
    }
    item
}
