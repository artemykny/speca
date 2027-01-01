mod field_type;

use super::{Cx, Draft, Name, action, affected, apply, column, input, muted, row, show, symbol};
use crate::{
    WorkspaceScreen,
    models::{
        fields::{ChildField, Field, Kind},
        inspector::{
            Group,
            types::{Container, Rename, Update},
        },
    },
};
use components::{
    Button, Dialog, FieldSet, Icon, Input, InputSize, Label, Theme, Toggle, ToggleGroup,
    ToggleVariant,
};
use gpui::{Div, Stateful, Window, div, prelude::*, px};
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Member {
    Field(Field),
    Child(ChildField),
}

impl Member {
    pub fn name(self) -> Name {
        match self {
            Self::Field(f) => f.name,
            Self::Child(c) => c.name,
        }
    }
}

pub(crate) struct Editor {
    ty: Name,
    before: Option<Member>,
    group: Option<Group>,
    name: String,
    // A new child has no entity type until one is selected.
    value: Option<Kind>,
    containers: Vec<Container>,
    optional: bool,
    named: bool,
    options: Vec<String>,
}

fn modify(g: &mut WorkspaceScreen, cx: &mut Cx, change: impl FnOnce(&mut Editor)) {
    if let Some(Draft::Member(editor)) = &mut g.session_mut().type_editor.dialog {
        change(editor);
        cx.notify();
    }
}

impl Editor {
    pub(super) fn new(ty: Name, group: Option<Group>) -> Self {
        Self {
            ty,
            group,
            before: None,
            name: String::new(),
            value: group.map(|_| Kind::Text),
            containers: vec![],
            optional: false,
            named: false,
            options: vec![String::new()],
        }
    }

    pub(super) fn edit(ty: Name, member: Member) -> Self {
        let group = match member {
            Member::Field(f) => Some(f.group),
            Member::Child(_) => None,
        };
        let mut editor = Self::new(ty, group);
        editor.name = member.name().into();
        editor.before = Some(member);
        match member {
            Member::Field(f) => {
                editor.optional = f.optional;
                let mut kind = f.kind;
                while let Some((container, inner)) = match kind {
                    Kind::Array(item) => Some((Container::Array, item)),
                    Kind::Map(item) => Some((Container::Map, item)),
                    _ => None,
                } {
                    editor.containers.push(container);
                    kind = *inner;
                }
                editor.value = Some(kind);
                if let Kind::Choice(options) = kind {
                    editor.options = options.iter().map(|&s| s.to_owned()).collect();
                }
            }
            Member::Child(child) => {
                editor.named = child.named;
                editor.value = child.kind.map(Kind::Entity);
            }
        }
        editor
    }

    fn selection(&self) -> bool {
        matches!(self.value, Some(Kind::Choice(_)))
    }

    fn problem(&self, g: &WorkspaceScreen) -> Option<Name> {
        let name = self.name.trim();
        let schema = g.sidebar.catalog.schema(self.ty);
        let duplicate = schema
            .fields
            .iter()
            .filter(|f| Some(f.group) == self.group)
            .copied()
            .map(Member::Field)
            .chain(
                schema
                    .children
                    .iter()
                    .filter(|_| self.group.is_none())
                    .copied()
                    .map(Member::Child),
            )
            .any(|m| m.name() == name && self.before != Some(m));
        if name.is_empty() {
            return Some("Enter a name.");
        }
        if duplicate {
            return Some("This name is already in use.");
        }
        if self.value.is_none() {
            return Some("Choose an entity type.");
        }
        if self.selection() {
            if self.options.is_empty() || self.options.iter().any(|o| o.trim().is_empty()) {
                return Some("Enter a value for each option.");
            }
            if self
                .options
                .iter()
                .map(|s| s.trim())
                .collect::<HashSet<_>>()
                .len()
                != self.options.len()
            {
                return Some("Each option needs a different value.");
            }
        }
        None
    }

    fn kind(&self) -> Kind {
        let value = if self.selection() {
            Kind::selection(&self.options)
        } else {
            self.value.expect("validated value type")
        };
        self.containers
            .iter()
            .rev()
            .fold(value, |item, layer| layer.containing(item))
    }

