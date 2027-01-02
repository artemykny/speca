use super::{WorkspaceScreen, actions, branches, heading, history::history, stack};
use crate::{
    models::branches::{Branch, BranchError},
    views::window_layout,
};
use components::{
    Button, ButtonSize, ButtonVariant, Dialog, DialogAction, Field, Icon, Input, Label,
    OverlaySide, Placement, Popover, Select, Theme, Tooltip, TreeItem, UiText, control_focus,
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, Pixels, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};

#[derive(Clone, Default)]
pub(in crate::views::left_sidebar) struct Draft {
    name: String,
    source: usize,
}

fn set_draft(g: &mut WorkspaceScreen, value: Option<Draft>, cx: &mut Context<WorkspaceScreen>) {
    g.sidebar.draft = value;
    cx.notify();
}

fn create(g: &mut WorkspaceScreen, draft: &Draft, cx: &mut Context<WorkspaceScreen>) {
    let name = draft.name.trim();
    let inspected = window_layout::active_path(g, cx)
        .filter(|_| draft.source == g.branch && !branches::current(g, cx).active);
    let repository = g
        .session_for(draft.source)
        .sidebar
        .repository
        .read(cx)
        .fork();
    let index = g.sidebar.branches.update(cx, |branches, _| {
        branches.add(Branch::new(name.to_owned(), true))
    });
    g.add_branch(index, cx);
    g.session_for(index)
        .sidebar
        .repository
        .update(cx, |repo, _| *repo = repository);
    g.set_expanded("History", true);
    branches::switch(g, index, cx);
    if let Some(path) = inspected {
        window_layout::open_file(g, path, cx);
    }
}

pub struct NewBranch {
    pub name: Input,
    pub source: Select,
    pub error: Option<&'static str>,
    pub tip: Option<String>,
    pub disabled: bool,
}

impl NewBranch {
    pub fn new(
        name: impl Into<SharedString>,
        sources: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
        tip: Option<String>,
    ) -> Self {
        Self {
            name: Input::new("branch-name", name),
            source: Select::new("branch-source", sources).selected(selected),
            error: None,
            disabled: tip.is_none(),
            tip,
        }
    }

    pub fn dialog(self, t: Theme, window: &mut Window, cx: &mut App) -> Dialog {
        let focus = control_focus("branch-name-focus", window, cx);
        let input = self
            .name
            .focus_handle(&focus)
            .placeholder("Branch name")
            .invalid(self.error.is_some())
            .render(t, window, cx)
            .aria_label("Branch name")
            .debug_selector(|| "branch-name".into());
        let name_field = Field::new(
            "name-field",
            Label::new("Branch name").for_control(&focus),
            input,
        )
        .error(self.error.unwrap_or_default())
        .render(t)
        .when(self.error.is_some(), |s| {
            s.debug_selector(|| "branch-error".into())
        });
        let source_focus = control_focus("branch-source-focus", window, cx);
        let select = self
            .source
            .focus_handle(&source_focus)
            .render(t, window, cx)
            .w_full()
            .aria_label("Start from")
            .debug_selector(|| "branch-source".into());
        let source_field = Field::new(
            "source-field",
            Label::new("Start from").for_control(&source_focus),
            select,
        )
        .description(
            self.tip
                .unwrap_or_else(|| "This branch has no commits.".into()),
        );
        Dialog::new("new-branch-dialog", "New branch")
            .body(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(name_field)
                    .child(source_field.render(t)),
            )
            .cancel("Cancel")
            .confirm("Create and switch")
            .confirm_disabled(self.disabled || self.error.is_some())
            .confirm_on_enter(&focus)
    }
}

