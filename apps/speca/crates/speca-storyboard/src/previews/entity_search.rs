use super::{
    Host,
    entity_view::{PAYMENT_ACTION, PAYMENT_FEATURE, PAYMENT_INTENT, PAYMENT_PATH},
    left_sidebar::BRANCH,
    placeholder,
    right_sidebar::{OUTDATED, PAYMENT_VERSION},
};
use app::{
    entities::{file_name, kind_icon},
    views::{
        Activity,
        entity_search::{SearchDialog, SearchPreview, SearchResult, SearchResults},
        left_sidebar,
    },
};
use components::{Icon, Theme};
use gpui::{AnyElement, Context, Window, container_query, prelude::*, px};

fn matches(t: Theme) -> SearchResults {
    let result = |path, parent: &str, kind, excerpt: Option<&str>| SearchResult {
        path,
        label: file_name(path).into(),
        parent: parent.into(),
        kind,
        icon: kind_icon(kind, t),
        external: false,
        excerpt: excerpt.map(str::to_owned),
    };
    SearchResults {
        query: "payment",
        filter: None,
        selected: 0,
        rows: vec![
            result(PAYMENT_PATH, "Design", "Screen", None),
            result(
                "Product/Checkout/Payment rules",
                "Product/Checkout",
                "Specification",
                None,
            ),
            result(
                "Design/Payment form/Payment progress",
                PAYMENT_PATH,
                "Design rule",
                None,
            ),
            result(
                "Design/Receipt",
                "Design",
                "Screen",
                Some("Show the payment method and amount."),
            ),
        ],
    }
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let results = if host.case() == 1 {
        SearchResults {
            query: "shipping fees",
            filter: Some("Screen"),
            rows: vec![],
            selected: 0,
        }
    } else {
        matches(t)
    };
    left_sidebar::navigation(Activity::Search, results.sidebar(BRANCH, t, window, cx), t)
}

pub fn dialog<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let structure = host.structure();
    container_query(move |bounds, window, cx| {
        let extent = SearchDialog::extent(bounds);
        let results = matches(t);
        let input = results.input(true, t, window, cx);
        let radius = px(Theme::RADIUS_XL);
        let preview = SearchDialog::split(extent).then(|| {
            if structure {
                return placeholder("Entity preview", Icon::FileText, t)
                    .size_full()
                    .rounded_br(radius)
                    .into_any_element();
            }
            SearchPreview {
                result: results.rows[results.selected].clone(),
                version: PAYMENT_VERSION,
                fields: vec![
                    ("Intent", PAYMENT_INTENT.into()),
                    ("Feature", PAYMENT_FEATURE.into()),
                    ("Primary action", PAYMENT_ACTION.into()),
                    ("Children", "Card selector, Billing address, Order total, Inline errors, Payment progress".into()),
                ],
                invalid: None,
                outdated: Some(OUTDATED.into()),
            }.render(results.query, t, window, cx)
        });
        let list = if structure {
            placeholder("Search results", Icon::Search, t)
                .size_full()
                .rounded_bl(radius)
                .when(preview.is_none(), |s| s.rounded_br(radius))
        } else {
            results.list(true, t, window, cx)
        };
        SearchDialog::new(input, list.into_any_element(), preview, t)
            .dialog(t, window, cx)
            .inline()
            .render_popup(extent, t, window, cx)
    }).into_any_element()
}
