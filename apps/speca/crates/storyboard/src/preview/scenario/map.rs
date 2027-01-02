use crate::{Catalog, Choices, Gallery, Symbol};
use gpui::{
    Context, FontWeight, Hsla, PathBuilder, Pixels, Point, Role, ScrollHandle, Size, Window,
    canvas, container_query, div, point, prelude::*, px, size,
};

const WIDTH: Pixels = px(170.);
const HEIGHT: Pixels = px(36.);
const COLUMN: Pixels = px(196.);
const ROW: Pixels = px(92.);
const MARGIN: Pixels = px(16.);

struct Map {
    nodes: Vec<Point<Pixels>>,
    edges: Vec<Edge>,
    size: Size<Pixels>,
    node_width: Pixels,
}

struct Edge {
    from: usize,
    to: usize,
    label: &'static str,
    rail: Option<Pixels>,
}

impl Map {
    // When the sidebar and the step column are both open, wrap the node
    // names before resorting to horizontal scrolling.
    fn fit(&mut self, available: Size<Pixels>) -> f32 {
        const MIN_COMPRESSION: f32 = 0.69;
        let width_ratio = available.width / self.size.width;
        let height_ratio = available.height / self.size.height;
        // If the path needs scrolling anyway, keep room for two lines per step.
        let scale = if height_ratio < 0.68 {
            (width_ratio / MIN_COMPRESSION).clamp(0.85, 1.)
        } else {
            (width_ratio / MIN_COMPRESSION)
                .min(height_ratio)
                .clamp(0.68, 1.)
        };
        let compression = (width_ratio / scale).clamp(MIN_COMPRESSION, 1.);
        for node in &mut self.nodes {
            node.x *= compression;
        }
        for edge in &mut self.edges {
            if let Some(x) = &mut edge.rail {
                *x *= compression;
            }
        }
        self.size.width *= compression;
        self.node_width *= compression;
        scale
    }

    fn new(steps: &[Choices]) -> Self {
        // Put each step below its last forward predecessor. Edges returning
        // to an earlier step have no effect on row assignment.
        let mut depth = vec![0; steps.len()];
        for (i, choices) in steps.iter().enumerate() {
            for &(_, to) in *choices {
                if to > i {
                    depth[to] = depth[to].max(depth[i] + 1);
                }
            }
        }
        let mut rows = vec![Vec::new(); depth.iter().max().unwrap() + 1];
        for (i, &row) in depth.iter().enumerate() {
            rows[row].push(i);
        }
        let width = WIDTH + COLUMN * (rows.iter().map(Vec::len).max().unwrap() - 1) as f32;
        let mut nodes = vec![Point::default(); steps.len()];
        for (row, group) in rows.iter().enumerate() {
            for (col, &i) in group.iter().enumerate() {
                let x = width * 0.5 + COLUMN * (col as f32 - (group.len() - 1) as f32 * 0.5);
                nodes[i] = point(x, MARGIN + HEIGHT * 0.5 + ROW * row as f32);
            }
        }

        // Route retries and shortcuts around the outside. Non-overlapping
        // intervals can share a rail, as can retries of the same action.
        let mut edges = Vec::new();
        for (from, choices) in steps.iter().enumerate() {
            for &(label, to) in *choices {
                edges.push(Edge {
                    from,
                    to,
                    label,
                    rail: None,
                });
            }
        }
        edges.sort_by_key(|e| depth[e.to].abs_diff(depth[e.from]));
        let (mut left, mut right) = (px(0.), width);
        for i in 0..edges.len() {
            let (placed, rest) = edges.split_at_mut(i);
            let edge = &mut rest[0];
            let (a, b) = (depth[edge.from], depth[edge.to]);
            if b == a + 1 {
                continue;
            }
            let side = if b <= a && nodes[edge.from].x <= width * 0.5 {
                -1.
            } else {
                1.
            };
            let mut x = if side < 0. { -px(64.) } else { width + px(64.) };
            while placed.iter().any(|other| {
                let (c, d) = (depth[other.from], depth[other.to]);
                other.rail == Some(x)
                    && a.min(b) <= c.max(d)
                    && c.min(d) <= a.max(b)
                    && (other.to != edge.to || other.label != edge.label)
            }) {
                x += px(112.) * side;
            }
            edge.rail = Some(x);
            left = left.min(x - px(56.));
            right = right.max(x + px(56.));
        }
        let offset = MARGIN - left;
        for node in &mut nodes {
            node.x += offset;
        }
        for edge in &mut edges {
            if let Some(x) = &mut edge.rail {
                *x += offset;
            }
        }
        Self {
            nodes,
            edges,
            node_width: WIDTH,
            size: size(
                right - left + MARGIN * 2.,
                HEIGHT + ROW * (rows.len() - 1) as f32 + MARGIN * 2.,
            ),
        }
    }
}