fn new_branch_dialog(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Option<AnyElement> {
    let draft = g.sidebar.draft.clone()?;
    let list = g.sidebar.branches.read(cx);
    let name = draft.name.trim();
    let error = list.validate(name).err();
    let source = draft.source;
    let ids = list.local.keys().copied().collect::<Vec<_>>();
    let tip = g
        .session_for(source)
        .sidebar
        .repository
        .read(cx)
        .history
        .last()
        .map(|tip| match tip.short_id {
            Some(hash) => format!("{hash} · {}", tip.subject),
            None => tip.subject.clone(),
        });
    let mut form = NewBranch::new(
        draft.name.clone(),
        list.local.values().map(|b| b.name.clone()),
        ids.iter().position(|&id| id == source).unwrap(),
        tip,
    );
    form.disabled |= error.is_some();
    form.error = error.filter(|_| !name.is_empty());
    form.name = form
        .name
        .on_change(cx.listener(move |g, name: &String, _, cx| {
            set_draft(
                g,
                Some(Draft {
                    name: name.clone(),
                    source,
                }),
                cx,
            );
        }));
    let name = draft.name.clone();
    form.source = form
        .source
        .on_select(cx.listener(move |g, source: &usize, _, cx| {
            set_draft(
                g,
                Some(Draft {
                    name: name.clone(),
                    source: ids[*source],
                }),
                cx,
            );
        }));
    Some(
        form.dialog(g.theme, window, cx)
            .on_action(cx.listener(move |g, action, _, cx| {
                if *action == DialogAction::Confirm {
                    create(g, &draft, cx);
                }
                set_draft(g, None, cx);
            }))
            .render(g.theme, window, cx),
    )
}

pub struct BranchNotice {
    kind: &'static str,
    title: String,
    description: String,
    width: Pixels,
    retry: Button,
}

impl BranchNotice {
    pub fn new(branch: &str, error: &BranchError) -> Self {
        match error {
            BranchError::Activation(reason) => Self {
                kind: "activation",
                title: "Activation failed".into(),
                description: reason.to_string(),
                width: px(226.),
                retry: Button::new("retry", "Retry"),
            },
            BranchError::Removal {
                merged_into,
                reason,
            } => Self {
                kind: "removal",
                title: match merged_into {
                    Some(target) => format!("Merged into “{target}”"),
                    None => "Worktree removal failed".to_owned(),
                },
                description: format!("“{branch}” is still active. {reason}"),
                width: px(252.),
                retry: Button::new("retry", "Retry removal"),
            },
        }
    }

    pub fn surface(self, t: Theme) -> Div {
        Popover::surface(t).w(self.width).child(self.content(t))
    }

    fn content(self, t: Theme) -> Div {
        let Self {
            kind,
            title,
            description,
            retry,
            ..
        } = self;
        let retry = retry
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::ExtraSmall)
            .icon(Icon::ArrowClockwise)
            .render(t)
            .debug_selector(move || format!("retry-{kind}"))
            .justify_start()
            .w_full();
        div()
            .flex()
            .flex_col()
            .p_1()
            .gap_1()
            .child(
                div()
                    .id("branch-error")
                    .debug_selector(move || format!("{kind}-error"))
                    .role(Role::Alert)
                    .aria_label(format!("{title}. {description}"))
                    .flex()
                    .flex_col()
                    .px_2()
                    .py_1()
                    .gap_1()
                    .compact_text()
                    .child(div().font_weight(FontWeight::MEDIUM).child(title))
                    .child(
                        div()
                            .meta_text()
                            .text_color(t.muted_foreground)
                            .child(description),
                    ),
            )
            .child(div().h_px().bg(t.border))
            .child(retry)
    }
}

fn branch_error(
    g: &WorkspaceScreen,
    index: usize,
    error: &BranchError,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Stateful<Div> {
    let t = g.theme;
    let name = &g.sidebar.branches.read(cx).local[&index].name;
    let mut notice = BranchNotice::new(name, error);
    let kind = notice.kind;
    let mut trigger = Button::icon_action(
        "show-branch-error",
        if matches!(error, BranchError::Removal { .. }) {
            "Worktree removal failed".to_owned()
        } else {
            notice.title.clone()
        },
        Icon::Warning
            .render(14., t.destructive)
            .group_hover("button", |s| {
                s.text_color(t.destructive.blend(t.foreground.opacity(0.2)))
            }),
    )
    .hover_bg(gpui::transparent_black())
    .render(t)
    .debug_selector(move || format!("show-{kind}-error"))
    .size(px(20.))
    .rounded(px(4.));
    // The branch row already supplies the selection highlight.
    trigger.style().background = None;
    if g.sidebar.pending.is_some() {
        return trigger.ml_auto().mr(px(3.));
    }
    notice.retry = actions::retry_button(notice.retry, g, index, error, cx);
    let title = notice.title.clone();
    let width = notice.width;
    Popover::new((kind, index), trigger, notice.content(t))
        .compact(width, title)
        .default_open(index == g.branch)
        .open_on_hover()
        .placement(Placement {
            offset: 16.,
            ..Placement::new(OverlaySide::Right)
        })
        .render(t, window, cx)
        .ml_auto()
        .mr(px(3.))
        .on_click(|_, _, cx| cx.stop_propagation())
}

pub struct LocalBranch {
    pub name: SharedString,
    pub current: bool,
    pub primary: bool,
    pub active: bool,
}

impl LocalBranch {
    fn status(&self) -> &'static str {
        if self.primary {
            "Default"
        } else if self.active {
            "Active"
        } else {
            "Inactive"
        }
    }

    fn row(&self, width: Pixels, error: Option<Stateful<Div>>, t: Theme) -> Stateful<Div> {
        let narrow = width < px(210.);
        let has_error = error.is_some();
        let mut item = TreeItem::new(format!("local-{}", self.name), self.name.clone(), 0)
            .selected(self.current)
            .icon(
                Icon::Branch,
                if self.current {
                    t.blue()
                } else {
                    t.muted_foreground
                },
            );
        if !narrow && !has_error {
            item = item.detail(self.status());
        }
        item.render_row(t)
            .w_full()
            .aria_level(2)
            .aria_description(self.status())
            .children(error)
            .when(narrow && !has_error, |s| {
                s.child(
                    div()
                        .ml_auto()
                        .mr(px(4.))
                        .size(px(7.))
                        .flex_none()
                        .rounded_full()
                        .when_else(
                            self.active,
                            |dot| dot.bg(t.chart[2]),
                            |dot| dot.border_1().border_color(t.muted_foreground),
                        ),
                )
            })
    }

    fn tooltip(
        &self,
        row: Stateful<Div>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let title = format!("{} · {}", self.name, self.status());
        Tooltip::new(("local-branch".into(), self.name.clone()), row, title)
            .for_child()
            .render(t, window, cx)
    }

    pub fn render(
        self,
        width: Pixels,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        self.tooltip(self.row(width, None, t), t, window, cx)
    }
}

