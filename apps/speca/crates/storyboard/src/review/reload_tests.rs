use super::reload::Session;
use super::{Baseline, View};
use crate::{Section, tests::Gallery};
use gpui::px;

#[gpui::test]
fn nested_properties_follow_comparison_and_rebuild(cx: &mut gpui::TestAppContext) {
    use crate::{Catalog, Control, Project, Story, tests::Demo};
    use gpui::IntoElement;
    use serde_json::json;

    struct Cards;
    type Preview = crate::Gallery<Cards>;
    impl Catalog for Cards {
        type Icon = ();
        type Before = Preview;
        const PROJECT: Option<Project<'static>> = Demo::PROJECT;
        const STORIES: &'static [Story<Self>] = &[
            Story::component("Card", (), "", |_, _, _| gpui::Empty.into_any_element()).controls(&[
                Control::Text("Label", "Title"),
                Control::Number("Padding", 4, 0, 16),
                Control::Slot("Action", &["None", "Button"], &[&[], &[]]),
            ]),
            Story::component("Button", (), "", |_, _, _| gpui::Empty.into_any_element()).controls(
                &[
                    Control::Text("Label", "OK"),
                    Control::Toggle("Disabled", false),
                ],
            ),
        ];
    }

    let (gallery, window) = cx.add_window_view(Preview::new);
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.edit_property("Action", json!("Button"), cx);
            g.edit_property("Action/Button/Label", json!("Save"), cx);
            g.compare(window, cx);
            g.inspect(true, cx);
            g.before().unwrap().update(cx, |before, _| {
                assert_eq!(before.property("Action/Button/Label"), Some(json!("Save")));
                before.set_property("Action/Button/Label", json!("Save as"));
            });
            assert_eq!(
                g.inspected_property("Action/Button/Label", cx),
                Some(json!("Save as"))
            );
            g.before().unwrap().update(cx, |before, _| {
                before.set_property("Action", json!("None"));
            });
            assert!(
                !g.control_rows(cx)
                    .iter()
                    .any(|(key, _, _)| key.starts_with("Action/"))
            );
            g.edit_property("Action", json!("Button"), cx);
            assert!(
                g.control_rows(cx)
                    .iter()
                    .any(|(key, _, _)| key == "Action/Button/Label")
            );
            assert!(!g.story.set_property("Padding", json!("Other option")));
            g.edit_property("Action/Button/Label", json!("Save"), cx);
            g.edit_property("Action/Button/Disabled", json!(true), cx);
            g.edit_property("Padding", json!("12"), cx);
            let before = g.before().unwrap().read(cx);
            assert_eq!(before.property("Action/Button/Label"), Some(json!("Save")));
            assert_eq!(before.property("Action/Button/Disabled"), Some(json!(true)));
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Preview::new(window, cx);
        serde_json::from_str::<Session>(&saved)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    restored.read_with(cx, |g, cx| {
        for side in [g, g.before().unwrap().read(cx)] {
            assert_eq!(side.property("Label"), Some(json!("Title")));
            assert_eq!(side.number("Padding"), 12);
            assert_eq!(side.property("Action"), Some(json!("Button")));
            assert_eq!(side.property("Action/Button/Label"), Some(json!("Save")));
            assert_eq!(side.property("Action/Button/Disabled"), Some(json!(true)));
        }
    });
}

#[gpui::test]
fn rebuild_restores_the_preview_without_entering_comparison(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Button");
    let session = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.expanded = false;
            g.set_story(g.story.definition, 1, cx);
            g.preview_size.height = Some(px(300.));
            g.changed_only = true;
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        serde_json::from_str::<Session>(&session)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, _| {
        assert!(g.review.is_none());
        assert!(g.changed_only && g.show_sidebar && !g.expanded);
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.story.case, 1);
        assert_eq!(g.stage_bounds().size.height, px(300.));
    });
}