impl Edge {
    fn caption(&self, nodes: &[Point<Pixels>]) -> Point<Pixels> {
        let (a, b) = (nodes[self.from], nodes[self.to]);
        match self.rail {
            Some(x) if a.y > b.y => point(x, b.y + ROW * 0.5),
            Some(x) => point(x, (a.y + b.y) * 0.5),
            None => point(b.x, b.y - HEIGHT * 0.5 - px(24.)),
        }
    }

    fn draw(&self, map: &Map, origin: Point<Pixels>, scale: f32, color: Hsla, window: &mut Window) {
        let (a, b) = (map.nodes[self.from], map.nodes[self.to]);
        let mut path = PathBuilder::stroke(px(1.5));
        let radius = px(7.);
        let (end, tip, wing) = if let Some(x) = self.rail {
            let sign = if x < a.x { -1. } else { 1. };
            let r = radius * sign;
            let dy = if a.y == b.y { px(12.) } else { px(0.) };
            let turn = if a.y < b.y { radius } else { -radius };
            let end = point(b.x + map.node_width * 0.5 * sign, b.y - dy);
            // Leave an interior step from below so its retry never runs through a sibling.
            let y = if map
                .nodes
                .iter()
                .any(|p| p.y == a.y && (p.x - a.x) * sign > px(0.))
            {
                let bottom = a.y + HEIGHT * 0.5;
                path.move_to(point(a.x, bottom));
                path.curve_to(point(a.x + r, bottom + radius), point(a.x, bottom + radius));
                bottom + radius
            } else {
                path.move_to(point(a.x + map.node_width * 0.5 * sign, a.y + dy));
                a.y + dy
            };
            path.line_to(point(x - r, y));
            path.curve_to(point(x, y + turn), point(x, y));
            path.line_to(point(x, end.y - turn));
            path.curve_to(point(x - r, end.y), point(x, end.y));
            (end, point(px(7.) * sign, px(0.)), point(px(0.), px(4.)))
        } else {
            let start = point(a.x, a.y + HEIGHT * 0.5);
            let end = point(b.x, b.y - HEIGHT * 0.5);
            path.move_to(start);
            if a.x != b.x {
                let r = if a.x < b.x { radius } else { -radius };
                let y = start.y + px(12.);
                path.line_to(point(a.x, y - radius));
                path.curve_to(point(a.x + r, y), point(a.x, y));
                path.line_to(point(b.x - r, y));
                path.curve_to(point(b.x, y + radius), point(b.x, y));
            }
            (end, point(px(0.), -px(7.)), point(px(4.), px(0.)))
        };
        path.line_to(end + tip * 0.5);
        let mut arrow = PathBuilder::fill();
        arrow.move_to(end);
        arrow.line_to(end + tip + wing);
        arrow.line_to(end + tip - wing);
        arrow.line_to(end);
        for mut part in [path, arrow] {
            part.scale(scale);
            part.translate(origin);
            if let Ok(path) = part.build() {
                window.paint_path(path, color);
            }
        }
    }
}

