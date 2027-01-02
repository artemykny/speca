use super::{Page, Repository, SetupEvent, SetupView, WorkspaceSetup, column, footer, row};
use crate::models::branches::Branches;
use components::{
    Badge, BadgeVariant, Button, ButtonVariant, Card, Field, Icon, Input, InputSize, Item, Label,
    UiText,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, KeyDownEvent, Role, Stateful, Window, div,
    prelude::*, px,
};

pub enum Branch<'a> {
    Existing(&'static str),
    Initial(&'a str),
    Editing {
        name: &'a str,
        error: Option<&'static str>,
    },
}

pub struct FolderReview<'a> {
    pub folder: &'static str,
    pub branch: Branch<'a>,
    pub untracked_files: bool,
    pub brief_exists: bool,
    pub root_type: AnyElement,
}

impl WorkspaceSetup {
    fn branch_error(&self) -> Option<&'static str> {
        Branches::validate_name(self.editing.as_ref()?.trim()).err()
    }

    pub(super) fn submit_branch(&mut self, cx: &mut Context<Self>) {
        if self.branch_error().is_none()
            && let Some(edit) = self.editing.take()
        {
            self.branch = edit.trim().to_owned();
            cx.notify();
        }
    }

    pub(super) fn initialize(&mut self, cx: &mut Context<Self>) {
        self.submit_branch(cx);
        // The folder may have changed since the review opened.
        if (self.check_brief)(self.folder) {
            self.brief_exists = true;
            cx.notify();
            return;
        }
        self.show(Page::Success, cx);
    }

    pub(super) fn review(
        &self,
        view: &SetupView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let branch = match self.repository {
            Repository::Git { branch } => Branch::Existing(branch),
            Repository::Folder { .. } => match self.editing.as_deref() {
                Some(name) => Branch::Editing {
                    name,
                    error: self.branch_error(),
                },
                None => Branch::Initial(&self.branch),
            },
        };
        let selected = self.selected.map(|id| {
            let package = &self.marketplaces[id.market].packages[id.package];
            (package.types[id.kind].name, package.name)
        });
        let expanded = matches!(self.page, Page::Marketplace | Page::Details(_));
        view.folder_review(
            FolderReview {
                folder: self.folder,
                branch,
                untracked_files: matches!(self.repository, Repository::Folder { has_files: true }),
                brief_exists: self.brief_exists,
                root_type: view
                    .root_type_field(selected, expanded, window, cx)
                    .into_any_element(),
            },
            window,
            cx,
        )
    }
}

