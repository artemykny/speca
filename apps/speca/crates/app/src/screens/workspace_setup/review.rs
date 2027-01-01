use super::{BriefStatus, Page, Repository, WorkspaceSetup, column, footer, row};
use crate::models::branches::Branches;
use components::{
    Badge, BadgeVariant, Button, ButtonVariant, Card, Field, Icon, Input, InputSize, Item, Label,
    UiText,
};
use gpui::{Context, Div, FontWeight, KeyDownEvent, Role, Stateful, Window, div, prelude::*, px};

impl WorkspaceSetup {
    fn branch_error(&self) -> Option<&'static str> {
        Branches::validate_name(self.editing.as_ref()?.trim()).err()
    }

    fn submit_branch(&mut self, cx: &mut Context<Self>) {
        if self.branch_error().is_none()
            && let Some(edit) = self.editing.take()
        {
            self.branch = edit.trim().to_owned();
            cx.notify();
        }
    }

    fn introduction(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let line = row()
            .flex_wrap()
            .gap_y_0()
            .gap_x_1()
            .text_color(t.muted_foreground);
        if let Repository::Git { branch, .. } = self.repository {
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
        let error = self.branch_error();
        let branch = if let Some(edit) = &self.editing {
            let focus = self.focus("initial-branch-name", window, cx);
            Input::new("initial-branch-name", edit.clone())
                .focus_handle(&focus)
                .size(InputSize::Small)
                .select_on_focus()
                .invalid(error.is_some())
                .on_change(cx.listener(|s, value: &String, _, cx| {
                    if let Some(edit) = &mut s.editing {
                        edit.clone_from(value);
                        cx.notify();
                    }
                }))
                .on_submit(cx.listener(|s, _, _, cx| {
                    s.submit_branch(cx);
                    if s.editing.is_none() {
                        s.focus_next = Some("edit-branch");
                    }
                }))
                .render(t, window, cx)
                .w(px(144.))
                .aria_label("Initial branch")
                .debug_selector(|| "setup-branch-input".into())
                .on_key_down(cx.listener(|s, event: &KeyDownEvent, _, cx| {
                    if event.keystroke.key == "tab" {
                        s.submit_branch(cx);
                    }
                }))
                .on_mouse_down_out(cx.listener(|s, _, _, cx| s.submit_branch(cx)))
        } else {
            let focus = self.focus("edit-branch", window, cx);
            Button::new("edit-branch", self.branch.clone())
                .aria_label(format!("Change initial branch, {}", self.branch))
                .variant(ButtonVariant::Link)
                .on_click(cx.listener(|s, _, _, cx| {
                    s.editing = Some(s.branch.clone());
                    s.focus_next = Some("initial-branch-name");
                    cx.notify();
                }))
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

    fn root_type_field(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let t = self.theme;
        let focus = self.focus("root-type", window, cx);
        let value = self.selected.as_ref().map_or_else(
            || "Workspace (new local type)".to_owned(),
            |id| {
                let package = &self.marketplaces[id.market].packages[id.package];
                format!("{} · {}", package.types[id.kind].name, package.name)
            },
        );
        let trigger = Button::new("choose-root", value.clone())
            .variant(ButtonVariant::Outline)
            .icon(Icon::ChevronDown)
            .icon_color(t.muted_foreground)
            .popup_trigger()
            .expanded(matches!(self.page, Page::Marketplace | Page::Details(_)))
            .on_click(cx.listener(|s, _, _, cx| s.open_picker(cx)))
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

    fn files(&self) -> Div {
        let t = self.theme;
        let note =
            |text: &'static str| div().meta_text().text_color(t.muted_foreground).child(text);
        let brief = if matches!(self.brief, BriefStatus::Present) {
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

    fn initialize(&mut self, cx: &mut Context<Self>) {
        self.submit_branch(cx);
        if matches!(self.brief, BriefStatus::AppearsOnInitialize) {
            self.brief = BriefStatus::Present;
            cx.notify();
            return;
        }
        self.show(Page::Success, cx);
    }

    pub(super) fn review(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let invalid = self.branch_error().is_some() || matches!(self.brief, BriefStatus::Present);
        let body = column()
            .gap_3()
            .child(self.introduction(window, cx))
            .child(self.files())
            .when(
                matches!(self.repository, Repository::Folder { has_files: true }),
                |body| {
                    body.child(
                        div()
                            .meta_text()
                            .text_color(t.muted_foreground)
                            .child("Existing files will stay unchanged and untracked.")
                            .debug_selector(|| "untracked-files".into()),
                    )
                },
            )
            .child(self.root_type_field(window, cx));
        let confirm = Button::new("initialize", "Initialize workspace")
            .disabled(invalid)
            .on_click(cx.listener(|s, _, _, cx| s.initialize(cx)))
            .render(t)
            .debug_selector(|| "initialize-workspace".into());
        Card::new()
            .title(format!("Set up {}?", self.folder))
            .content(body)
            .footer(
                footer()
                    .child(self.navigate("cancel-setup", "Cancel", Page::Cancelled, cx))
                    .child(confirm),
            )
            .render(t)
    }
}
