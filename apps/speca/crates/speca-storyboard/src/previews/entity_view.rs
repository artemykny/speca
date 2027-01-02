use super::{Host, placeholder, review};
use app::{
    entities::{file_name, kind_icon},
    models::{
        fields::{Field, Kind},
        inspector::Group::{Brief, Content},
    },
    views::entity_view::{
        Child, ChildDialog, ChildName, Children, EntityHeader, EntityView, FieldRow,
        IncomingReference, field_group, page, refresh::ReviewPhase,
    },
    views::window_layout::TabBar,
};
use components::{Icon, Theme};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px};
use serde_json::{Value, json};

const BRIEF_HEIGHT: f32 = 93.;
pub(super) const PAYMENT_PATH: &str = "Design/Payment form";
pub(super) const PAYMENT: &str = "Payment form";
pub const PAYMENT_INTENT: &str =
    "Let shoppers check the final amount and pay by card without leaving checkout.";
pub(super) const GUEST_INTENT: &str = "Let guests pay by card without signing in. Email the receipt to the address entered at checkout.";
pub const PAYMENT_FEATURE: &str = "Checkout";
pub const PAYMENT_BODY: &str = "Show the **order total** alongside the saved card. \
    Let shoppers use a different card without replacing their default.

- Use the delivery address for billing by default.
- Keep the address if payment fails.
- Open the receipt after a successful payment.";
pub const PAYMENT_ACTION: &str = "Pay now";

const INTENT: Field = Field::new(Brief, "Intent", Kind::Markdown);
const FEATURE: Field = Field::new(Brief, "Feature", Kind::Entity("Feature"));
const BODY: Field = Field::new(Content, "Body", Kind::Markdown);
const ACTION: Field = Field::new(Content, "Primary action", Kind::Text).optional();
const STATUS: Field = Field::new(
    Content,
    "Status",
    Kind::Choice(&["Draft", "In review", "Approved"]),
);
const STEP: Field = Field::new(Content, "Step", Kind::Number);
const SIGN_IN: Field = Field::new(Content, "Requires sign-in", Kind::Boolean);

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let view = if host.structure() {
        let slot =
            |label, icon, height| placeholder(label, icon, t).h(px(height)).into_any_element();
        EntityView {
            header: slot("Entity header", Icon::Rows, 26.),
            brief: Some(slot("Brief", Icon::Info, BRIEF_HEIGHT)),
            content: Some(slot("Field group", Icon::Grid, 247.)),
            children: vec![slot("Children", Icon::Table, 160.)],
        }
    } else {
        document(true, t, window, cx)
    };
    view.render(PAYMENT_PATH, PAYMENT, 0., None, t)
        .into_any_element()
}

pub fn payment_form(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    document(false, t, window, cx)
        .render(PAYMENT_PATH, PAYMENT, 0., None, t)
        .into_any_element()
}

fn document(expanded: bool, t: Theme, window: &mut Window, cx: &mut App) -> EntityView {
    EntityView {
        children: vec![components(0, t), design_rules(t)],
        ..payment_document(
            expanded.then_some(PAYMENT_INTENT),
            ReviewPhase::Review,
            content(0, false, 2.into(), None, t, window, cx),
            t,
            window,
            cx,
        )
    }
}

