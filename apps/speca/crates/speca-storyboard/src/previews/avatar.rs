use super::Host;
use components::{Avatar, AvatarGroup, AvatarSize, Icon};
use gpui::{AnyElement, Context, Window, prelude::*};

pub fn render<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();

    let size = [AvatarSize::Small, AvatarSize::Default, AvatarSize::Large][host.value("Size")];
    let mut group = ["AL", "BK", "CM"].map(|name| Avatar::new(name).size(size));
    if host.enabled("Badge") {
        group[2] = Avatar::new("CM").size(size).badge(Some(Icon::CheckRegular));
    }
    AvatarGroup::new(group)
        .overflow(2)
        .render(t)
        .into_any_element()
}