#[gpui::test]
fn rebuilt_comparison_restores_the_composition_and_case(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Panel");
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.set_story(g.story.definition, 1, cx);
            g.set_structure(true, cx);
            g.set_dark(true);
            g.preview_size = gpui::size(Some(px(900.)), Some(px(470.)));
            g.compare(window, cx);
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        serde_json::from_str::<Session>(&saved)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, _| {
        assert_eq!(g.story.definition.name, "Panel");
        assert!(g.structure && g.theme.dark);
        assert_eq!(g.story.case, 1);
        assert_eq!(g.stage_bounds().size, gpui::size(px(900.), px(470.)));
        assert!(g.review.as_ref().unwrap().view == View::Split);
    });
}

#[gpui::test]
fn rebuilt_screen_restores_its_preview_for_scanning(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = cx.add_window_view(Gallery::new);
    let session = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.select_section(Section::Screens, window, cx);
            Session::capture(g, window)
        })
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        session.restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        let reopened = restored.read(cx);
        assert_eq!(reopened.story.definition.section, Section::Screens);
        assert_eq!(reopened.story.definition.name, "Dashboard");
        assert!(reopened.review.is_none());
        assert!(
            reopened
                .stage_sizes(window)
                .iter()
                .all(|(_, size)| size.width > px(0.) && size.height > px(0.))
        );
    });
}

#[cfg(debug_assertions)]
#[cfg(debug_assertions)]
#[gpui::test]
fn rebuilt_comparison_preserves_scenario_history_across_retries(cx: &mut gpui::TestAppContext) {
    use crate::tests::{click, focus_story};

    let (gallery, window) = focus_story(cx, "Save a draft");
    window.run_until_parked();
    for action in ["Compare", "Save", "Failure", "Retry", "Success"] {
        click(window, action);
    }
    let saved = window.update(|window, cx| {
        serde_json::to_string(&Session::capture(gallery.read(cx), window)).unwrap()
    });
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        serde_json::from_str::<Session>(&saved)
            .unwrap()
            .restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, cx| {
        assert_eq!(g.story.definition.name, "Save a draft");
        assert_eq!(g.story.case, 2);
        assert_eq!(g.story.history, [0, 1, 3, 1]);
        let review = g.review.as_ref().unwrap();
        assert!(review.view == View::Split);
        assert_eq!(review.before.as_ref().unwrap().read(cx).story.case, 2);
    });
    click(cx, "scenario-back");
    click(cx, "scenario-back");
    restored.read_with(cx, |g, cx| {
        assert_eq!(g.story.case, 3);
        assert_eq!(g.story.history, [0, 1]);
        let review = g.review.as_ref().unwrap();
        assert_eq!(review.before.as_ref().unwrap().read(cx).story.case, 3);
    });
}

#[gpui::test]
fn reopened_comparison_restores_selection_and_controls(cx: &mut gpui::TestAppContext) {
    let (gallery, window) = crate::tests::focus_story(cx, "Button");
    let saved = window.update(|window, cx| {
        gallery.update(cx, |g, cx| {
            g.story.set("Size", 3);
            g.story.set("Disabled", 1);
            g.story.log("Clicked");
            g.set_dark(true);
            g.preview_size.width = Some(gpui::px(320.));
            g.grid = true;
            g.compare(window, cx);
            let review = g.review.as_mut().unwrap();
            review.view = View::Before;
            review.split = 0.3;
            serde_json::to_string(&Session::capture(g, window)).unwrap()
        })
    });
    let session: Session = serde_json::from_str(&saved).unwrap();
    let (restored, cx) = cx.add_window_view(|window, cx| {
        let mut g = Gallery::new(window, cx);
        session.restore(&mut g, window, cx);
        g
    });
    cx.run_until_parked();
    restored.read_with(cx, |g, cx| {
        assert!(g.theme.dark && g.grid && g.expanded);
        assert_eq!(g.preview_size, gpui::size(Some(gpui::px(320.)), None));
        assert_eq!(g.story.definition.name, "Button");
        assert_eq!(g.story.value("Size"), 3);
        assert!(g.story.enabled("Disabled"));
        assert!(g.story.actions.is_empty());
        let review = g.review.as_ref().unwrap();
        assert_eq!(review.split, 0.3);
        let before = g.inspected_before().unwrap().read(cx);
        assert_eq!(before.choice("Size"), Some("Large"));
        assert_eq!(before.toggle("Disabled"), Some(true));
    });
}