fn payment_document(
    intent: Option<&'static str>,
    phase: ReviewPhase,
    fields: AnyElement,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> EntityView {
    EntityView {
        header: payment_header(intent.is_some())
            .render(PAYMENT, Some(0), Some(phase), t)
            .into_any_element(),
        brief: intent.map(|text| brief_fields(text, t, window, cx)),
        content: Some(fields),
        children: Vec::new(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edit {
    Open,
    Invalid,
    NumberDraft,
    NumberSaved,
    Brief,
    BriefDraft,
    BriefSaved,
    Pending,
    Accepted,
    Revised,
}

pub fn edit<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    state: Edit,
) -> AnyElement {
    use Edit::*;
    let t = host.theme();
    let step = match state {
        Invalid => "3a".into(),
        NumberDraft | NumberSaved => 3.into(),
        _ => 2.into(),
    };
    let intent = match state {
        Brief => Some(PAYMENT_INTENT),
        BriefDraft | BriefSaved | Pending | Accepted | Revised => Some(GUEST_INTENT),
        _ => None,
    };
    let (phase, action) = match state {
        Pending => (ReviewPhase::Review, None),
        Accepted => (ReviewPhase::Approved, Some(review::PROPOSED_ACTION)),
        Revised => (ReviewPhase::Approved, Some(review::REVISED_ACTION)),
        _ => (ReviewPhase::Ready, None),
    };
    let dirty = matches!(state, Invalid | NumberDraft | BriefDraft);
    let tabs = TabBar {
        entries: vec![(PAYMENT.into(), Icon::FileText, dirty)],
        selected: Some(0),
        ..Default::default()
    };
    let fields = content(0, false, step, action, t, window, cx);
    let document = payment_document(intent, phase, fields, t, window, cx).render(
        PAYMENT_PATH,
        PAYMENT,
        0.,
        None,
        t,
    );
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(tabs.render(t, window, cx))
        .child(div().flex_1().min_h_0().child(document))
        .into_any_element()
}

fn payment_header(expanded: bool) -> EntityHeader {
    EntityHeader {
        brief_expanded: Some(expanded),
        parent: Some("Design".into()),
        ..Default::default()
    }
}

pub fn header<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let header = if host.case() == 1 {
        EntityHeader {
            external_source: Some("Go standard library"),
            parent: Some("context".into()),
            ..Default::default()
        }
        .render("Context", None, None, t)
    } else {
        payment_header(false).render(PAYMENT, Some(0), Some(ReviewPhase::Ready), t)
    };
    page("header", header, t).into_any_element()
}

pub fn brief<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let disclosure = EntityHeader {
        brief_expanded: Some(true),
        ..Default::default()
    };
    let fields = if host.structure() {
        placeholder("Brief fields", Icon::Grid, t)
            .h(px(BRIEF_HEIGHT))
            .into_any_element()
    } else {
        brief_fields(PAYMENT_INTENT, t, window, cx)
    };
    EntityView {
        header: disclosure.render(PAYMENT, None, None, t).into_any_element(),
        brief: Some(fields),
        content: None,
        children: Vec::new(),
    }
    .render(PAYMENT_PATH, PAYMENT, 0., None, t)
    .into_any_element()
}

fn brief_fields(intent: &'static str, t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    field_group(
        Brief,
        [
            FieldRow::editor(INTENT, intent),
            FieldRow::editor(FEATURE, PAYMENT_FEATURE).references([
                "Cart",
                PAYMENT_FEATURE,
                "Orders",
            ]),
        ],
        t,
        window,
        cx,
    )
    .into_any_element()
}

pub fn payment_brief(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    field_group(
        Brief,
        [
            FieldRow::read_only(INTENT, PAYMENT_INTENT),
            FieldRow::read_only(FEATURE, PAYMENT_FEATURE),
        ],
        t,
        window,
        cx,
    )
    .into_any_element()
}

pub(super) fn payment_content(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    content(2, false, 2.into(), None, t, window, cx)
}

pub fn fields<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let step = if host.case() == 1 {
        "2a".into()
    } else {
        2.into()
    };
    page(
        "fields",
        content(host.case(), host.structure(), step, None, t, window, cx),
        t,
    )
    .into_any_element()
}

fn content(
    case: usize,
    structure: bool,
    step: Value,
    guest_action: Option<&'static str>,
    t: Theme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let row = |field: Field, value: Value, label, icon| {
        let row = if case == 2 {
            FieldRow::read_only(field, value)
        } else {
            FieldRow::editor(field, value)
        };
        if !structure {
            return row;
        }
        let height = match (field, case) {
            (BODY, 2) => 96.,
            (BODY, _) => 105.,
            _ => Theme::SMALL_CONTROL_HEIGHT,
        };
        let control = placeholder(label, if case == 2 { Icon::Eye } else { icon }, t);
        row.control(control.h(px(height)))
    };
    let status = if case == 1 {
        row(STATUS, "Published".into(), "Selection", Icon::ChevronDown)
            .error("“Published” is no longer available.")
    } else {
        row(STATUS, "In review".into(), "Selection", Icon::ChevronDown)
    };
    let valid = step.is_number();
    let mut step = row(STEP, step, "Number", Icon::Type);
    if !valid {
        step = step.error("Enter a valid number.");
    }
    let body = if guest_action.is_some() {
        review::PROPOSED_BODY
    } else {
        PAYMENT_BODY
    };
    field_group(
        Content,
        [
            row(BODY, body.into(), "Markdown", Icon::FileText),
            row(
                ACTION,
                guest_action.unwrap_or(PAYMENT_ACTION).into(),
                "Text",
                Icon::Type,
            ),
            status,
            step,
            row(
                SIGN_IN,
                guest_action.is_none().into(),
                "Checkbox",
                Icon::Checkbox,
            ),
        ],
        t,
        window,
        cx,
    )
    .into_any_element()
}