    fn update(&self, g: &WorkspaceScreen, remove: bool) -> Update {
        let ty = self.ty;
        let mut package = g.sidebar.catalog.library.owner(ty).unwrap().clone();
        let definition = package.types.iter_mut().find(|t| t.name == ty).unwrap();
        let old = self.before.map(Member::name);
        let name = if remove {
            old.unwrap()
        } else {
            symbol(&self.name)
        };
        let mut renames = vec![];
        let mut child_rename = None;
        if let Some(group) = self.group {
            let fields = &mut definition.fields;
            let position = fields
                .iter()
                .position(|f| f.group == group && Some(f.name) == old)
                .unwrap_or(fields.len());
            if position < fields.len() {
                fields.remove(position);
            }
            if !remove {
                fields.insert(
                    position,
                    Field {
                        group,
                        name,
                        kind: self.kind(),
                        optional: self.optional,
                    },
                );
                if let Some(from) = old
                    && from != name
                {
                    renames.push(Rename {
                        ty,
                        group,
                        from,
                        to: name,
                    });
                }
            }
        } else {
            let children = &mut definition.children;
            let position = children
                .iter()
                .position(|f| Some(f.name) == old)
                .unwrap_or(children.len());
            if position < children.len() {
                children.remove(position);
            }
            if !remove {
                let Kind::Entity(kind) = self.kind() else {
                    unreachable!()
                };
                children.insert(
                    position,
                    ChildField {
                        name,
                        kind: Some(kind),
                        named: self.named,
                    },
                );
                child_rename = old.filter(|&o| o != name).map(|from| (ty, from, name));
            }
        }
        let mut update = Update::local(package);
        update.renames = renames;
        update.child_rename = child_rename;
        update
    }

    pub(super) fn submit(self, g: &mut WorkspaceScreen, cx: &mut Cx) {
        if self.problem(g).is_some() {
            return;
        }
        let update = self.update(g, false);
        let review = g.session().inspector.read(cx).review(&update);
        if review.destructive
            || !review.blockers.is_empty()
            || super::review::incomplete(g, &review, cx)
        {
            show(
                g,
                Draft::Confirm {
                    target: self.ty,
                    title: "Review changes".into(),
                    action: "Apply changes",
                    update,
                },
                cx,
            );
        } else {
            let message = if self.before.is_none() {
                "Added"
            } else {
                "Saved"
            };
            apply(
                g,
                update,
                self.ty,
                format!("{message} {}.", self.name.trim()),
                cx,
            );
        }
    }

    fn requirement(&self, t: Theme, cx: &Cx) -> Stateful<Div> {
        let choices = [("Required", false), ("Optional", true)].map(|(label, optional)| {
            Toggle::new(label, label, self.optional == optional)
                .on_click(cx.listener(move |g, _, _, cx| modify(g, cx, |e| e.optional = optional)))
        });
        let toggle = ToggleGroup::new("requirement", choices)
            .variant(ToggleVariant::Segmented)
            .spacing(2.)
            .render(t)
            .aria_label("Requirement");
        FieldSet::group("requirement-field", "Requirement")
            .gap(px(6.))
            .child(Label::new("Requirement").render(t))
            .child(toggle)
    }