impl<C: Catalog> Gallery<C> {
    pub(in crate::preview) fn scenario_map(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let story = self.story.definition;
        let current = self.story.case;
        let mut map = Map::new(story.choices);
        let history = &self.story.history;
        let traveled = |edge: &Edge| {
            history
                .iter()
                .zip(history.iter().skip(1).chain([&current]))
                .any(|(&from, &to)| (from, to) == (edge.from, edge.to))
        };
        map.edges.sort_by_key(|e| (traveled(e), e.from == current));
        let colors = map
            .edges
            .iter()
            .map(|edge| {
                if traveled(edge) {
                    t.changed
                } else if edge.from == current {
                    t.primary
                } else {
                    t.muted_foreground
                }
            })
            .collect::<Vec<_>>();
        let key = ("scenario-map", self.story.state::<()>(cx).entity_id());
        let nodes = story
            .cases
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let selected = i == current;
                let visited = history.contains(&i);
                let color = if selected {
                    t.primary_foreground
                } else {
                    t.foreground
                };
                div()
                    .id(("step", i))
                    .role(Role::Button)
                    .aria_label(name)
                    .aria_selected(selected)
                    .tab_index(0)
                    .cursor_pointer()
                    .debug_selector(move || name.into())
                    .absolute()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(3.))
                    .font_weight(FontWeight::MEDIUM)
                    .border_1()
                    .border_color(if selected {
                        t.primary
                    } else if visited {
                        t.changed
                    } else {
                        t.border
                    })
                    .bg(if selected { t.primary } else { t.background })
                    .text_color(color)
                    .hover(|s| s.border_color(t.changed).shadow(vec![t.focus_ring(0.2)]))
                    .focus_visible(|s| s.shadow(vec![t.focus_ring(0.5)]))
                    .when(story.choices[i].is_empty(), |s| {
                        s.child(t.widgets.symbol(Symbol::Check, 12., color))
                    })
                    .child(div().min_w_0().text_center().child(name))
                    .on_click(cx.listener(move |g, _, _, cx| {
                        g.map_open = false;
                        g.step(Some(i), cx);
                    }))
            })
            .collect::<Vec<_>>();
        container_query(move |available, window, cx| {
            let scale = map.fit(available);
            let active = map.nodes[current] * scale;
            let scroll = window.use_keyed_state(key, cx, |_, _| {
                let handle = ScrollHandle::new();
                handle.set_offset(point(
                    (available.width * 0.5 - active.x).min(px(0.)),
                    (available.height * 0.5 - active.y).min(px(0.)),
                ));
                handle
            });
            let width = map.node_width * scale;
            let height = HEIGHT * scale;
            let size = size(map.size.width * scale, map.size.height * scale);
            let nodes = nodes
                .into_iter()
                .zip(&map.nodes)
                .map(|(button, &center)| {
                    let at = center * scale;
                    button
                        .left(at.x - width * 0.5)
                        .top(at.y - height * 0.5)
                        .w(width)
                        .h(height)
                        .rounded(px(9.) * scale)
                        .text_size(px(12. * scale.max(0.85)))
                        .line_height(px(16. * scale))
                })
                .collect::<Vec<_>>();
            let mut labels = Vec::new();
            for (i, (edge, &color)) in map.edges.iter().zip(&colors).enumerate() {
                // Converging choices share a caption. Keep the highlighted edge's color.
                if map.edges[i + 1..].iter().any(|other| {
                    edge.to == other.to && edge.rail == other.rail && edge.label == other.label
                }) {
                    continue;
                }
                let at = edge.caption(&map.nodes) * scale;
                let line = px(18. * scale.max(0.8));
                let label_width = width.max(px(92.));
                labels.push(
                    div()
                        .absolute()
                        .left(at.x - label_width * 0.5)
                        .top(at.y - line)
                        .w(label_width)
                        .h(line * 2.)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_center()
                        .text_color(color)
                        .text_size(px(11. * scale.max(0.9)))
                        .line_height(line)
                        .child(div().bg(t.sidebar).px_1().child(edge.label)),
                );
            }
            let arrows = canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    for (e, color) in map.edges.iter().zip(colors) {
                        let color = if color == t.muted_foreground {
                            color.opacity(0.58)
                        } else {
                            color
                        };
                        e.draw(&map, bounds.origin, scale, color, window);
                    }
                },
            )
            .absolute()
            .inset_0()
            .size_full();
            let diagram = div()
                .debug_selector(|| "scenario-diagram".into())
                .relative()
                .flex_none()
                .w(size.width)
                .h(size.height)
                .child(arrows)
                .children(labels)
                .children(nodes);
            div()
                .id("map-viewport")
                .debug_selector(|| "scenario-map".into())
                .size_full()
                .flex()
                .bg(t.sidebar)
                .overflow_scroll()
                .track_scroll(scroll.read(cx))
                .when(size.width <= available.width, |s| s.justify_center())
                .when(size.height <= available.height, |s| s.items_center())
                .child(diagram)
        })
        .flex_1()
        .min_h_0()
    }
}
