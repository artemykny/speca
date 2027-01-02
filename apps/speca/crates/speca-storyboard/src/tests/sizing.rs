use crate::{Gallery, stories::STORIES};
use gpui::{Size, px, size};

#[gpui::test]
fn startup_stage_sizes_match_rendered_cases(cx: &mut gpui::TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    for (width, height, scale, preview) in [
        (1160., 780., 2., Size::default()),
        (820., 600., 1., Size::default()),
        (901., 651., 1.25, Size::default()),
        (1160., 780., 2., size(Some(px(280.)), None)),
        (1160., 780., 2., size(Some(px(1.)), Some(px(1.)))),
    ] {
        cx.simulate_resize(size(px(width), px(height)));
        cx.simulate_scale_factor_change(scale);
        gallery.update(cx, |g, cx| {
            g.preview_size = preview;
            cx.notify();
        });
        cx.run_until_parked();
        let sizes = cx.update(|window, cx| gallery.read(cx).stage_sizes(window));
        let mut sizes = sizes.into_iter().map(|(_, size)| size);
        for story in STORIES {
            for case in 0..story.cases.len().max(1) {
                gallery.update(cx, |g, cx| {
                    g.story = crate::StoryState::new(story, case);
                    cx.notify();
                });
                cx.run_until_parked();
                let actual = gallery.read_with(cx, |g, _| g.stage_bounds().size);
                assert_eq!(
                    sizes.next(),
                    Some(actual),
                    "{} case {case} at {width}",
                    story.name
                );
            }
        }
        assert!(sizes.next().is_none());
    }
}
