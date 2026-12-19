mod model;

use super::left_sidebar::{CHILD_PADDING, file_name, group_heading, meta, stack};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, ContextMenu, DropdownMenu, DropdownMenuSize, Icon, Item,
    MenuItem, OverlayAlign, OverlaySide, Placement, Theme, Tooltip, UiText,
};
use gpui::{
    AnyElement, Context, Div, FontWeight, Hsla, Role, Stateful, Window, div, prelude::*, px,
};

use model::{Details, Document};
pub(super) use model::{Group, Inspector};

pub(super) const STORY: Story = Story::page(
    Section::Patterns,
    "Right sidebar",
    Icon::Info,
    "Add dependencies with + or right-click a dependency to remove it.",
    render,
)
.group("Sidebar")
.cases(&["Outdated", "Fresh"]);

const POLICIES: [&str; 3] = ["Inherit · Ask first", "Ask first", "Act independently"];

pub(super) fn kind_icon(kind: &str, t: Theme) -> (Icon, Hsla) {
    match kind {
        "Folder" => (Icon::Folder, t.muted_foreground),
        "Entity type" => (Icon::Tag, t.chart[3]),
        "Screen" | "Component" => (Icon::Layers, t.chart[3]),
        "Design rule" => (Icon::CheckCircle, t.chart[3]),
        "Brief" | "Specification" => (Icon::FileText, t.muted_foreground),
        _ => (Icon::Box, t.chart[2]),
    }
}

fn tip(text: String) -> Div {
    div().max_w(px(174.)).child(text)
}

fn identity(
    g: &Gallery,
    doc: Document,
    invalid_reason: Option<String>,
    outdated_reason: Option<String>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let (status, icon, tint, reason) = match (invalid_reason, outdated_reason) {
        (Some(reason), _) => ("Invalid", Icon::XCircle, t.destructive, reason),
        (_, Some(reason)) => ("Outdated", Icon::Warning, t.chart[4], reason),
        (None, None) => (
            "Fresh",
            Icon::CheckCircle,
            t.chart[2],
            "All dependencies are current.".into(),
        ),
    };
    let indicator = div()
        .id("freshness")
        .role(Role::Status)
        .tab_index(0)
        .aria_label(status)
        .aria_description(reason.clone())
        .debug_selector(move || format!("status-{status}"))
        .flex()
        .items_center()
        .gap(px(4.))
        .rounded(px(4.))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(1.)]))
        .child(icon.render(13., tint))
        .child(meta(status, t));
    let (symbol, tint) = kind_icon(doc.kind, t);
    stack()
        .px(px(12.))
        .pt(px(12.))
        .pb(px(8.))
        .gap(px(3.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(symbol.render(16., tint))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(doc.name)
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(meta(format!("@{:04x}", doc.version), t)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .pl(px(22.))
                .gap(px(4.))
                .child(meta(doc.kind, t).flex_1())
                .child(Tooltip::new("freshness-tip", indicator, tip(reason)).render(t, window, cx)),
        )
}

fn add_dependency(
    g: &Gallery,
    source: &'static str,
    available: Vec<Document>,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    let trigger = Button::new("add-dependency", "Add dependency")
        .size(ButtonSize::IconExtraSmall)
        .variant(ButtonVariant::Ghost)
        .icon(Icon::Plus)
        .icon_color(t.muted_foreground)
        .disabled(available.is_empty())
        .popup_trigger()
        .render(t)
        .debug_selector(|| "add-dependency".into());
    if available.is_empty() {
        return trigger;
    }
    let items = available
        .iter()
        .enumerate()
        .map(|(index, &doc)| MenuItem::new(index, doc.name).icon(kind_icon(doc.kind, t).0));
    DropdownMenu::new("available-dependencies", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, _, cx| {
            let target = available[*index];
            g.story
                .state::<Inspector>(cx)
                .update(cx, |state, _| state.add(source, target));
            g.story.set("Depends on", 1);
            g.story.log(format!("Added {}", target.name));
            cx.notify();
        }))
        .render(t, window, cx)
}

