mod accordion;
mod alert;
mod alert_dialog;
mod aspect_ratio;
mod attachment;
mod avatar;
mod badge;
mod breadcrumb;
mod bubble;
mod button;
mod button_group;
mod calendar;
mod card;
mod carousel;
mod chart;
mod checkbox;
mod code_block;
mod collapsible;
mod combobox;
mod command;
mod context_menu;
mod dialog;
mod direction;
mod drawer;
mod dropdown_menu;
mod empty;
mod field;
mod hover_card;
mod input;
mod input_group;
mod input_otp;
mod item;
mod kbd;
mod label;
mod marker;
mod menubar;
mod message;
mod message_scroller;
mod native_select;
mod navigation_menu;
mod pagination;
mod popover;
mod progress;
mod prompt;
mod questionnaire;
mod radio_group;
mod resizable;
mod scroll_area;
mod select;
mod separator;
mod sheet;
mod skeleton;
mod slider;
mod spinner;
mod switch;
mod table;
mod tabs;
mod textarea;
mod toast;
mod toggle;
mod toggle_group;
mod tooltip;
mod trace;
mod tree;

pub use accordion::{Accordion, AccordionItem};
pub use alert::{Alert, AlertVariant};
pub use alert_dialog::AlertDialog;
pub use aspect_ratio::AspectRatio;
pub use attachment::{Attachment, AttachmentFile, AttachmentSize, AttachmentState, pick_files};
pub use avatar::{Avatar, AvatarGroup, AvatarSize};
pub use badge::{Badge, BadgeVariant};
pub use breadcrumb::Breadcrumb;
pub use bubble::{Bubble, BubbleReactions, BubbleVariant, MessageAlign};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use button_group::ButtonGroup;
pub use calendar::{Calendar, CalendarDate};
pub use card::{Card, CardSize};
pub use carousel::Carousel;
pub use chart::{Chart, ChartSeries};
pub use checkbox::Checkbox;
pub use code_block::{CodeBlock, CodeBlockVariant, CodeLineVariant};
pub use collapsible::Collapsible;
pub use combobox::{Combobox, ComboboxStyle};
pub use command::{Command, CommandStyle};
pub use context_menu::ContextMenu;
pub use dialog::{Dialog, DialogAction};
pub use direction::Direction;
pub use drawer::Drawer;
pub use dropdown_menu::{DropdownMenu, DropdownMenuSize, MenuItem};
pub use empty::Empty;
pub use field::{Field, FieldSet};
pub use hover_card::HoverCard;
pub use input::{Input, InputSize, TextInput, selection};
pub use input_group::InputGroup;
pub use input_otp::InputOtp;
pub use item::{Item, ItemGroup, ItemMedia, ItemSize, ItemVariant};
pub use kbd::Kbd;
pub use label::Label;
pub use marker::{Marker, MarkerVariant};
pub use menubar::Menubar;
pub use message::Message;
pub use message_scroller::{MessageScrollPosition, MessageScroller};
pub use native_select::{NativeSelect, NativeSelectStyle};
pub use navigation_menu::NavigationMenu;
pub use pagination::Pagination;
pub use popover::{OverlayAlign, OverlaySide, Placement, Popover, PopoverHandle};
pub use progress::Progress;
pub use prompt::{Prompt, PromptAction, PromptMenu};
pub use questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireItem, QuestionnaireShortcuts,
    QuestionnaireState,
};
pub use radio_group::RadioGroup;
pub use resizable::Resizable;
pub use scroll_area::ScrollArea;
pub use select::{Picker, Select, SelectOption, SelectStyle};
pub use separator::{Orientation, Separator};
pub use sheet::Sheet;
pub use skeleton::Skeleton;
pub use slider::{Slider, SliderValue};
pub use spinner::Spinner;
pub use switch::{Switch, SwitchSize};
pub use table::{Table, TableColumn, TableRow};
pub use tabs::{Tabs, TabsVariant};
pub use textarea::Textarea;
pub use toast::{Toast, ToastKind, ToastManager, Toaster};
pub use toggle::{Toggle, ToggleSize, ToggleVariant};
pub use toggle_group::ToggleGroup;
pub use tooltip::Tooltip;
pub use trace::{Trace, TraceLine, TraceStatus};
pub use tree::{Tree, TreeItem};

use gpui::{
    App, CursorStyle, Div, ElementId, Hsla, Role, Stateful, Window, canvas, div, outline,
    prelude::*, px, transparent_black,
};

use crate::Theme;

type Listener<T> = dyn Fn(&T, &mut Window, &mut App);

/// Keep the same tab stop for a control and its external label across renders.
pub fn control_focus(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        })
        .read(cx)
        .clone()
}

#[track_caller]
fn interactive(id: ElementId, role: Role, theme: Theme, disabled: bool) -> Stateful<Div> {
    let base = div().id(id).role(role).flex().items_center().flex_none();
    if disabled {
        return base.opacity(0.5).cursor(CursorStyle::OperationNotAllowed);
    }

    base.tab_index(0).cursor_pointer().focus_visible(|s| {
        s.border_color(theme.ring)
            .shadow(vec![theme.focus_ring(0.3)])
    })
}

// A compact row needs its keyboard focus ring inside the hit area, including
// when it touches the edge of a scroll container.
fn interactive_row(
    row: Stateful<Div>,
    label: gpui::SharedString,
    selected: bool,
    t: Theme,
) -> Stateful<Div> {
    row.role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .cursor_pointer()
        .min_w_0()
        .flex_none()
        .rounded(px(Theme::RADIUS_SM))
        .when_else(
            selected,
            |s| {
                s.aria_selected(true)
                    .bg(t.sidebar.blend(t.selection_fill()))
                    .text_color(t.selection_text())
            },
            |s| s.hover(|s| s.bg(t.secondary.opacity(0.75))),
        )
        .active(|s| s.bg(t.pressed_fill()))
        .focus_visible(|s| s.shadow(vec![t.focus_ring(1.).spread_radius(px(1.)).inset()]))
}

// These indicators have no text. Use their current color for the outline so
// GPUI can switch it with focus_visible without allocating a focus handle.
// A shadow would fill transparent areas and square off the outer corners.
fn indicator_outline(
    element: Stateful<Div>,
    theme: Theme,
    invalid: bool,
    radius: f32,
    border: f32,
) -> Stateful<Div> {
    let element = element.relative().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let color = window.text_style().color;
                if color.a > 0. {
                    window.paint_quad(
                        outline(bounds, color, Default::default())
                            .border_widths(px(3.))
                            .corner_radii(px(radius + 3.)),
                    );
                }
            },
        )
        .absolute()
        .inset(px(-3. - border)),
    );
    if invalid {
        return element
            .text_color(
                theme
                    .destructive
                    .opacity(if theme.dark { 0.4 } else { 0.2 }),
            )
            .border_color(theme.destructive.opacity(if theme.dark { 0.5 } else { 1. }))
            .focus_visible(|s| s);
    }
    element.text_color(transparent_black()).focus_visible(|s| {
        s.border_color(theme.ring)
            .text_color(theme.ring.opacity(0.3))
    })
}

fn destructive_fill(theme: Theme) -> Hsla {
    theme
        .destructive
        .opacity(if theme.dark { 0.2 } else { 0.1 })
}
