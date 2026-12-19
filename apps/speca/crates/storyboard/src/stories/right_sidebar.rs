use super::left_sidebar::{
    CHILD_PADDING, PRODUCT_ENTITIES, group_heading, meta, row, stack, title,
};
use crate::{
    Gallery,
    catalog::{Section, Story},
};
use components::{
    Button, ButtonSize, ButtonVariant, ContextMenu, DropdownMenu, DropdownMenuSize, Icon, MenuItem,
    OverlayAlign, OverlaySide, Placement, Tooltip,
};
use gpui::{AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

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
const VERSION: &str = "8b16";
const CHECKOUT: &str = "d982";

fn dependency_names() -> impl Iterator<Item = &'static str> {
    ["Design", "Screen"]
        .into_iter()
        .chain(PRODUCT_ENTITIES.iter().copied())
}

fn current_version(name: &str) -> &'static str {
    match name {
        "Design" => "23a1",
        "Screen" => "e750",
        "Cart" => "3c12",
        "Checkout" => CHECKOUT,
        "Orders" => "07bf",
        _ => unreachable!(),
    }
}

fn initial_version(g: &Gallery, name: &str) -> Option<&'static str> {
    match name {
        "Checkout" if g.story.case == 0 => Some("c4e7"),
        "Design" | "Screen" | "Checkout" => Some(current_version(name)),
        _ => None,
    }
}