pub fn editor<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let row = match host.case() {
        1 => FieldRow::editor(ACTION, Value::Null),
        2 => FieldRow::editor(STATUS, "In review"),
        3 => FieldRow::editor(SIGN_IN, true),
        4 => FieldRow::editor(BODY, PAYMENT_BODY),
        5 => FieldRow::editor(
            Field::new(Content, "Acceptance criteria", Kind::Array(&Kind::Text)),
            json!([
                "Guests can pay without creating an account.",
                "Show the full shipping cost before payment."
            ]),
        ),
        6 => FieldRow::editor(
            Field::new(Content, "Labels", Kind::Map(&Kind::Text)).optional(),
            json!({"guest": "Continue as guest", "account": "Sign in"}),
        ),
        _ => FieldRow::editor(ACTION, PAYMENT_ACTION),
    };
    page("editor", field_group(Content, [row], t, window, cx), t).into_any_element()
}

pub fn children<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    page("children", components(host.case(), t), t).into_any_element()
}

fn child(
    path: &'static str,
    intent: &str,
    kind: &str,
    field: Field,
    value: &str,
    t: Theme,
) -> Child {
    Child {
        path,
        label: file_name(path).into(),
        icon: kind_icon(kind, t),
        brief: vec![(INTENT, Some(intent.into())), (field, Some(value.into()))],
    }
}

fn components(case: usize, t: Theme) -> AnyElement {
    let children = [
        (
            "Design/Payment form/Card selector",
            "Choose a saved card or add a new one.",
            "Checkout",
        ),
        (
            "Design/Payment form/Billing address",
            "Use the delivery address by default.",
            "Checkout",
        ),
        (
            "Design/Payment form/Order total",
            "Keep the final price visible before payment.",
            "Cart",
        ),
    ]
    .map(|(path, intent, feature)| child(path, intent, "Component", FEATURE, feature, t));
    let rows = if case == 2 { &[][..] } else { &children[..] };
    let creating = (case == 3)
        .then(|| ChildName::new("Component", kind_icon("Component", t), "Gift card", None, t));
    Children::new("Components", rows, case != 1, true, creating, t)
        .render(t)
        .into_any_element()
}

fn design_rules(t: Theme) -> AnyElement {
    let priority = Field::new(Brief, "Priority", Kind::Choice(&["Required", "Optional"]));
    let children = [
        (
            "Design/Payment form/Inline errors",
            "Show how to correct each invalid field.",
            "Required",
        ),
        (
            "Design/Payment form/Payment progress",
            "Show when payment is in progress.",
            "Optional",
        ),
    ]
    .map(|(path, intent, value)| child(path, intent, "Design rule", priority, value, t));
    Children::new("Design rules", &children, true, true, None, t)
        .render(t)
        .into_any_element()
}

fn reference(path: &'static str, kind: &str, description: &str, t: Theme) -> IncomingReference {
    IncomingReference {
        label: file_name(path).into(),
        path: path.into(),
        icon: kind_icon(kind, t),
        description: description.into(),
    }
}

pub fn move_child<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    ChildDialog::Move {
        label: "Guest checkout".into(),
        source: "Product/Checkout/Guest checkout".into(),
        destinations: vec![
            "Product/Cart  ·  Steps".into(),
            "Product/Orders  ·  Steps".into(),
        ],
        selected: Some(0),
        error: None,
        target: Some("Product/Cart/Guest checkout".into()),
        effect: Some("The new parent makes this child outdated.".into()),
        references: vec![reference(
            "Product/Orders",
            "Feature",
            "References Guest checkout.Body",
            t,
        )],
    }
    .inline(t, window, cx)
}

pub fn delete_child<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    ChildDialog::Delete {
        label: "Checkout".into(),
        paths: [
            "Product/Checkout",
            "Product/Checkout/Guest checkout",
            "Product/Checkout/Delivery options",
            "Product/Checkout/Payment rules",
            "Product/Checkout/Delivery area",
        ]
        .map(str::to_owned)
        .into(),
        keep: true,
        references: vec![
            reference("Product/Orders", "Feature", "References Checkout", t),
            reference(PAYMENT_PATH, "Screen", "Brief / Feature → Checkout", t),
        ],
    }
    .inline(t, window, cx)
}
