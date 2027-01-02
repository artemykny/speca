use components::{
    AlertDialog, ButtonVariant, Checkbox, Combobox, Dialog, DialogAction, Field, Icon, Item, Label,
    Theme, UiText, control_focus,
};
use gpui::{AnyElement, App, Div, FontWeight, Hsla, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;

pub struct IncomingReference {
    pub label: SharedString,
    pub path: String,
    pub icon: (Icon, Hsla),
    pub description: String,
}

pub enum ChildDialog {
    Move {
        label: SharedString,
        source: String,
        destinations: Vec<String>,
        selected: Option<usize>,
        error: Option<String>,
        target: Option<String>,
        effect: Option<String>,
        references: Vec<IncomingReference>,
    },
    Delete {
        label: SharedString,
        paths: Vec<String>,
        keep: bool,
        references: Vec<IncomingReference>,
    },
}

pub(super) enum Action {
    Select(usize),
    Open(usize),
    Keep(bool),
    Finish(DialogAction),
}

type Listener = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

fn stack() -> Div {
    div().flex().flex_col().gap_3()
}

fn muted(text: impl Into<SharedString>, t: Theme) -> Div {
    div()
        .meta_text()
        .text_color(t.muted_foreground)
        .child(text.into())
}

impl ChildDialog {
    pub fn inline(self, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
        self.render(t, None, window, cx)
    }

    pub(super) fn render(
        self,
        t: Theme,
        action: Option<Listener>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let alert = matches!(self, Self::Delete { .. });
        let dialog = match self {
            Self::Move {
                label,
                source,
                destinations,
                selected,
                error,
                target,
                effect,
                references,
            } => {
                let focus = control_focus("destination-focus", window, cx);
                let mut picker = Combobox::new("destination", destinations)
                    .focus_handle(&focus)
                    .placeholder("Choose a parent and collection")
                    .selected(selected)
                    .invalid(error.is_some());
                if let Some(action) = action.clone() {
                    picker = picker
                        .on_select(move |i, window, cx| action(&Action::Select(*i), window, cx));
                }
                let picker = picker
                    .render(t, window, cx)
                    .w_full()
                    .aria_label("Move to")
                    .when_some(error.clone(), |s, message| s.aria_description(message))
                    .debug_selector(|| "child-destination".into());
                let disabled = selected.is_none() || error.is_some();
                let mut body = stack().child(
                    Field::new("move-to", Label::new("Move to").for_control(&focus), picker)
                        .error(error.unwrap_or_default())
                        .render(t),
                );
                if let Some(target) = target {
                    body = body.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::ArrowRight.render(14., t.muted_foreground))
                            .child(target),
                    );
                }
                if let Some(effect) = effect {
                    body = body.child(muted(effect, t));
                }
                if !references.is_empty() {
                    body = body
                        .child(incoming(references, t, &action))
                        .child(muted("References will follow the move.", t));
                }
                Dialog::new("move-child", format!("Move “{label}”"))
                    .description(source)
                    .body(body)
                    .cancel("Cancel")
                    .confirm("Move")
                    .confirm_disabled(disabled)
            }
            Self::Delete {
                label,
                paths,
                keep,
                references,
            } => {
                let mut body = stack();
                if paths.len() > 1 {
                    body = body
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(format!("{} entities will be deleted", paths.len())),
                        )
                        .child(
                            div()
                                .id("delete-subtree")
                                .max_h(px(110.))
                                .overflow_y_scroll()
                                .children(paths.into_iter().map(|path| muted(path, t))),
                        );
                } else {
                    body = body.children(paths.into_iter().map(|path| muted(path, t)));
                }
                let has_references = !references.is_empty();
                body = body.child(incoming(references, t, &action));
                if has_references {
                    let mut option =
                        Checkbox::new("keep-references", "Keep references unresolved", keep);
                    if let Some(action) = action.clone() {
                        option = option.on_click(move |_, window, cx| {
                            action(&Action::Keep(!keep), window, cx)
                        });
                    }
                    let option = option.render(t).debug_selector(|| "keep-references".into());
                    let note = if keep {
                        "Entities with unresolved references will be invalid."
                    } else {
                        "Speca will remove the listed references."
                    };
                    body = body.child(
                        stack().gap_1().child(option).child(
                            muted(note, t)
                                .pl(px(24.))
                                .when(keep, |s| s.text_color(t.destructive)),
                        ),
                    );
                }
                Dialog::new("delete-child", format!("Delete “{label}”?"))
                    .body(body)
                    .cancel("Cancel")
                    .confirm("Delete")
                    .confirm_variant(ButtonVariant::Destructive)
            }
        };
        let dialog = match action {
            Some(action) => dialog
                .on_action(move |event, window, cx| action(&Action::Finish(*event), window, cx)),
            None => dialog.inline(),
        };
        if alert {
            AlertDialog::new(dialog).render(t, window, cx)
        } else {
            dialog.render(t, window, cx)
        }
    }
}

fn incoming(links: Vec<IncomingReference>, t: Theme, action: &Option<Listener>) -> Div {
    if links.is_empty() {
        return muted("No incoming references.", t);
    }
    let count = links.len();
    let heading = if count == 1 {
        "1 incoming reference".into()
    } else {
        format!("{count} incoming references")
    };
    stack()
        .gap_1()
        .child(div().font_weight(FontWeight::MEDIUM).child(heading))
        .child(
            div()
                .id("incoming")
                .max_h(px(164.))
                .overflow_y_scroll()
                .border_1()
                .border_color(t.border)
                .rounded(px(Theme::RADIUS_SM))
                .p(px(2.))
                .children(links.into_iter().enumerate().map(|(i, link)| {
                    let (icon, tint) = link.icon;
                    Item::compact(link.label, icon, tint)
                        .description(link.description)
                        .action(Icon::ArrowSquareOut.render(14., t.muted_foreground))
                        .render_selectable(i, false, t)
                        .aria_label(format!("Open {}", link.path))
                        .debug_selector(move || format!("incoming-{i}"))
                        .when_some(action.clone(), |s, action| {
                            s.on_click(move |_, window, cx| action(&Action::Open(i), window, cx))
                        })
                })),
        )
}
