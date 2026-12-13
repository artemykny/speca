use embedded_gpui::root;
use gpui::{
    App, Bounds, Context, FontWeight, MouseButton, PathBuilder, Pixels, Point, TextAlign, TextRun,
    Window, canvas, div, font, point, prelude::*, px, rgb,
};
use protocol::{Finish, Host, HostCaller as _, Plate};
use std::f32::consts::TAU;

const PAPER: u32 = 0xf3f6fb;
const INK: u32 = 0x263855;
const BLUE: u32 = 0x2858c6;

pub struct Drawing {
    pub plate: Plate,
    top: bool,
}

impl Drawing {
    pub fn new(plate: Plate) -> Self {
        Self { plate, top: false }
    }

    fn control(
        &self,
        id: &'static str,
        label: &'static str,
        selected: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .cursor_pointer()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(if selected { 0xc1d4fd } else { 0xd7dfea }))
            .bg(rgb(if selected { 0xe4eeff } else { 0xffffff }))
            .text_color(rgb(if selected { BLUE } else { INK }))
            .hover(|style| style.bg(rgb(0xdbe8ff)))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .px(px(12.))
            .py(px(6.))
            .child(label)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| match id {
                    "top" | "iso" => {
                        this.top = id == "top";
                        cx.notify();
                    }
                    operation => {
                        root::<Host>().invoke(operation.to_string(), cx);
                    }
                }),
            )
    }
}

impl Render for Drawing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let plate = self.plate.clone();
        let top = self.top;
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(PAPER))
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .px(px(20.))
                    .pt(px(16.))
                    .child(self.control("iso", "3D view", !top, cx))
                    .child(self.control("top", "Top view", top, cx))
                    .child(div().flex_1())
                    .child(self.control("rotate", "Rotate 90°", false, cx)),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        render_plate(&plate, top, bounds, window, cx);
                    },
                )
                .w_full()
                .flex_1(),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(20.))
                    .pb(px(18.))
                    .child(self.control("toggle_bore", "Center bore", self.plate.bore, cx))
                    .child(self.control("toggle_mounts", "Mounting holes", self.plate.mounts, cx))
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(0x576b86))
                            .child("mm"),
                    ),
            )
    }
}

type P = Point<Pixels>;

fn path(window: &mut Window, points: &[P], color: u32, stroke: f32) {
    let mut builder = if stroke == 0. {
        PathBuilder::fill()
    } else {
        PathBuilder::stroke(px(stroke))
    };
    builder.move_to(points[0]);
    for &p in &points[1..] {
        builder.line_to(p);
    }
    if stroke == 0. {
        builder.close();
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(color));
    }
}