fn relation(
    g: &Gallery,
    source: &'static str,
    selected: Option<&'static str>,
    (related, recorded): (Document, u32),
    dependency: bool,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    let name = related.name;
    let (icon, tint) = kind_icon(related.kind, t);
    let version = if dependency {
        recorded
    } else {
        related.version
    };
    let stale = dependency && version != related.version;
    let detail = match related.kind {
        _ if !dependency => format!("{name} uses {source}@{recorded:04x}"),
        "Folder" => format!("Parent · {name}@{version:04x}"),
        "Entity type" => format!("Type definition · {name}@{version:04x}"),
        _ => format!("Uses @{version:04x} · Current @{:04x}", related.version),
    };
    let mut item = Item::compact(name, icon, tint);
    if stale {
        item = item.action(Icon::Warning.render(14., t.chart[4]));
    }
    let trigger = item
        .action(meta(format!("@{version:04x}"), t))
        .render_selectable(name, selected == Some(name), t)
        .debug_selector(move || format!("relation-{name}"))
        .aria_description(detail.clone())
        .pl(px(CHILD_PADDING))
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story.state::<Inspector>(cx).update(cx, |state, _| {
                state.selected.insert(source, name);
            });
            g.story.log(format!("Selected {name}"));
            cx.notify();
        }));
    let tooltip = if dependency {
        let menu = ContextMenu::new(
            ("dependency".into(), name),
            trigger,
            [MenuItem::new(0, "Remove dependency").destructive(true)],
        )
        .size(DropdownMenuSize::Small)
        .on_select(cx.listener(move |g, _, _, cx| {
            g.story
                .state::<Inspector>(cx)
                .update(cx, |state, _| state.remove(source, name));
            g.story.log(format!("Removed {name}"));
            cx.notify();
        }))
        .render(t, window, cx)
        .w_full();
        Tooltip::new(name, menu, tip(detail)).for_child()
    } else {
        Tooltip::new(name, trigger, tip(detail))
    };
    tooltip.render(t, window, cx)
}

fn autonomy(
    g: &Gallery,
    source: &'static str,
    selected: usize,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Div {
    let t = g.theme;
    let trigger = Button::new("policy", POLICIES[selected])
        .aria_label("Agent autonomy")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::ExtraSmall)
        .popup_trigger()
        .render(t)
        .flex_shrink_1()
        .min_w_0()
        .h(px(26.))
        .px(px(5.))
        .font_weight(FontWeight::NORMAL)
        .aria_value(POLICIES[selected])
        .debug_selector(|| "agent-autonomy".into())
        .child(Icon::ChevronDown.render(13., t.muted_foreground));
    let items = POLICIES.iter().enumerate().map(|(i, &policy)| {
        let item = MenuItem::new(i, policy);
        if selected == i {
            item.icon(Icon::CheckRegular)
        } else {
            item.inset(true)
        }
    });
    let menu = DropdownMenu::new("autonomy", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, _, cx| {
            g.story.state::<Inspector>(cx).update(cx, |state, _| {
                state.autonomy.insert(source, *index);
            });
            g.story
                .log(format!("Agent autonomy · {}", POLICIES[*index]));
            cx.notify();
        }))
        .render(t, window, cx)
        .min_w_0();
    div()
        .flex()
        .items_center()
        .pl(px(6.))
        .gap(px(4.))
        .child(meta("Autonomy", t).text_size(px(12.)).flex_none())
        .child(menu.ml_auto())
}

fn details(
    g: &Gallery,
    data: Details,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let source = data.document.name;
    let mut body = stack()
        .gap(px(8.))
        .child(autonomy(g, source, data.autonomy, window, cx));
    for (label, items, menu) in [
        ("Depends on", data.depends_on, Some(data.available)),
        ("Used by", data.used_by, None),
    ] {
        let dependencies = menu.is_some();
        let expanded = g.story.value_or(label, 1) != 0;
        let heading = group_heading(g, label, "", expanded, cx).flex_1();
        let header = div()
            .flex()
            .items_center()
            .child(heading)
            .when_some(menu, |s, available| {
                s.child(add_dependency(g, source, available, window, cx))
            });
        body = body.child(
            stack()
                .id(label)
                .role(Role::Group)
                .aria_label(label)
                .child(header)
                .when(expanded, |s| {
                    s.when(items.is_empty(), |s| {
                        s.child(
                            meta("None", g.theme)
                                .pl(px(CHILD_PADDING))
                                .line_height(px(22.)),
                        )
                    })
                    .children(items.into_iter().map(|item| {
                        relation(g, source, data.selected, item, dependencies, window, cx)
                    }))
                }),
        );
    }
    div()
        .id("entity-details")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(6.))
        .py(px(6.))
        .child(body)
}

