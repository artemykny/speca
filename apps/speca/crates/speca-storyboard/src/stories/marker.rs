use crate::{Story, previews::Host};
use components::{Icon, Marker, MarkerVariant};
use gpui::{prelude::*, px};
use storyboard::component;

pub(super) const STORY: Story = component!(
    "Marker",
    Icon::CheckCircle,
    "Mark a milestone or separate groups of messages.",
    {
        variant: MarkerVariant::Default,
        label: text("Review completed"),
        icon: true,
    },
    |host, window, _| {
        let mut marker = Marker::new(label).variant(variant);
        if icon {
            marker = marker.icon(Icon::CheckCircle);
        }
        marker.render(host.theme())
            .w(px(384.).min(window.viewport_size().width * 0.85))
            .max_w_full()
    },
    "Separator" => props(variant: MarkerVariant::Separator, label: text("New updates"), icon: false),
    "Border" => props(variant: MarkerVariant::Border, label: text("Today"), icon: false),
)
.passive();