fn dimension(window: &mut Window, cx: &mut App, a: P, b: P, offset: P, value: u32) {
    let start = a + offset;
    let end = b + offset;
    let tick = point(px(3.), px(4.));
    for (p, q) in [(a, start), (b, end)] {
        path(window, &[p, q + offset * 0.16], 0x9caec6, 1.);
        path(window, &[q - tick, q + tick], INK, 1.4);
    }
    let label = value.to_string();
    let run = TextRun {
        len: label.len(),
        font: font(".SystemUIFont"),
        color: rgb(INK).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(label.into(), px(13.), &[run], None);
    let mid = (start + end) * 0.5;
    let length = f32::from(end.x - start.x).hypot(f32::from(end.y - start.y));
    let gap = (end - start) * ((f32::from(line.width) / 2. + 8.) / length.max(1.)).min(0.5);
    path(window, &[start, mid - gap], 0x617a9f, 1.);
    path(window, &[mid + gap, end], 0x617a9f, 1.);
    let origin = mid - point(line.width / 2., px(9.));
    let _ = line.paint(origin, px(18.), TextAlign::Left, None, window, cx);
}

// Project the same millimetre geometry into either an orthographic plan or
// an oblique drawing. The host only receives GPUI drawing commands.
fn render_plate(
    plate: &Plate,
    top: bool,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let size = bounds.size;
    let (w, h) = (f32::from(size.width), f32::from(size.height));
    if w < 140. || h < 120. {
        return;
    }
    let center = bounds.center();
    for x in -(w as i32 / 48)..=(w as i32 / 48) {
        let x = center.x + px(x as f32 * 24.);
        path(
            window,
            &[point(x, bounds.top()), point(x, bounds.bottom())],
            0xe6ecf5,
            0.7,
        );
    }
    for y in -(h as i32 / 48)..=(h as i32 / 48) {
        let y = center.y + px(y as f32 * 24.);
        path(
            window,
            &[point(bounds.left(), y), point(bounds.right(), y)],
            0xe6ecf5,
            0.7,
        );
    }

    let (a, b) = (plate.width as f32 / 2., plate.depth as f32 / 2.);
    let thickness = if top { 0. } else { plate.thickness as f32 };
    let (ux, uy, vx, vy) = if top {
        (1., 0., 0., 1.)
    } else {
        (0.84, -0.36, 0.62, 0.49)
    };
    let scale = ((w - 110.) / (2. * (a * ux + b * vx)))
        .min((h - 86.) / (2. * (b * vy - a * uy) + thickness))
        .min(4.5);
    let down = point(px(0.), px(thickness * scale));
    let origin = center - down * 0.5 + point(px(6.), px(5.));
    let project = |x: f32, y: f32| {
        origin + point(px((x * ux + y * vx) * scale), px((x * uy + y * vy) * scale))
    };
    let (face, front, side, dark, light) = match plate.finish {
        Finish::Cobalt => (0x4b80ed, 0x2859bb, 0x153e95, 0x12367e, 0xa2c8ff),
        Finish::Silver => (0xc1d2e5, 0x8cabc9, 0x6683a4, 0x486684, 0xf7fbff),
        Finish::Graphite => (0x52617a, 0x36435a, 0x222e43, 0x17233b, 0x9eadc5),
    };
    let (nw, ne, se, sw) = (
        project(-a, -b),
        project(a, -b),
        project(a, b),
        project(-a, b),
    );
    if !top {
        path(window, &[sw, se, se + down, sw + down], front, 0.);
        path(window, &[nw, sw, sw + down, nw + down], side, 0.);
        path(window, &[nw, nw + down, sw + down, se + down, se], dark, 1.);
        path(window, &[sw, sw + down], dark, 1.);
    }
    path(window, &[nw, ne, se, sw], face, 0.);
    path(window, &[nw, ne, se, sw, nw], dark, 1.);
    if !top {
        path(window, &[nw, sw, se], light, 1.4);
    }

    let mut holes = vec![];
    if plate.bore {
        holes.push((0., 0., 17.));
    }
    if plate.mounts {
        for x in [10. - a, a - 10.] {
            for y in [10. - b, b - 10.] {
                holes.push((x, y, 4.5));
            }
        }
    }
    for (x, y, radius) in holes {
        let rim: Vec<_> = (0..=64)
            .map(|i| {
                let t = i as f32 * TAU / 64.;
                project(x + radius * t.cos(), y + radius * t.sin())
            })
            .collect();
        path(window, &rim, dark, 0.);
        // Clip the visible opening to the overlap between the top and bottom ellipses.
        let mut opening = vec![];
        for p in &rim {
            let delta = *p - project(x, y);
            let d = f32::from(down.y);
            let det = (ux * vy - uy * vx) * scale;
            let inside = |shift: f32| {
                let (u, v) = (f32::from(delta.x), f32::from(delta.y) + shift);
                (u * vy - v * vx).hypot(v * ux - u * uy) <= det * radius + 0.001
            };
            if inside(-d) {
                opening.push(*p);
            }
            if d > 0. && inside(d) {
                opening.push(*p + down);
            }
        }
        if opening.len() >= 3 {
            path(window, &opening, PAPER, 0.);
        }
        path(window, &rim, if top { dark } else { light }, 1.25);
    }
    dimension(window, cx, nw, ne, point(px(0.), px(-27.)), plate.width);
    dimension(
        window,
        cx,
        nw + down,
        sw + down,
        point(px(-36.), px(0.)),
        plate.depth,
    );
}
