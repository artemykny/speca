use std::{collections::HashSet, rc::Rc};

use super::{PANEL_INSET, Selection, WorkspaceScreen, heading, meta, stack};
use components::{
    Button, ButtonGroup, ButtonSize, DropdownMenu, DropdownMenuSize, Field, Icon, Input, InputSize,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip, TreeItem, control_focus,
};
use gpui::{App, Context, Div, Hsla, KeyDownEvent, Role, Stateful, Window, div, prelude::*, px};

pub struct CommitForm {
    pub message: String,
    pub invalid: bool,
    pub enabled: bool,
    pub staged: bool,
}

pub struct CommitFile {
    pub path: &'static str,
    pub icon: (Icon, Hsla),
    pub staged: bool,
    pub new_file: bool,
}

#[derive(Default)]
pub struct CommitFiles {
    pub files: Vec<CommitFile>,
    pub selected: Option<&'static str>,
    pub collapsed: HashSet<(bool, &'static str)>,
}

enum Action {
    Write(String),
    Submit(bool),
    Stage(Option<&'static str>, bool),
    Select(&'static str),
    Toggle(bool, &'static str),
}

type Listener = Rc<dyn Fn(&Action, &mut Window, &mut App)>;

fn handle(
    g: &mut WorkspaceScreen,
    event: &Action,
    _: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) {
    let sidebar = &mut g.session_mut().sidebar;
    let state = &mut sidebar.version_control;
    match *event {
        Action::Write(ref text) => {
            state.message.clone_from(text);
            state.missing_message = false;
        }
        Action::Submit(all) => {
            if state.message.trim().is_empty() {
                state.missing_message = true;
            } else if let Some(id) = sidebar
                .repository
                .update(cx, |repo, _| repo.commit(&state.message, all))
            {
                state.message.clear();
                state.selected = Some(Selection::Commit(id));
                g.set_expanded("History", true);
            }
        }
        Action::Stage(path, staged) => {
            sidebar
                .repository
                .update(cx, |repo, _| repo.set_staged(path, !staged));
            // Reveal the destination without expanding unrelated folders.
            state.collapsed.retain(|&(group, item)| {
                group == staged
                    || path.is_some_and(|path| {
                        item != "Staged Changes" && item != "Changes" && !path.starts_with(item)
                    })
            });
            state.missing_message = false;
        }
        Action::Select(path) => state.selected = Some(Selection::File(path)),
        Action::Toggle(staged, folder) => {
            let key = (staged, folder);
            if !state.collapsed.remove(&key) {
                state.collapsed.insert(key);
            }
        }
    }
    cx.notify();
}

pub(in crate::views::left_sidebar) fn commit_panel(
    g: &WorkspaceScreen,
    window: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> Div {
    let t = g.theme;
    let sidebar = &g.session().sidebar;
    let state = &sidebar.version_control;
    let repo = sidebar.repository.read(cx);
    let form = CommitForm {
        message: state.message.clone(),
        invalid: state.missing_message,
        enabled: repo.actions.is_some(),
        staged: repo.changes.iter().any(|f| f.staged),
    };
    let files = CommitFiles {
        files: repo
            .changes
            .iter()
            .map(|change| CommitFile {
                path: change.path,
                icon: g.sidebar.file_icon(change.path, t),
                staged: change.staged,
                new_file: change.new_file,
            })
            .collect(),
        collapsed: state.collapsed.clone(),
        selected: match state.selected {
            Some(Selection::File(path)) => Some(path),
            _ => None,
        },
    };
    let action: Listener = Rc::new(cx.listener(handle));
    let message =
        (!files.files.is_empty()).then(|| form.build(Some(action.clone()), t, window, cx));
    commit_layout(message, files.build(Some(action), t, window, cx))
}

pub fn commit_layout(form: Option<Div>, files: impl IntoElement) -> Div {
    stack().gap(px(6.)).children(form).child(files)
}

impl CommitForm {
    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        self.build(None, t, window, cx)
    }

    fn build(self, action: Option<Listener>, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        let shortcut = if cfg!(target_os = "macos") {
            "⌘Enter"
        } else {
            "Ctrl+Enter"
        };
        let empty = self.message.trim().is_empty();
        let staged = self.enabled && self.staged;
        let focus = control_focus("commit-focus", window, cx);
        let mut input = Input::new("commit-message", self.message)
            .size(InputSize::Small)
            .focus_handle(&focus)
            .placeholder(format!("Message ({shortcut})"))
            .invalid(self.invalid);
        let mut submit = Button::new("commit", "Commit")
            .size(ButtonSize::Small)
            .aria_label("Commit staged changes")
            .icon(Icon::CheckRegular)
            .disabled(!staged);
        if let Some(handler) = action.clone() {
            let write = handler.clone();
            input = input.on_change(move |text, w, cx| write(&Action::Write(text.clone()), w, cx));
            submit = submit.on_click(move |_, w, cx| {
                if empty {
                    focus.focus(w, cx);
                }
                handler(&Action::Submit(false), w, cx);
            });
        }
        let input = input
            .render(t, window, cx)
            .when_some(action.clone(), |input, handler| {
                input.capture_key_down(move |event: &KeyDownEvent, w, cx| {
                    let key = &event.keystroke;
                    let command = if cfg!(target_os = "macos") {
                        key.modifiers.platform
                    } else {
                        key.modifiers.control
                    };
                    if command && key.key == "enter" {
                        w.prevent_default();
                        cx.stop_propagation();
                        if staged && !event.is_held {
                            handler(&Action::Submit(false), w, cx);
                        }
                    }
                })
            })
            .debug_selector(|| "commit-message".into())
            .aria_label("Commit message")
            .aria_description(format!("{shortcut} commits staged changes"));
        let trigger = Button::new("commit-options", "More commit actions")
            .size(ButtonSize::IconExtraSmall)
            .icon(Icon::ChevronDown)
            .popup_trigger();
        let actions = ButtonGroup::new("commit-actions")
            .button_with(submit, |button| {
                button.flex_1().debug_selector(|| "commit".into())
            })
            .button_with(trigger, |button| {
                let trigger = button
                    .h(px(Theme::SMALL_CONTROL_HEIGHT))
                    .debug_selector(|| "commit-options".into());
                let Some(handler) = action else {
                    return trigger;
                };
                DropdownMenu::new(
                    "commit-menu",
                    trigger,
                    [
                        MenuItem::new(0, "Commit staged").disabled(!staged || empty),
                        MenuItem::new(1, "Commit all").disabled(!self.enabled || empty),
                    ],
                )
                .size(DropdownMenuSize::Small)
                .placement(Placement {
                    align: OverlayAlign::End,
                    ..Placement::new(OverlaySide::Bottom)
                })
                .on_select(move |command, w, cx| handler(&Action::Submit(*command == 1), w, cx))
                .render(t, window, cx)
            })
            .render(t)
            .aria_label("Commit actions");
        stack()
            .p(px(5.))
            .gap_2()
            .child(input)
            .when(self.invalid, |s| {
                s.child(
                    Field::error_message("Enter a commit message.", t)
                        .debug_selector(|| "commit-error".into()),
                )
            })
            .child(actions)
    }
}

fn stage_button(
    handler: Option<Listener>,
    path: Option<&'static str>,
    staged: bool,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let (verb, icon) = if staged {
        ("Unstage", Icon::Minus)
    } else {
        ("Stage", Icon::Plus)
    };
    let name = path.map_or("all", crate::entities::file_name);
    let label = if path.is_some() {
        format!("{verb} changes")
    } else {
        format!("{verb} all changes")
    };
    let action = Button::icon_action(
        verb,
        format!("{verb} {name}"),
        icon.render(15., t.muted_foreground),
    )
    .hover_bg(t.border)
    .render(t)
    .when_some(handler, |s, handler| {
        s.on_click(move |_, w, cx| {
            cx.stop_propagation();
            handler(&Action::Stage(path, staged), w, cx);
        })
    })
    .debug_selector(move || format!("{}-{name}", verb.to_lowercase()))
    .size(px(22.))
    .rounded(px(4.))
    .when(path.is_some(), |s| {
        s.opacity(0.).group_hover("tree-item", |s| s.opacity(1.))
    })
    .focus_visible(|s| s.opacity(1.).bg(t.border));
    Tooltip::new((gpui::ElementId::from(verb), name), action, label).render(t, window, cx)
}

impl CommitFiles {
    pub fn render(self, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        self.build(None, t, window, cx)
    }

    fn build(self, handler: Option<Listener>, t: Theme, window: &mut Window, cx: &mut App) -> Div {
        if self.files.is_empty() {
            return div()
                .p(px(8.))
                .child(meta("Working tree clean", t).debug_selector(|| "commit-clean".into()));
        }
        let sections = stack()
            .id("commit-tree")
            .role(Role::Tree)
            .aria_label("Commit changes")
            .mx(px(-PANEL_INSET))
            .gap(px(6.))
            .children([true, false].into_iter().filter_map(|staged| {
                let id = if staged { "staged" } else { "unstaged" };
                self.files
                    .iter()
                    .any(|file| file.staged == staged)
                    .then(|| {
                        div()
                            .id(id)
                            .child(self.section(staged, handler.clone(), t, window, cx))
                    })
            }));
        div()
            .debug_selector(|| "commit-files".into())
            .child(sections)
    }

    fn section(
        &self,
        staged: bool,
        action: Option<Listener>,
        t: Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let label = if staged { "Staged Changes" } else { "Changes" };
        let prefix = if staged { "staged" } else { "unstaged" };
        let expanded = !self.collapsed.contains(&(staged, label));
        let toggle = |folder| {
            let action = action.clone();
            move |_: &gpui::Modifiers, w: &mut Window, cx: &mut App| {
                if let Some(handler) = &action {
                    handler(&Action::Toggle(staged, folder), w, cx);
                }
            }
        };
        let header = heading(label, expanded, toggle(label), t)
            .debug_selector(move || format!("{prefix}-{label}"))
            .child(stage_button(action.clone(), None, staged, t, window, cx).ml_auto());
        let group = div().flex().flex_col().child(header);
        if !expanded {
            return group;
        }
        let mut rows = div().flex().flex_col().py_1();
        let mut last_folder = None;
        for file in self.files.iter().filter(|f| f.staged == staged) {
            let path = file.path;
            let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
            let open = !self.collapsed.contains(&(staged, folder));
            if !folder.is_empty() && last_folder != Some(folder) {
                let folder_row = TreeItem::new(format!("{prefix}-{folder}"), folder, 0)
                    .icon(Icon::Folder, t.chart[1])
                    .branch(open, toggle(folder))
                    .render_row(t)
                    .aria_level(2)
                    .debug_selector(move || format!("{prefix}-{folder}"));
                rows = rows.child(folder_row);
                last_folder = Some(folder);
            }
            if !open {
                continue;
            }
            let stage = stage_button(action.clone(), Some(path), staged, t, window, cx);
            let (status, description, color) = if !file.new_file {
                ("M", "Modified", t.blue())
            } else if staged {
                ("A", "Added", t.chart[2])
            } else {
                ("U", "Untracked", t.chart[2])
            };
            let mut item = TreeItem::new(path, name, 1)
                .icon(file.icon.0, file.icon.1)
                .selected(self.selected == Some(path));
            if let Some(handler) = action.clone() {
                item = item.on_activate(move |_, w, cx| handler(&Action::Select(path), w, cx));
            }
            let row = item
                .render_row(t)
                .aria_level(3)
                .aria_label(path)
                .aria_description(description)
                .debug_selector(move || format!("file-{name}"))
                .child(stage.ml_auto())
                .child(
                    meta(status, t)
                        .debug_selector(move || format!("status-{name}"))
                        .flex_none()
                        .w(px(16.))
                        .text_center()
                        .text_color(color),
                );
            rows = rows.child(row);
        }
        group.child(rows)
    }
}
