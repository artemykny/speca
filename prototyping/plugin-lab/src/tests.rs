use crate::{Document, Guest, Lab, Language, Slot};
use embedded_gpui::surface::{
    Geometry, Modifiers, MouseButton, MouseButtonEvent, MouseEvent, Point, ViewApiCaller as _,
};
use gpui::{AppContext as _, NoopTextSystem, TestAppContext};
use protocol::{Plate, PlatePluginCaller as _};
use std::sync::{Arc, Once};

fn build_guests() {
    static BUILD: Once = Once::new();
    BUILD.call_once(|| {
        let built = std::process::Command::new("./run")
            .arg("build")
            .status()
            .unwrap();
        assert!(built.success());
    });
}

async fn edit(cx: &TestAppContext, guest: &Guest, plate: &Plate, op: &str) -> Option<Plate> {
    cx.update(|cx| guest.api.edit(plate.clone(), op.to_owned(), cx))
        .await
        .expect("plugin call failed")
}

#[gpui::test]
async fn both_backends_work_before_mount_and_both_views_dispatch_input(cx: &mut TestAppContext) {
    build_guests();
    let text = Arc::new(NoopTextSystem::new());
    let rust = cx
        .update(|cx| Language::Rust.load(text.clone(), cx))
        .await
        .unwrap();
    let js = cx
        .update(|cx| Language::JavaScript.load(text, cx))
        .await
        .unwrap();
    let mut doc = Document::default();
    let original = doc.plate.clone();

    let wide = edit(cx, &js, &original, "wide").await.unwrap();
    assert_eq!((wide.width, wide.depth), (160, 90));
    let rotated = edit(cx, &rust, &wide, "rotate").await.unwrap();
    assert_eq!((rotated.width, rotated.depth), (90, 160));
    assert!(edit(cx, &rust, &rotated, "wide").await.is_none());
    let max = Plate {
        width: 180,
        ..original.clone()
    };
    assert!(edit(cx, &js, &max, "increase_width").await.is_none());

    for (guest, width, x, y, expected) in [
        (&rust, 700., 645., 32., "rotate"),
        (&js, 304., 242., 68., "increase_width"),
    ] {
        let mut events = cx.events(&guest.input);
        cx.update(|cx| guest.mount(doc.plate.clone(), cx))
            .await
            .unwrap();
        cx.run_until_parked();
        let view = guest
            .surface
            .read_with(cx, |s, _| s.view().cloned())
            .unwrap();
        cx.update(|cx| {
            view.resize(
                Geometry {
                    width,
                    height: 480.,
                    scale_factor: 1.,
                },
                cx,
            )
        });
        cx.run_until_parked();
        assert!(guest.surface.read_with(cx, |s, _| s.has_scene()));

        let click = MouseButtonEvent {
            button: MouseButton::Left,
            position: Point { x, y },
            modifiers: Modifiers::default(),
            click_count: 1,
        };
        cx.update(|cx| {
            view.mouse(MouseEvent::Down(click.clone()), cx);
            view.mouse(MouseEvent::Up(click), cx);
        });
        cx.run_until_parked();
        let op = events.try_recv().expect("view did not invoke the host");
        assert_eq!(op, expected);
        assert!(guest.info.operations.contains(&op));
        let next = edit(cx, guest, &doc.plate, &op).await.unwrap();
        doc.apply(next).unwrap();
    }
    assert_eq!(doc.plate.width, original.depth + 10);
    assert_eq!(doc.revision, 3);
    for guest in [&rust, &js] {
        cx.update(|cx| guest.api.changed(doc.plate.clone(), cx))
            .await
            .unwrap();
    }
}

#[gpui::test]
async fn queued_edits_compose_and_survive_component_reload(cx: &mut TestAppContext) {
    build_guests();
    let lab = cx.new(|cx| Lab::new(Arc::new(NoopTextSystem::new()), cx));
    cx.run_until_parked();
    lab.update(cx, |lab, cx| {
        assert!(lab.slots.iter().all(|slot| matches!(slot, Slot::Loaded(_))));
        lab.enqueue(1, "compact".into(), cx);
        lab.enqueue(0, "rotate".into(), cx);
        lab.enqueue(1, "increase_depth".into(), cx);
    });
    cx.run_until_parked();
    lab.update(cx, |lab, cx| {
        assert!(!lab.busy);
        assert_eq!(lab.doc.revision, 4);
        assert_eq!((lab.doc.plate.width, lab.doc.plate.depth), (70, 100));
        lab.reload(cx);
    });
    cx.run_until_parked();
    lab.update(cx, |lab, cx| {
        assert!(lab.slots.iter().all(|slot| matches!(slot, Slot::Loaded(_))));
        assert_eq!(lab.doc.revision, 4);
        lab.enqueue(1, "decrease_width".into(), cx);
    });
    cx.run_until_parked();
    lab.update(cx, |lab, _| {
        assert_eq!(lab.doc.revision, 4);
        assert!(lab.log[0].message.contains("rejected"));
        lab.doc.undo();
        assert_eq!((lab.doc.plate.width, lab.doc.plate.depth), (70, 90));
    });
}