fn recorded_version(g: &Gallery, name: &'static str) -> Option<&'static str> {
    // The original reference can be stale. New references always use the current revision.
    match g.story.value(name) {
        0 => initial_version(g, name),
        1 => Some(current_version(name)),
        _ => None,
    }
}

fn depends_on(g: &Gallery) -> Vec<(&'static str, &'static str)> {
    dependency_names()
        .filter_map(|name| Some((name, recorded_version(g, name)?)))
        .collect()
}

fn outdated_reason(g: &Gallery) -> Option<String> {
    if let Some(version) = recorded_version(g, "Checkout")
        && version != CHECKOUT
    {
        return Some(format!("Checkout changed from @{version} to @{CHECKOUT}."));
    }
    if dependency_names().any(|name| recorded_version(g, name) != initial_version(g, name)) {
        return Some("Dependencies have changed since the last refresh.".into());
    }
    None
}

fn tip(text: String) -> Div {
    div().max_w(px(174.)).child(text)
}

fn identity(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let (status, icon, tint, reason) = match outdated_reason(g) {
        Some(reason) => ("Outdated", Icon::Warning, t.chart[4], reason),
        None => (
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
                .child(Icon::Layers.render(16., t.chart[3]))
                .child(
                    title("Payment form")
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(meta(format!("@{VERSION}"), t)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .pl(px(22.))
                .gap(px(4.))
                .child(meta("Screen", t).flex_1())
                .child(Tooltip::new("freshness-tip", indicator, tip(reason)).render(t, window, cx)),
        )
}

fn add_dependency(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let t = g.theme;
    let available = dependency_names()
        .filter(|&name| recorded_version(g, name).is_none())
        .collect::<Vec<_>>();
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
    let items = available.iter().enumerate().map(|(index, &name)| {
        MenuItem::new(index, name).icon(match name {
            "Design" => Icon::Folder,
            "Screen" => Icon::Tag,
            _ => Icon::Box,
        })
    });
    DropdownMenu::new("available-dependencies", trigger, items)
        .size(DropdownMenuSize::Small)
        .placement(Placement {
            align: OverlayAlign::End,
            ..Placement::new(OverlaySide::Bottom)
        })
        .on_select(cx.listener(move |g, index: &usize, _, cx| {
            let name = available[*index];
            g.story.set(name, 1);
            g.story.set("Depends on", 1);
            g.story.log(format!("Added {name}"));
            cx.notify();
        }))
        .render(t, window, cx)
}

fn relation(
    g: &Gallery,
    (name, version): (&'static str, &'static str),
    dependency: bool,
    window: &mut Window,
    cx: &mut Context<Gallery>,
) -> Stateful<Div> {
    let t = g.theme;
    let stale = name == "Checkout" && version != CHECKOUT;
    let (icon, tint, detail) = match name {
        "Design" => (
            Icon::Folder,
            t.muted_foreground,
            format!("Parent · Design@{version}"),
        ),
        "Screen" => (
            Icon::Tag,
            t.chart[3],
            format!("Type definition · Screen@{version}"),
        ),
        "Receipt" => (
            Icon::Layers,
            t.chart[3],
            format!("Receipt uses Payment form@{VERSION}"),
        ),
        _ => (
            Icon::Box,
            t.chart[2],
            format!("Uses @{version} · Current @{}", current_version(name)),
        ),
    };
    let selected = *g.story.state::<Option<&'static str>>(cx).read(cx);
    let trigger = row(name, name, selected == Some(name), t)
        .debug_selector(move || format!("relation-{name}"))
        .aria_description(detail.clone())
        .w_full()
        .h(px(22.))
        .pl(px(CHILD_PADDING))
        .child(icon.render(15., tint))
        .child(title(name))
        .when(stale, |s| s.child(Icon::Warning.render(14., t.chart[4])))
        .child(meta(format!("@{version}"), t).flex_none())
        .on_click(cx.listener(move |g, _, _, cx| {
            g.story
                .state::<Option<&'static str>>(cx)
                .update(cx, |selection, _| *selection = Some(name));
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
            g.story.set(name, 2);
            g.story
                .state::<Option<&'static str>>(cx)
                .update(cx, |selection, _| {
                    if *selection == Some(name) {
                        *selection = None;
                    }
                });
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

fn autonomy(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Div {
    let t = g.theme;
    let selected = g.story.value("autonomy");
    let trigger = row("policy", "Agent autonomy", false, t)
        .flex_shrink_1()
        .aria_value(POLICIES[selected])
        .debug_selector(|| "agent-autonomy".into())
        .gap(px(4.))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .child(POLICIES[selected]),
        )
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
        .on_select(cx.listener(|g, index: &usize, _, cx| {
            g.story.set("autonomy", *index);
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

fn details(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let mut body = stack().gap(px(8.)).child(autonomy(g, window, cx));
    for (label, items) in [
        ("Depends on", depends_on(g)),
        ("Used by", vec![("Receipt", "a35f")]),
    ] {
        let dependencies = label == "Depends on";
        let expanded = g.story.value_or(label, 1) != 0;
        let heading = group_heading(g, label, "", expanded, cx).flex_1();
        let header = div()
            .flex()
            .items_center()
            .child(heading)
            .when(dependencies, |s| s.child(add_dependency(g, window, cx)));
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
                    .children(
                        items
                            .into_iter()
                            .map(|item| relation(g, item, dependencies, window, cx)),
                    )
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

fn render(g: &Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = g.theme;
    let panel = div()
        .id("right-sidebar")
        .role(Role::Complementary)
        .aria_label("Payment form")
        .debug_selector(|| "sidebar-navigation".into())
        .size_full()
        .flex()
        .flex_col()
        .bg(t.sidebar)
        .text_color(t.foreground)
        .text_size(px(13.))
        .line_height(px(18.))
        .child(identity(g, window, cx))
        .child(details(g, window, cx));
    div()
        .size_full()
        .debug_selector(|| "sidebar-Right sidebar".into())
        .child(panel)
        .into_any_element()
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::{catalog::StoryState, stories::left_sidebar::click, tests::focus_story};
    use gpui::{Modifiers, MouseButton, TestAppContext, size};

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
            assert_eq!(
                *g.story.state::<Option<&'static str>>(cx).read(cx),
                Some("Checkout")
            );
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
        gallery.update(cx, |g, cx| {
            assert!(g.story.state::<Option<&'static str>>(cx).read(cx).is_none())
        });
        click(cx, "group-Depends on");
        click(cx, "add-dependency");
        click(cx, "menu-0-row-1");
        assert!(cx.debug_bounds("relation-Checkout").is_some());
        gallery.read_with(cx, |g, _| {
            assert_eq!(recorded_version(g, "Checkout"), Some(CHECKOUT));
            assert!(outdated_reason(g).is_some());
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
        gallery.read_with(cx, |g, _| assert!(depends_on(g).is_empty()));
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
        assert_eq!(gallery.read_with(cx, |g, _| g.story.value("autonomy")), 2);
        assert_eq!(
            cx.debug_bounds("agent-autonomy").unwrap().right(),
            trigger.right()
        );
        click(cx, "agent-autonomy");
        click(cx, "menu-0-row-0");
        assert_eq!(gallery.read_with(cx, |g, _| g.story.value("autonomy")), 0);
    }
}