impl SetupView {
    fn introduction(&self, branch: Branch<'_>, window: &mut Window, cx: &mut App) -> Div {
        let t = self.theme;
        let line = row()
            .flex_wrap()
            .gap_y_0()
            .gap_x_1()
            .text_color(t.muted_foreground);
        let (name, editing, error) = match branch {
            Branch::Existing(branch) => {
                return line
                    .child("Speca will add the files listed below to the current branch,")
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.foreground)
                            .child(format!("{branch}."))
                            .debug_selector(|| "current-branch".into()),
                    );
            }
            Branch::Initial(name) => (name, false, None),
            Branch::Editing { name, error } => (name, true, error),
        };
        let branch = if editing {
            let focus = self.focus("initial-branch-name", window, cx);
            Input::new("initial-branch-name", name.to_owned())
                .focus_handle(&focus)
                .size(InputSize::Small)
                .select_on_focus()
                .invalid(error.is_some())
                .on_change(self.on(|value: &String| SetupEvent::BranchChanged(value.clone())))
                .on_submit(self.on(|_| SetupEvent::SubmitBranch {
                    restore_focus: true,
                }))
                .render(t, window, cx)
                .w(px(144.))
                .aria_label("Initial branch")
                .debug_selector(|| "setup-branch-input".into())
                .on_key_down({
                    let submit = self.on(|_| SetupEvent::SubmitBranch {
                        restore_focus: false,
                    });
                    move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "tab" {
                            submit(event, window, cx);
                        }
                    }
                })
                .on_mouse_down_out(self.on(|_| SetupEvent::SubmitBranch {
                    restore_focus: false,
                }))
        } else {
            let focus = self.focus("edit-branch", window, cx);
            Button::new("edit-branch", name.to_owned())
                .aria_label(format!("Change initial branch, {name}"))
                .variant(ButtonVariant::Link)
                .on_click(self.on(|_| SetupEvent::EditBranch))
                .render(t)
                .track_focus(&focus)
                .px_0()
                .border_0()
                .h(px(20.))
                .max_w(px(190.))
                .overflow_hidden()
                .justify_start()
                .text_color(t.foreground)
                .font_weight(FontWeight::SEMIBOLD)
                .underline()
                .debug_selector(|| "edit-initial-branch".into())
        };
        column()
            .gap_1()
            .child(
                line.child("Speca will initialize Git on")
                    .child(row().gap_0().child(branch).child(","))
                    .child("then create and commit")
                    .child("only the files listed below."),
            )
            .when_some(error, |body, error| {
                body.child(Field::error_message(error, t).aria_label(error))
            })
    }

    pub fn root_type_field(
        &self,
        selected: Option<(&str, &str)>,
        expanded: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let t = self.theme;
        let focus = self.focus("root-type", window, cx);
        let value = selected.map_or_else(
            || "Workspace (new local type)".to_owned(),
            |(kind, package)| format!("{kind} · {package}"),
        );
        let trigger = Button::new("choose-root", value.clone())
            .variant(ButtonVariant::Outline)
            .icon(Icon::ChevronDown)
            .icon_color(t.muted_foreground)
            .popup_trigger()
            .expanded(expanded)
            .on_click(self.on(|_| SetupEvent::OpenPicker))
            .render(t)
            .track_focus(&focus)
            .w_full()
            .flex_row_reverse()
            .justify_between()
            .font_weight(FontWeight::NORMAL)
            .aria_label("Root entity type")
            .aria_value(value)
            .debug_selector(|| "choose-root".into());
        Field::new(
            "root-type-field",
            Label::new("Root entity type").for_control(&focus),
            trigger,
        )
        .render(t)
    }

    fn files(&self, brief_exists: bool) -> Div {
        let t = self.theme;
        let note =
            |text: &'static str| div().meta_text().text_color(t.muted_foreground).child(text);
        let brief = if brief_exists {
            Item::compact("brief.md", Icon::FileText, t.destructive).action(
                Badge::new("Already exists")
                    .variant(BadgeVariant::Destructive)
                    .render(t)
                    .id("brief-conflict")
                    .role(Role::Alert)
                    .aria_label("brief.md already exists")
                    .debug_selector(|| "brief-conflict".into()),
            )
        } else {
            Item::compact("brief.md", Icon::FileText, t.muted_foreground)
                .action(note("Empty brief"))
        };
        column()
            .gap_1()
            .child(brief.render(t).h(px(28.)))
            .child(
                Item::compact(".speca/", Icon::Folder, t.chart[1])
                    .action(note("Workspace settings"))
                    .render(t)
                    .h(px(28.)),
            )
            .child(
                Item::compact("entity_types/", Icon::Folder, t.chart[1])
                    .action(note("Local entity types"))
                    .render(t)
                    .h(px(28.))
                    .debug_selector(|| "local-types".into()),
            )
    }

    pub fn folder_review(&self, data: FolderReview<'_>, window: &mut Window, cx: &mut App) -> Div {
        let t = self.theme;
        let invalid =
            data.brief_exists || matches!(data.branch, Branch::Editing { error: Some(_), .. });
        let body = column()
            .gap_3()
            .child(self.introduction(data.branch, window, cx))
            .child(self.files(data.brief_exists))
            .when(data.untracked_files, |body| {
                body.child(
                    div()
                        .meta_text()
                        .text_color(t.muted_foreground)
                        .child("Existing files will stay unchanged and untracked.")
                        .debug_selector(|| "untracked-files".into()),
                )
            })
            .child(data.root_type);
        let confirm = Button::new("initialize", "Initialize workspace")
            .disabled(invalid)
            .on_click(self.on(|_| SetupEvent::Initialize))
            .render(t)
            .debug_selector(|| "initialize-workspace".into());
        Card::new()
            .title(format!("Set up {}?", data.folder))
            .content(body)
            .footer(
                footer()
                    .child(self.navigate("cancel-setup", "Cancel", Page::Cancelled))
                    .child(confirm),
            )
            .render(t)
    }
}