    fn child_shape(&self, t: Theme, cx: &Cx) -> Stateful<Div> {
        let choices = [
            ("Collection", Icon::Layers, false),
            ("Named child", Icon::Box, true),
        ]
        .map(|(label, icon, named)| {
            Toggle::new(label, label, self.named == named)
                .icon(icon)
                .on_click(cx.listener(move |g, _, _, cx| modify(g, cx, |e| e.named = named)))
        });
        let toggle = ToggleGroup::new("child-shape", choices)
            .variant(ToggleVariant::Segmented)
            .spacing(2.)
            .render(t)
            .aria_label("Structure");
        let help = if self.named {
            "Each parent can have one child with this name."
        } else {
            "Each parent can contain multiple children of this type."
        };
        FieldSet::group("children", "Structure")
            .gap_1()
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .child(Label::new("Structure").render(t))
                    .child(toggle),
            )
            .child(muted(help, t))
    }

    fn choices(&self, t: Theme, window: &mut Window, cx: &mut Cx) -> Div {
        column()
            .gap_1()
            .child(
                row()
                    .justify_between()
                    .child(Label::new("Options").render(t))
                    .child(
                        action("add-option", "Add option", Icon::Plus)
                            .on_click(cx.listener(|g, _, _, cx| {
                                modify(g, cx, |e| e.options.push(String::new()))
                            }))
                            .render(t)
                            .debug_selector(|| "add-option".into()),
                    ),
            )
            .children(self.options.iter().enumerate().map(|(i, option)| {
                let input = Input::new(("option", i), option.clone())
                    .size(InputSize::Small)
                    .placeholder("Option")
                    .on_change(cx.listener(move |g, v: &String, _, cx| {
                        modify(g, cx, |e| e.options[i].clone_from(v))
                    }))
                    .render(t, window, cx)
                    .flex_1()
                    .min_w_0()
                    .aria_label(format!("Option {}", i + 1))
                    .debug_selector(move || format!("type-option-{i}"));
                let remove = Button::icon_action(
                    ("remove-option", i),
                    format!("Remove option {}", i + 1),
                    Icon::Close.render(14., t.muted_foreground),
                )
                .disabled(self.options.len() <= 1)
                .on_click(cx.listener(move |g, _, _, cx| {
                    modify(g, cx, |e| {
                        e.options.remove(i);
                    })
                }))
                .render(t)
                .debug_selector(move || format!("remove-option-{i}"));
                row().child(input).child(remove)
            }))
    }

    pub(super) fn dialog(&self, g: &WorkspaceScreen, window: &mut Window, cx: &mut Cx) -> Dialog {
        let t = g.theme;
        let ty = self.ty;
        let verb = if self.before.is_some() { "Edit" } else { "Add" };
        let noun = match self.group {
            Some(Group::Brief) => "brief field",
            Some(Group::Content) => "content field",
            None => "child",
        };
        let error = self.problem(g);
        let name = input(
            "member-name",
            "Name",
            &self.name,
            |draft, v| {
                if let Draft::Member(e) = draft {
                    e.name.clone_from(v);
                }
            },
            t,
            window,
            cx,
        );
        let mut body = if self.group.is_some() {
            column().gap_3().child(
                row()
                    .gap_3()
                    .flex_wrap()
                    .child(name.flex_1().min_w(px(130.)))
                    .child(self.requirement(t, cx)),
            )
        } else {
            column().gap_3().child(name).child(self.child_shape(t, cx))
        };
        body = body.child(self.type_pickers(g, window, cx));
        if self.selection() {
            body = body.child(
                self.choices(t, window, cx)
                    .pl(field_type::type_indent(self.containers.len())),
            );
        }
        if let Some(error) = error
            && !self.name.is_empty()
        {
            body = body.child(components::Field::error_message(error, t));
        }
        let renaming = self.before.is_some_and(|before| {
            !self.name.trim().is_empty() && self.name.trim() != before.name()
        });
        if self.group.is_some() && (self.before.is_none() || renaming) {
            let n = g.session().inspector.read(cx).instances(ty).count();
            if n > 0 {
                let help = if renaming {
                    "Values and references follow the new name."
                } else if self.optional {
                    "The field starts unset. Enter a value or mark it empty on each entity."
                } else {
                    "The field starts unset. Enter a value on each entity."
                };
                body = body.child(
                    row()
                        .items_start()
                        .rounded_md()
                        .bg(t.muted)
                        .p_2()
                        .child(div().pt(px(2.)).child(Icon::Info.render(15., t.blue())))
                        .child(
                            column()
                                .flex_1()
                                .gap_1()
                                .child(affected(n))
                                .child(muted(help, t)),
                        ),
                );
            }
        }
        if let Some(before) = self.before {
            let remove = if self.group.is_some() {
                "Remove field"
            } else {
                "Remove child definition"
            };
            body = body.child(
                row().border_t_1().border_color(t.border).pt_2().child(
                    action("remove-member", format!("{remove}…"), Icon::Minus)
                        .on_click(cx.listener(move |g, _, _, cx| {
                            if let Some(Draft::Member(editor)) = &g.session().type_editor.dialog {
                                let update = editor.update(g, true);
                                show(
                                    g,
                                    Draft::Confirm {
                                        target: ty,
                                        title: format!("Remove {}.{}?", ty, before.name()),
                                        action: remove,
                                        update,
                                    },
                                    cx,
                                );
                            }
                        }))
                        .render(t)
                        .text_color(t.destructive)
                        .debug_selector(|| "remove-member".into()),
                ),
            );
        }
        Dialog::new("type-member", format!("{verb} {noun} · {ty}"))
            .body(body)
            .cancel("Cancel")
            .confirm(if self.before.is_some() {
                "Save changes"
            } else if self.group.is_some() {
                "Add field"
            } else {
                "Add child"
            })
            .confirm_disabled(error.is_some())
    }
}
