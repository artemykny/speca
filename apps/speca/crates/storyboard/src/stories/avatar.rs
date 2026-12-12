use crate::{
    Gallery,
    catalog::{Control, Story},
};
use components::{Avatar, AvatarGroup, AvatarSize, Icon};
use gpui::{AnyElement, Context, Window, prelude::*};

pub(super) const STORY: Story = Story::component(
    "Avatar",
    Icon::User,
    "Show a profile image or initials and group collaborators.",
    render,
)
.controls(&[
    Control::Choice("Size", &["Small", "Default", "Large"], 1),
    Control::Toggle("Badge", false),
])
.passive();

fn render(gallery: &Gallery, _: &mut Window, _: &mut Context<Gallery>) -> AnyElement {
    let t = gallery.theme;

    let size =
        [AvatarSize::Small, AvatarSize::Default, AvatarSize::Large][gallery.story.value("Size")];
    let mut group = ["AL", "BK", "CM"].map(|name| Avatar::new(name).size(size));
    if gallery.story.enabled("Badge") {
        group[2] = Avatar::new("CM").size(size).badge(Some(Icon::CheckRegular));
    }
    AvatarGroup::new(group)
        .overflow(2)
        .render(t)
        .into_any_element()
}
