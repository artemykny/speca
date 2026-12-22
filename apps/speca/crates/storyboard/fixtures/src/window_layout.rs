use app::{
    WorkspaceScreen,
    entities::file_name,
    views::window_layout::{LEFT, Navigation, Page, Pane, RIGHT, panel_icon, render_with},
};
use components::{Empty, Icon, Theme};
use gpui::{AnyElement, Context, SharedString, Window, container_query, prelude::*};

fn region(label: SharedString, icon: gpui::Svg, t: Theme) -> impl IntoElement {
    container_query(move |size, _, _| {
        Empty::new(label.clone())
            .compact(true)
            .media(icon)
            .description(format!(
                "{:.0} × {:.0}",
                f32::from(size.width),
                f32::from(size.height)
            ))
            .render(t)
            .size_full()
            .id(label.clone())
            .debug_selector(move || label.to_string())
    })
    .flex_1()
    .min_h_0()
    .min_w_0()
}

pub(crate) fn init(
    app: &mut WorkspaceScreen,
    sidebars_open: bool,
    cx: &mut Context<WorkspaceScreen>,
) {
    app.session().navigation.update(cx, |nav, _| {
        *nav = Navigation::new(crate::files::PRODUCT_ENTITIES)
    });
    app.set_expanded(LEFT, sidebars_open);
    app.set_expanded(RIGHT, sidebars_open);
}

pub(crate) fn render(
    _: &WorkspaceScreen,
    _: &mut Window,
    cx: &mut Context<WorkspaceScreen>,
) -> AnyElement {
    render_with(
        None,
        |g, pane, _, _| {
            let t = g.theme;
            match pane {
                Pane::Left { activity, .. } => region(
                    activity.name().into(),
                    activity.icon().render(24., t.muted_foreground),
                    t,
                ),
                Pane::Center(Page::Empty(label)) => {
                    region(label, Icon::FileText.render(24., t.muted_foreground), t)
                }
                Pane::Center(Page::Agent) => region(
                    "Agent".into(),
                    Icon::Chat.render(24., t.muted_foreground),
                    t,
                ),
                Pane::Center(Page::Plan(plan)) => region(
                    plan.name.into(),
                    Icon::Pencil.render(24., t.muted_foreground),
                    t,
                ),
                Pane::Center(Page::Entity(path)) => region(
                    file_name(path).into(),
                    Icon::FileText.render(24., t.muted_foreground),
                    t,
                ),
                Pane::Right(_) | Pane::PlanOutline(_) => {
                    region(RIGHT.into(), panel_icon(RIGHT, 24., t), t)
                }
            }
            .into_any_element()
        },
        None,
        cx,
    )
}
