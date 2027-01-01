use super::{Child, Page, RootType, TypeId, WorkspaceSetup, column, row};
use crate::models::{fields::Kind, inspector::Group};
use components::{
    Alert, AlertVariant, Badge, BadgeVariant, Dialog, Icon, ScrollArea, Separator, UiText,
};
use gpui::{
    AnyElement, Context, Div, FontWeight, Pixels, Role, Size, Stateful, Window, div, prelude::*,
    px, relative,
};

fn name_cell(name: &'static str) -> Div {
    div().w(relative(0.42)).flex_none().child(name)
}

impl WorkspaceSetup {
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
            .children(kind.children.iter().map(|child| {
                let (field, collection) = match child {
                    Child::Named(field) => (field, false),
                    Child::Collection(field) => (field, true),
                };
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

    pub(super) fn install_error(
        &self,
        id: TypeId,
        reason: &'static str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let package = self.marketplaces[id.market].packages[id.package].name;
        let mut alert = Alert::new("installation-error", format!("Couldn’t install {package}"))
            .variant(AlertVariant::Destructive)
            .icon(Icon::Warning)
            .description(reason);
        if matches!(self.page, Page::Marketplace) {
            alert = alert.action(self.use_button(id, cx));
        }
        alert
            .render(self.theme)
            .debug_selector(|| "install-failed".into())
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

    pub(super) fn type_details(
        &self,
        id: TypeId,
        extent: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = self.theme;
        let market = &self.marketplaces[id.market];
        let package = &market.packages[id.package];
        let kind = &package.types[id.kind];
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
                    .child(format!("{} · {}", market.name, package.name)),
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
        let scroll = ScrollArea::new("type-fields", &self.field_list)
            .child(fields)
            .render(t, window, cx)
            .track_focus(&focus)
            .min_h_0()
            .flex_1()
            .debug_selector(|| "type-fields".into());
        let actions = row()
            .justify_between()
            .child(self.navigate("back-to-types", "Back to types", Page::Marketplace, cx))
            .when(self.selected != Some(id), |r| {
                r.child(self.use_button(id, cx))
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
                    .when_some(
                        self.error.filter(|(failed, _)| *failed == id),
                        |body, (_, reason)| body.child(self.install_error(id, reason, cx)),
                    )
                    .child(actions),
            );
        Dialog::new("type-details", kind.name)
            .body(body)
            .on_action(cx.listener(|s, _, _, cx| s.show(Page::Marketplace, cx)))
            .render_popup(extent, t, window, cx)
    }
}