pub struct BranchList {
    pub primary_selected: bool,
    pub no_commits: bool,
    pub expanded: bool,
    pub rows: Vec<Stateful<Div>>,
}

impl BranchList {
    pub fn render(self, width: Pixels, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        self.build(width, t, window, cx, |button| button, |_, _, _| {})
    }

    fn build(
        self,
        width: Pixels,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
        create: impl FnOnce(Button) -> Button,
        toggle: impl Fn(&gpui::Modifiers, &mut Window, &mut App) + 'static,
    ) -> Div {
        let plus = create(
            Button::icon_action(
                "new-branch",
                "New branch",
                Icon::Plus.render(15., t.muted_foreground),
            )
            .disabled(self.no_commits)
            .hover_bg(t.border),
        )
        .render(t)
        .debug_selector(|| "new-branch".into())
        .h(px(22.))
        .when_else(
            self.primary_selected && width >= px(226.),
            |s| s.w_auto().px(px(4.)).meta_text().child("New branch"),
            |s| s.w(px(22.)),
        )
        .rounded(px(4.));
        let hint = if self.no_commits {
            "Create the first commit before branching."
        } else {
            "New branch"
        };
        let plus = Tooltip::new("new-branch", plus, hint).render(t, window, cx);
        let header = heading("Local branches", self.expanded, toggle, t)
            .when(width < px(165.), |s| s.text_size(px(12.)))
            .debug_selector(|| "group-Local branches".into())
            .child(plus.ml_auto());
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(self.expanded, |s| {
                s.child(div().flex().flex_col().py_1().children(self.rows))
            })
    }
}

pub fn branch_layout(local: Option<Div>, history: impl IntoElement) -> Div {
    let sections = stack()
        .id("branches-tree")
        .role(Role::Tree)
        .aria_label("Branches")
        .gap(px(6.))
        .children(local)
        .child(history);
    div().size_full().child(
        div()
            .id("branch-scroll")
            .size_full()
            .compact_text()
            .overflow_y_scroll()
            .py(px(5.))
            .child(sections),
    )
}

pub(in crate::views::left_sidebar) fn branch_panel(
    g: &WorkspaceScreen,
    width: Pixels,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let selected = g.branch;
    let primary = g.sidebar.branches.read(cx).primary;
    let no_commits = g.session().sidebar.repository.read(cx).history.is_empty();
    let expanded = g.expanded("Local branches", true);
    let mut rows = Vec::new();
    if expanded {
        let mut local = g
            .sidebar
            .branches
            .read(cx)
            .local
            .iter()
            .map(|(&id, branch)| (id, branch.clone()))
            .collect::<Vec<_>>();
        local.sort_by_key(|(_, item)| !item.active);
        for (index, item) in local {
            let branch = LocalBranch {
                name: item.name,
                active: item.active,
                primary: index == primary,
                current: index == selected,
            };
            let error = item
                .error
                .as_ref()
                .map(|error| branch_error(g, index, error, window, cx));
            let row = branch
                .row(width, error, t)
                .cursor_pointer()
                .on_click(cx.listener(move |g, _, _, cx| branches::switch(g, index, cx)));
            let menu = actions::menu(g, index, row, window, cx);
            rows.push(if item.error.is_some() {
                menu
            } else {
                branch.tooltip(menu, t, window, cx)
            });
        }
    }
    let create = cx.listener(move |g, _, _, cx| {
        cx.stop_propagation();
        g.set_expanded("Local branches", true);
        set_draft(
            g,
            Some(Draft {
                source: selected,
                ..Draft::default()
            }),
            cx,
        );
    });
    let toggle = cx.listener(move |g, _, _, cx| {
        g.set_expanded("Local branches", !expanded);
        cx.notify();
    });
    let local = BranchList {
        primary_selected: selected == primary,
        expanded,
        no_commits,
        rows,
    }
    .build(
        width,
        t,
        window,
        cx,
        |button| button.on_click(create),
        toggle,
    );
    branch_layout(Some(local), history(g, selected, width, window, cx))
        .children(new_branch_dialog(g, window, cx))
        .children(actions::dialog(g, window, cx))
}
