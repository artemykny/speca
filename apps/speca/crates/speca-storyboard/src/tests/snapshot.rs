use crate::Gallery;
use gpui::{TestAppContext, px, size};

#[gpui::test]
#[ignore = "renders both catalogs and needs a GPU"]
fn startup_checks_both_catalogs(cx: &mut TestAppContext) {
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.simulate_resize(size(px(1160.), px(780.)));
    cx.simulate_scale_factor_change(2.);
    cx.run_until_parked();
    cx.update(|window, cx| gallery.update(cx, |g, cx| g.scan_changes(window, cx)));
    cx.run_until_parked();
    gallery.read_with(cx, |g, _| {
        assert!(!g.changes().scanning);
        assert_eq!(g.changes().error, None);
        eprintln!("Changed previews: {:?}", g.changes().previews);
        for name in &g.changes().previews {
            assert!(crate::stories::STORIES.iter().any(|s| s.name == name));
        }
    });
}
