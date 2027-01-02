use super::{Page, RootType, SetupEvent, SetupView, column, row};
use crate::models::{fields::Kind, inspector::Group};
use components::{
    Alert, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, Dialog, Icon, ScrollArea,
    Separator, UiText,
};
use gpui::{
    AnyElement, App, Div, FontWeight, Pixels, Role, ScrollHandle, Size, Stateful, Window, div,
    prelude::*, px, relative,
};

fn name_cell(name: &'static str) -> Div {
    div().w(relative(0.42)).flex_none().child(name)
}

pub struct RootTypeDetails<'a> {
    pub marketplace: &'a str,
    pub package: &'static str,
    pub root_type: &'a RootType,
    pub selected: bool,
    pub error: Option<&'static str>,
}

pub struct InstallError {
    pub package: &'static str,
    pub reason: &'static str,
}

impl SetupView {
    fn section(&self, title: &'static str, column_title: &'static str) -> Stateful<Div> {
        column()
            .id(title)
            .role(Role::Group)
            .aria_label(title)
            .gap_1()
            .child(
                row()
                    .pb_1()
                    .border_b_1()
                    .border_color(self.theme.border)
                    .child(name_cell(title).font_weight(FontWeight::SEMIBOLD))
                    .child(
                        div()
                            .meta_text()
                            .text_color(self.theme.muted_foreground)
                            .child(column_title),
                    ),
            )
    }

    fn detail_row(&self, name: &'static str, description: String, value: Div) -> Stateful<Div> {
        row()
            .items_start()
            .py(px(2.))
            .id(name)
            .role(Role::Group)
            .aria_label(description)
            .child(name_cell(name))
            .child(
                value
                    .min_w_0()
                    .flex_1()
                    .text_color(self.theme.muted_foreground),
            )
            .debug_selector(move || format!("detail-{name}"))
    }

    fn children_section(&self, kind: &RootType) -> Stateful<Div> {
        let t = self.theme;
        if kind.children.is_empty() {
            return row()
                .id("children")
                .role(Role::Group)
                .aria_label("Children, None")
                .child(name_cell("Children").font_weight(FontWeight::SEMIBOLD))
                .child(div().text_color(t.muted_foreground).child("None"));
        }
        self.section("Children", "Entity type")
            .children(kind.children.iter().map(|field| {
                let collection = !field.named;
                let entity_type = field.kind.unwrap_or("Any entity");
                let label = if collection {
                    "Collection"
                } else {
                    "Named child"
                };
                let value = row().flex_wrap().child(entity_type).when(collection, |r| {
                    r.child(
                        Badge::new("Collection")
                            .variant(BadgeVariant::Secondary)
                            .render(t)
                            .ml_auto(),
                    )
                });
                self.detail_row(
                    field.name,
                    format!("{label}, {}, {entity_type}", field.name),
                    value,
                )
            }))
    }

    pub(super) fn install_error(&self, error: InstallError, inline_retry: bool) -> Stateful<Div> {
        let mut alert = Alert::new(
            "installation-error",
            format!("Couldn’t install {}", error.package),
        )
        .variant(AlertVariant::Destructive)
        .icon(Icon::Warning)
        .description(error.reason);
        if inline_retry {
            alert = alert.action(self.use_button(None, ButtonSize::ExtraSmall));
        }
        alert
            .render(self.theme)
            .debug_selector(|| "install-failed".into())
    }

    fn use_button(&self, name: Option<&'static str>, size: ButtonSize) -> Stateful<Div> {
        let label = name.map_or_else(|| "Try again".to_owned(), |name| format!("Use {name}"));
        Button::new("use-type", label)
            .size(size)
            .on_click(self.on(|_| SetupEvent::UseType))
            .render(self.theme)
            .debug_selector(|| "use-type".into())
    }

    fn fields_section(&self, kind: &RootType, group: Group) -> Stateful<Div> {
        let t = self.theme;
        let mut section = self.section(group.label(), "Field type");
        for field in kind.fields.iter().filter(|field| field.group == group) {
            let name = field.name;
            let (description, value) = match field.kind {
                Kind::Choice(options) => (
                    format!("Select one of {}", options.join(", ")),
                    row()
                        .flex_wrap()
                        .gap_1()
                        .child("Select")
                        .children(options.iter().map(|&option| {
                            Badge::new(option)
                                .variant(BadgeVariant::Secondary)
                                .wrap(true)
                                .render(t)
                        })),
                ),
                Kind::Entity(name) => (name.to_owned(), div().child(name)),
                kind => {
                    let label = kind.label();
                    (label.clone(), div().child(label))
                }
            };
            section = section.child(self.detail_row(
                name,
                format!("{}, {name}, {description}", group.label()),
                value,
            ));
        }
        section
    }

    pub fn root_type_details(
        &self,
        data: RootTypeDetails<'_>,
        scroll: &ScrollHandle,
        bounds: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let t = self.theme;
        let kind = data.root_type;
        let rows = kind.fields.len() + kind.children.len().max(1);
        let height = (248. + rows as f32 * 27.).min(600.);
        let title = row()
            .flex_none()
            .pl_4()
            .pr(px(48.))
            .py_3()
            .child(
                div()
                    .heading_text()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(kind.name),
            )
            .child(
                div()
                    .meta_text()
                    .text_color(t.muted_foreground)
                    .truncate()
                    .child(format!("{} · {}", data.marketplace, data.package)),
            );
        let fields = column()
            .p_4()
            .gap_4()
            .children(
                [Group::Brief, Group::Content]
                    .into_iter()
                    .filter(|&group| kind.fields.iter().any(|field| field.group == group))
                    .map(|group| self.fields_section(kind, group)),
            )
            .child(self.children_section(kind));
        let focus = self.focus("type-fields", window, cx);
        let scroll = ScrollArea::new("type-fields", scroll)
            .child(fields)
            .render(t, window, cx)
            .track_focus(&focus)
            .min_h_0()
            .flex_1()
            .debug_selector(|| "type-fields".into());
        let actions = row()
            .justify_between()
            .child(self.navigate("back-to-types", "Back to types", Page::Marketplace))
            .when(!data.selected, |r| {
                r.child(self.use_button(
                    data.error.is_none().then_some(kind.name),
                    ButtonSize::Default,
                ))
            });
        let body = column()
            .size_full()
            .child(title)
            .child(Separator::new().render(t))
            .child(scroll)
            .child(Separator::new().render(t))
            .child(
                column()
                    .flex_none()
                    .px_4()
                    .py_3()
                    .gap_2()
                    .when_some(data.error, |body, reason| {
                        body.child(self.install_error(
                            InstallError {
                                package: data.package,
                                reason,
                            },
                            false,
                        ))
                    })
                    .child(actions),
            );
        let dialog = Dialog::new("type-details", kind.name)
            .body(body)
            .on_action(self.on(|_| SetupEvent::Show(Page::Marketplace)));
        self.popup(dialog, bounds, 480., height, window, cx)
    }
}
