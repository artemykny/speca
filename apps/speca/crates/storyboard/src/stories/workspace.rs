use crate::Gallery;
use components::{Badge, Button, Icon, Theme};
use gpui::{AnyElement, Context, Div, FontWeight, Role, Stateful, Window, div, prelude::*, px};

struct Document {
    group: &'static str,
    title: &'static str,
    kind: &'static str,
    version: &'static str,
    brief: &'static str,
    content: &'static str,
    related: usize,
}

static DOCUMENTS: [Document; 4] = [
    Document {
        group: "Screens",
        title: "Weekly schedule",
        kind: "Screen",
        version: "v9",
        brief: "Help members find their next shift at a glance.",
        content: "Open the current week with today in view. Keep the date range and team time zone visible as members scroll.",
        related: 2,
    },
    Document {
        group: "Screens",
        title: "Welcome checklist",
        kind: "Screen",
        version: "v5",
        brief: "Help new members see which setup steps remain.",
        content: "Open the first unfinished step. Keep completed steps visible so members can review their answers.",
        related: 3,
    },
    Document {
        group: "Product",
        title: "Time zones",
        kind: "Specification",
        version: "v3",
        brief: "Keep shift dates consistent across locations.",
        content: "Show shifts in the team’s time zone. Place overnight shifts on the day they start and display both dates.",
        related: 0,
    },
    Document {
        group: "Product",
        title: "Setup requirements",
        kind: "Specification",
        version: "v4",
        brief: "Collect the information a manager needs to assign shifts.",
        content: "Ask members to confirm their name, choose a time zone and set their availability. Save each step as they go.",
        related: 1,
    },
];

fn open(gallery: &mut Gallery, index: usize, cx: &mut Context<Gallery>) {
    let doc = &DOCUMENTS[index];
    gallery.story.set("document", index);
    gallery.story.set(doc.group, 0);
    cx.notify();
}

#[track_caller]
fn row() -> Div {
    div().flex().items_center().gap(px(7.)).flex_none()
}

#[track_caller]
fn action(id: &'static str, label: &'static str, t: Theme) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer()
        .rounded(px(5.))
        .h(px(29.))
        .px(px(6.))
        .hover(|s| s.bg(t.secondary))
        .focus_visible(|s| s.bg(t.primary.opacity(0.22)).text_color(t.primary))
}

fn sidebar(gallery: &Gallery, cx: &mut Context<Gallery>) -> Stateful<Div> {
    let t = gallery.theme;
    let mut tree = div()
        .id("workspace-tree")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .p(px(8.));
    for group in ["Product", "Screens"] {
        let folded = gallery.story.value(group) != 0;
        let caret = if folded {
            Icon::ChevronRight
        } else {
            Icon::ChevronDown
        };
        tree = tree.child(
            action(group, group, t)
                .aria_expanded(!folded)
                .font_weight(FontWeight::MEDIUM)
                .child(caret.render(12., t.muted_foreground))
                .child(Icon::Folder.render(15., t.muted_foreground))
                .child(group)
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.story.set(group, usize::from(!folded));
                    cx.notify();
                })),
        );
        if folded {
            continue;
        }
        for (index, doc) in DOCUMENTS
            .iter()
            .enumerate()
            .filter(|(_, d)| d.group == group)
        {
            let active = gallery.story.value("document") == index;
            tree = tree.child(
                action(doc.title, doc.title, t)
                    .pl(px(25.))
                    .when(active, |s| s.bg(t.accent).text_color(t.primary))
                    .child(Icon::File.render(
                        14.,
                        if active {
                            t.primary
                        } else {
                            t.muted_foreground
                        },
                    ))
                    .child(
                        div()
                            .debug_selector(move || doc.title.to_owned())
                            .truncate()
                            .child(doc.title),
                    )
                    .on_click(cx.listener(move |gallery, _, _, cx| open(gallery, index, cx))),
            );
        }
    }
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(208.))
        .id("sidebar")
        .bg(t.sidebar)
        .border_r_1()
        .border_color(t.border)
        .child(
            row()
                .px(px(15.))
                .h(px(42.))
                .border_b_1()
                .border_color(t.border)
                .font_weight(FontWeight::SEMIBOLD)
                .child(Icon::Layers.render(16., t.primary))
                .child("Shiftbook"),
        )
        .child(tree)
        .child(
            row()
                .px(px(15.))
                .h(px(32.))
                .border_t_1()
                .border_color(t.border)
                .text_color(t.muted_foreground)
                .child(Icon::Branch.render(14., t.muted_foreground))
                .child("main"),
        )
}

pub(super) fn render(gallery: &Gallery, _: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;
    let workspace = div()
        .size_full()
        .flex()
        .bg(t.background)
        .text_color(t.foreground)
        .text_size(px(13.))
        .line_height(px(19.));
    if gallery.story.case == 1 && gallery.story.value("loaded") == 0 {
        return workspace
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(12.))
            .child(Icon::Folder.render(32., t.muted_foreground))
            .child(
                div()
                    .text_size(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("No entities yet"),
            )
            .child(
                Button::new("load-sample", "Load sample project")
                    .on_click(cx.listener(|gallery, _, _, cx| {
                        gallery.story.set("loaded", 1);
                        cx.notify();
                    }))
                    .render(t),
            )
            .into_any_element();
    }

    let doc = &DOCUMENTS[gallery.story.value("document")];
    let related = &DOCUMENTS[doc.related];
    let relation = if doc.kind == "Screen" {
        "Depends on"
    } else {
        "Used by"
    };
    let heading = |label: &'static str| {
        div()
            .id(label)
            .font_weight(FontWeight::SEMIBOLD)
            .child(label)
    };
    let inspector = div()
        .id("workspace-detail")
        .flex_1()
        .min_w_0()
        .overflow_y_scroll()
        .p(px(24.))
        .child(
            div()
                .max_w(px(560.))
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    row()
                        .text_color(t.muted_foreground)
                        .child(doc.kind)
                        .child(doc.version)
                        .child(Badge::new("Fresh").render(t)),
                )
                .child(
                    heading(doc.title)
                        .text_size(px(23.))
                        .line_height(px(32.))
                        .mb(px(9.)),
                )
                .child(heading("Brief"))
                .child(
                    div()
                        .text_color(t.muted_foreground)
                        .id("brief")
                        .mb(px(8.))
                        .child(doc.brief),
                )
                .child(heading("Content"))
                .child(div().id("content").mb(px(10.)).child(doc.content))
                .child(
                    heading(relation)
                        .border_t_1()
                        .border_color(t.border)
                        .pt(px(12.)),
                )
                .child(
                    action("related-document", related.title, t)
                        .text_color(t.primary)
                        .child(Icon::File.render(14., t.primary))
                        .child(related.title)
                        .child(div().text_color(t.muted_foreground).child(related.version))
                        .child(Icon::ArrowRight.render(13., t.primary))
                        .on_click(
                            cx.listener(move |gallery, _, _, cx| open(gallery, doc.related, cx)),
                        ),
                ),
        );
    workspace
        .child(sidebar(gallery, cx))
        .child(inspector)
        .into_any_element()
}