pub(super) fn panel(
    g: &Gallery,
    path: &'static str,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> AnyElement {
    let t = g.theme;
    let name = file_name(path);
    let standalone = g.story.definition.name == STORY.name;
    let invalid_reason = if standalone {
        None
    } else {
        super::entity_view::invalid_reason(g, name, cx)
    };
    let mut data = g
        .story
        .state::<Inspector>(cx)
        .read(cx)
        .details(name, !standalone || g.story.case == 0);
    let id = ("right-sidebar".into(), path);
    window.with_element_namespace(id.clone(), |window| {
        div()
            .id(id)
            .role(Role::Complementary)
            .aria_label(name)
            .debug_selector(move || {
                if standalone {
                    "sidebar-navigation"
                } else {
                    "right-sidebar"
                }
                .into()
            })
            .size_full()
            .flex()
            .flex_col()
            .bg(t.sidebar)
            .text_color(t.foreground)
            .compact_text()
            .child(identity(
                g,
                data.document,
                invalid_reason,
                data.outdated_reason.take(),
                window,
                cx,
            ))
            .child(details(g, data, window, cx))
            .into_any_element()
    })
}

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    div()
        .size_full()
        .debug_selector(|| "sidebar-Right sidebar".into())
        .child(panel(g, "Design/Payment form", window, cx))
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
    use gpui::{Modifiers, MouseButton, TestAppContext, size};

    fn payment(g: &Gallery, cx: &mut Context<Gallery>) -> Details {
        g.story
            .state::<Inspector>(cx)
            .read(cx)
            .details("Payment form", g.story.case == 0)
    }

    #[gpui::test]
    fn references_select_without_opening_and_groups_collapse_independently(
        cx: &mut TestAppContext,
    ) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        let receipt = cx.debug_bounds("relation-Receipt").unwrap();
        let checkout = cx.debug_bounds("relation-Checkout").unwrap();
        assert_eq!(checkout.size.height, px(22.));
        assert!(cx.debug_bounds("status-Outdated").is_some());
        cx.simulate_mouse_move(checkout.center(), None, Modifiers::none());
        assert!(cx.debug_bounds("tooltip").is_some());
        click(cx, "relation-Checkout");
        assert_eq!(cx.debug_bounds("relation-Receipt"), Some(receipt));
        gallery.update(cx, |g, cx| {
            assert_eq!(payment(g, cx).selected, Some("Checkout"));
        });
        click(cx, "group-Depends on");
        assert!(cx.debug_bounds("relation-Checkout").is_none());
        assert!(cx.debug_bounds("relation-Receipt").is_some());
        click(cx, "group-Depends on");
        assert!(cx.debug_bounds("relation-Checkout").is_some());
    }

    fn right_click(cx: &mut gpui::VisualTestContext, selector: &'static str) {
        let target = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_mouse_down(target, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(target, MouseButton::Right, Modifiers::none());
    }

    #[gpui::test]
    fn dependency_has_one_tab_stop_and_a_keyboard_context_menu(cx: &mut TestAppContext) {
        let (_, cx) = focus_story(cx, STORY.name);
        click(cx, "relation-Screen");
        let away = cx.debug_bounds("group-Used by").unwrap().center();
        cx.simulate_mouse_move(away, None, Modifiers::none());
        cx.simulate_keystrokes("tab");
        assert!(cx.debug_bounds("tooltip").is_some());
        cx.simulate_keystrokes("shift-f10");
        assert!(cx.debug_bounds("menu-0-row-0").is_some());
        assert!(cx.debug_bounds("tooltip").is_none());
        cx.simulate_keystrokes("escape");
        assert!(cx.debug_bounds("relation-Checkout").is_some());
        cx.simulate_keystrokes("shift-f10 enter");
        assert!(cx.debug_bounds("relation-Checkout").is_none());
    }

    #[gpui::test]
    fn remove_only_the_targeted_dependency_and_re_add_its_current_version(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        right_click(cx, "relation-Receipt");
        assert!(cx.debug_bounds("menu-0").is_none());
        let checkout = cx.debug_bounds("relation-Checkout").unwrap();
        assert_eq!(
            checkout.size,
            cx.debug_bounds("relation-Design").unwrap().size
        );
        click(cx, "relation-Checkout");
        right_click(cx, "relation-Checkout");
        assert!(cx.debug_bounds("menu-0-row-0").is_some());
        click(cx, "menu-0-row-0");
        assert!(cx.debug_bounds("relation-Checkout").is_none());
        gallery.update(cx, |g, cx| assert!(payment(g, cx).selected.is_none()));
        click(cx, "group-Depends on");
        click(cx, "add-dependency");
        click(cx, "menu-0-row-1");
        assert!(cx.debug_bounds("relation-Checkout").is_some());
        gallery.update(cx, |g, cx| {
            let data = payment(g, cx);
            let (checkout, version) = data
                .depends_on
                .iter()
                .find(|(doc, _)| doc.name == "Checkout")
                .unwrap();
            assert_eq!(*version, checkout.version);
            assert!(data.outdated_reason.is_some());
        });
    }

    #[gpui::test]
    fn every_fresh_dependency_can_be_removed_and_restored(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        gallery.update(cx, |g, cx| {
            g.story = StoryState::new(&STORY, 1);
            cx.notify();
        });
        cx.run_until_parked();
        for selector in ["relation-Design", "relation-Screen", "relation-Checkout"] {
            right_click(cx, selector);
            click(cx, "menu-0-row-0");
            assert!(cx.debug_bounds(selector).is_none());
            assert!(cx.debug_bounds("status-Outdated").is_some());
        }
        assert!(cx.debug_bounds("relation-Receipt").is_some());
        gallery.update(cx, |g, cx| assert!(payment(g, cx).depends_on.is_empty()));
        for (selector, item) in [
            ("relation-Design", "menu-0-row-0"),
            ("relation-Screen", "menu-0-row-0"),
            ("relation-Checkout", "menu-0-row-1"),
        ] {
            click(cx, "add-dependency");
            click(cx, item);
            assert!(cx.debug_bounds(selector).is_some());
        }
        assert!(cx.debug_bounds("status-Fresh").is_some());
    }

    #[gpui::test]
    fn add_lists_only_available_dependencies_and_disables_when_full(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        gallery.update(cx, |g, cx| {
            g.story = StoryState::new(&STORY, 1);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("status-Fresh").is_some());
        click(cx, "add-dependency");
        assert!(cx.debug_bounds("menu-0-row-2").is_none());
        click(cx, "menu-0-row-0");
        assert!(cx.debug_bounds("relation-Cart").is_some());
        assert!(cx.debug_bounds("status-Outdated").is_some());
        click(cx, "add-dependency");
        assert!(cx.debug_bounds("menu-0-row-1").is_none());
        click(cx, "menu-0-row-0");
        assert!(cx.debug_bounds("relation-Orders").is_some());
        click(cx, "add-dependency");
        assert!(cx.debug_bounds("menu-0").is_none());
        for selector in ["relation-Cart", "relation-Orders"] {
            right_click(cx, selector);
            cx.simulate_keystrokes("end enter");
            assert!(cx.debug_bounds(selector).is_none());
        }
        assert!(cx.debug_bounds("status-Fresh").is_some());
    }

    #[gpui::test]
    fn autonomy_menu_anchors_to_the_value_and_fits_a_narrow_sidebar(cx: &mut TestAppContext) {
        let (gallery, cx) = focus_story(cx, STORY.name);
        let panel = cx.debug_bounds("sidebar-navigation").unwrap();
        let trigger = cx.debug_bounds("agent-autonomy").unwrap();
        click(cx, "agent-autonomy");
        let menu = cx.debug_bounds("menu-0").unwrap();
        assert!(menu.size.width < panel.size.width);
        assert!((menu.right() - trigger.right()).abs() <= px(0.5));
        assert!(menu.top() >= trigger.bottom());
        cx.simulate_keystrokes("escape");
        gallery.update(cx, |g, cx| {
            g.preview_size = size(px(220.), px(360.)).map(Some);
            cx.notify();
        });
        cx.run_until_parked();
        let panel = cx.debug_bounds("sidebar-navigation").unwrap();
        let trigger = cx.debug_bounds("agent-autonomy").unwrap();
        assert!(
            trigger.left() >= panel.left() && trigger.right() <= panel.right(),
            "{trigger:?} in {panel:?}"
        );
        click(cx, "agent-autonomy");
        cx.simulate_keystrokes("end enter");
        assert!(cx.debug_bounds("menu-0").is_none());
        assert_eq!(gallery.update(cx, |g, cx| payment(g, cx).autonomy), 2);
        assert_eq!(
            cx.debug_bounds("agent-autonomy").unwrap().right(),
            trigger.right()
        );
        click(cx, "agent-autonomy");
        click(cx, "menu-0-row-0");
        assert_eq!(gallery.update(cx, |g, cx| payment(g, cx).autonomy), 0);
    }
}
