use crate::{Story, previews::Host};
use components::{Avatar, AvatarGroup, AvatarSize, Icon};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Avatar",
    Icon::User,
    "Show a profile image or initials and group collaborators.",
    { size: AvatarSize::Default, badge: false },
    |host, _, _| {
        let mut group = ["AL", "BK", "CM"].map(|name| Avatar::new(name).size(size));
        if badge {
            group[2] = Avatar::new("CM").size(size).badge(Some(Icon::CheckRegular));
        }
        AvatarGroup::new(group).overflow(2).render(host.theme())
    },
)
.passive();
