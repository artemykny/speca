use super::{
    Host,
    entity_view::{self, PAYMENT, PAYMENT_FEATURE},
    placeholder,
};
use app::{
    entities::kind_icon,
    views::right_sidebar::{
        Autonomy, Entry, Inspector, Reference, References, Status, Version, section_view,
    },
};
use components::{Icon, MenuItem, Theme};
use gpui::{AnyElement, App, Context, Window, div, prelude::*, px};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Outdated,
    Fresh,
    Fields,
    Invalid,
    Review,
}

pub(super) const PAYMENT_VERSION: u32 = 0x8b16;
pub(super) const OUTDATED: &str = "Checkout changed from @c4e7 to @d982.";

fn entry(t: Theme, name: &'static str, kind: &'static str) -> Entry {
    Entry {
        name,
        label: name.into(),
        kind,
        icon: kind_icon(kind, t),
        external: false,
    }
}

fn reference(t: Theme, name: &'static str, kind: &'static str, version: Version) -> Reference {
    Reference {
        entity: entry(t, name, kind),
        version,
        field: None,
        unresolved: false,
    }
}

fn payment(t: Theme, state: State) -> Inspector {
    let checkout = |version| reference(t, PAYMENT_FEATURE, "Feature", version);
    let current = |name, kind, version| {
        reference(
            t,
            name,
            kind,
            Version::Recorded {
                recorded: version,
                current: version,
            },
        )
    };
    let (status, checkout) = match state {
        State::Fresh => (Status::Fresh, current(PAYMENT_FEATURE, "Feature", 0xd982)),
        State::Outdated => (
            Status::Outdated(OUTDATED.into()),
            checkout(Version::Recorded {
                recorded: 0xc4e7,
                current: 0xd982,
            }),
        ),
        State::Fields => (
            Status::Outdated("Checkout.Labels changed from @c4e7 to @f821.".into()),
            Reference {
                field: Some("Labels"),
                ..checkout(Version::Recorded {
                    recorded: 0xc4e7,
                    current: 0xf821,
                })
            },
        ),
        State::Invalid => (
            Status::Invalid("Checkout.Payment no longer exists.".into()),
            Reference {
                field: Some("Payment"),
                unresolved: true,
                ..current(PAYMENT_FEATURE, "Feature", 0xc4e7)
            },
        ),
        State::Review => (
            Status::Outdated(OUTDATED.into()),
            checkout(Version::Updated {
                old: 0xc4e7,
                new: 0xd982,
            }),
        ),
    };
    let receipt = if state == State::Fields {
        Reference {
            field: Some("Status"),
            ..current("Receipt", "Screen", 0x3672)
        }
    } else {
        current("Receipt", "Screen", PAYMENT_VERSION)
    };
    Inspector {
        entity: entry(t, PAYMENT, "Screen"),
        version: PAYMENT_VERSION,
        status,
        extension: None,
        autonomy: Some(Autonomy::default()),
        depends_on: References {
            rows: vec![
                current("Design", "Folder", 0x23a1),
                current("Screen", "Entity type", 0xe750),
                checkout,
            ],
            expanded: true,
        },
        used_by: References {
            rows: vec![
                current("Card selector", "Component", PAYMENT_VERSION),
                current("Billing address", "Component", PAYMENT_VERSION),
                current("Order total", "Component", PAYMENT_VERSION),
                current("Inline errors", "Design rule", PAYMENT_VERSION),
                current("Payment progress", "Design rule", PAYMENT_VERSION),
                receipt,
            ],
            expanded: true,
        },
        available: (state != State::Review)
            .then(|| vec![MenuItem::new(0, "Cart"), MenuItem::new(1, "Orders")]),
    }
}

pub fn render<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let state = [
        State::Outdated,
        State::Fresh,
        State::Fields,
        State::Invalid,
        State::Review,
    ][host.case()];
    let mut view = payment(t, state);
    if state == State::Review {
        view.depends_on.rows.extend([
            reference(t, "Cart", "Feature", Version::Added(0x3c12)),
            reference(t, "Orders", "Feature", Version::Removed(0x07bf)),
        ]);
    }
    view.extension = Some(if host.structure() {
        // Match the expanded brief at the inspector's normal width.
        placeholder("Entity extension", Icon::Layers, t)
            .h(px(161.))
            .into_any_element()
    } else {
        section_view("Brief", true, entity_view::payment_brief(t, window, cx), t).into_any_element()
    });
    div()
        .size_full()
        .debug_selector(|| "sidebar-Inspector".into())
        .child(
            view.render(t, window, cx)
                .debug_selector(|| "sidebar-navigation".into()),
        )
        .into_any_element()
}

pub fn inspector(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    payment(t, State::Outdated)
        .render(t, window, cx)
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dependency {
    Current,
    BriefChanged,
    FormApproved,
    ReceiptApproved,
}

pub fn inspect<H: Host>(
    host: &H,
    window: &mut Window,
    cx: &mut Context<H>,
    state: Dependency,
) -> AnyElement {
    use Dependency::*;
    let t = host.theme();
    let mut view = payment(t, State::Fresh);
    match state {
        Current => (),
        BriefChanged => {
            view.status = Status::Outdated("The brief has changed since the last refresh.".into())
        }
        FormApproved | ReceiptApproved => view.version += 1,
    }
    view.used_by.rows = vec![reference(
        t,
        "Receipt",
        "Screen",
        Version::Recorded {
            recorded: if state == ReceiptApproved {
                view.version
            } else {
                PAYMENT_VERSION
            },
            current: view.version,
        },
    )];
    view.render(t, window, cx)
        .debug_selector(|| "sidebar-Inspector".into())
        .into_any_element()
}

pub fn review_inspector(t: Theme, window: &mut Window, cx: &mut App) -> AnyElement {
    payment(t, State::Review)
        .render(t, window, cx)
        .into_any_element()
}
