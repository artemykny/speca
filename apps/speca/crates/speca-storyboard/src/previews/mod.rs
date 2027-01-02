pub mod accordion;
pub mod agentic_chat;
pub mod alert;
pub mod alert_dialog;
pub mod aspect_ratio;
pub mod attachment;
pub mod avatar;
pub mod badge;
pub mod breadcrumb;
pub mod bubble;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod card;
pub mod carousel;
pub mod chart;
pub mod code_block;
pub mod collapsible;
pub mod combobox;
pub mod command;
pub mod context_menu;
pub mod dialog;
pub mod direction;
pub mod drawer;
pub mod dropdown_menu;
pub mod empty;
pub mod entity_search;
pub mod entity_types;
pub mod entity_view;
pub mod field;
pub mod foundations;
pub mod hover_card;
pub mod input;
pub mod input_group;
pub mod input_otp;
pub mod item;
pub mod kbd;
pub mod label;
pub mod left_sidebar;
pub mod marker;
pub mod menubar;
pub mod message;
pub mod message_scroller;
pub mod native_select;
pub mod navigation_menu;
pub mod pagination;
mod placeholder;
pub mod popover;
pub mod progress;
pub mod prompt;
pub mod questionnaire;
pub mod radio_group;
pub mod resizable;
pub mod review;
pub mod right_sidebar;
pub mod scroll_area;
pub mod select;
pub mod selection;
pub mod separator;
pub mod sheet;
pub mod skeleton;
pub mod slider;
pub mod source;
pub mod spinner;
pub mod table;
pub mod tabs;
pub mod textarea;
pub mod toast;
pub mod toggle;
pub mod toggle_group;
pub mod tooltip;
pub mod trace;
pub mod tree;
pub mod window_layout;
pub mod workspace;
pub mod workspace_setup;

pub use placeholder::placeholder;

pub trait Host: storyboard::Host {
    fn theme(&self) -> components::Theme {
        crate::design::theme(self.palette().dark)
    }
}

impl Host for crate::Gallery {}
