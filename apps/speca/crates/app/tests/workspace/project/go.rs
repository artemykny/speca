mod briefs;
mod external;
mod layers;
mod links;
mod regions;
mod results;
mod sidebar;
mod source;
mod structured;
mod syntax;
mod types;
mod view;

use app::{entities::file_name, models::inspector::Document};
use serde_json::{Value, json};
use std::sync::LazyLock;
pub(super) use types::TYPES;

type Name = &'static str;
pub(crate) const MODULE: Name = "Code/shop";
pub(crate) const CHECKOUT: Name = "Code/shop/internal/checkout";
pub(crate) const SERVICE: Name = "Code/shop/internal/checkout/service.go";
#[cfg(debug_assertions)]
pub(crate) const SERVICE_TEST: Name = "Code/shop/internal/checkout/service_test.go";
pub(crate) const GUEST_TEST: Name = "Code/shop/internal/checkout/service_test.go/TestGuestCheckout";
pub(crate) const RETRY: Name = "Code/shop/internal/checkout/retry.go";
pub(crate) const RETRY_SOURCE: Name = include_str!("go/proposals/retry.go");
pub(crate) const PLACE_ORDER: Name = "Code/shop/internal/checkout/service.go/Service.PlaceOrder";
#[cfg(debug_assertions)]
pub(crate) const CONTEXT: Name = "Go/context/context.go/Context";
#[cfg(debug_assertions)]
pub(crate) const RETRY_TEST: Name =
    "Code/shop/internal/checkout/service_test.go/TestRetryDoesNotChargeTwice";

struct Entry {
    path: String,
    kind: Name,
    values: Value,
    external_source: Option<Name>,
}

impl Entry {
    fn new(path: impl Into<String>, kind: Name, intent: &str, content: Value) -> Self {
        Self {
            path: path.into(),
            kind,
            values: json!({"Brief":{"Intent":intent},"Content":content}),
            external_source: None,
        }
    }

    fn key(&'static self) -> Name {
        match self.kind {
            "Entity type" | "Entity type package" => file_name(&self.path),
            _ => &self.path,
        }
    }

    fn collection(&self) -> Name {
        match self.kind {
            "Entity type" => "Types",
            "Go source file" => "Files",
            _ => types::SOURCE_CHILDREN
                .iter()
                .find(|c| c.kind == Some(self.kind))
                .map_or("Items", |c| c.name),
        }
    }
}

fn member_field(kind: Name) -> Option<Name> {
    match kind {
        "Go struct" => Some("Fields"),
        "Go interface" => Some("Methods"),
        _ => None,
    }
}

fn add_package(entries: &mut Vec<Entry>, dir: Name, intent: Name, files: &[(Name, Name, Name)]) {
    let path = format!("{MODULE}/{dir}");
    let name = files[0].2.split_whitespace().nth(1).unwrap();
    entries.push(Entry::new(
        &path,
        "Go package",
        intent,
        json!({"Name":name, "Documentation":intent}),
    ));
    for &(file, responsibility, source) in files {
        let path = format!("{path}/{file}");
        add_file(entries, &path, responsibility, source);
    }
}

fn add_file(entries: &mut Vec<Entry>, path: &str, responsibility: Name, source: Name) {
    let tree = syntax::parse(source);
    let declarations =
        syntax::declarations_in(source, path.ends_with("_test.go"), &tree).expect(path);
    entries.push(Entry::new(
        path,
        "Go source file",
        responsibility,
        json!({"Source":source, "Imports":syntax::import_values(source,&tree)}),
    ));
    for mut decl in declarations {
        if let Some(collection) = member_field(decl.kind)
            && let Some(fields) = decl.content[collection].as_array_mut()
        {
            for field in fields {
                let name = field["Name"].as_str().unwrap();
                field["Description"] = briefs::description(&format!("{}/{name}", decl.path)).into();
            }
        }
        let intent = decl
            .comment
            .clone()
            .map(|range| syntax::comment_text(source, range))
            .unwrap_or_else(|| briefs::intent(&decl));
        entries.push(Entry::new(
            format!("{path}/{}", decl.path),
            decl.kind,
            &intent,
            decl.content,
        ));
    }
}

macro_rules! package {
    ($entries:ident, $dir:literal, $intent:literal, $($file:literal => $responsibility:literal),+ $(,)?) => {
        add_package(&mut $entries, $dir, $intent, &[
            $(($file, $responsibility, include_str!(concat!("shop/", $dir, "/", $file)))),+
        ])
    };
}

// Own the parsed paths once. All workspaces borrow the same immutable identities.
static SHOP: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let manifest = include_str!("shop/go.mod");
    let mut dependencies = Vec::new();
    let mut block = false;
    for line in manifest.lines().map(str::trim) {
        match line {
            "require (" => block = true,
            ")" => block = false,
            "" => (),
            _ if block => dependencies.push(line),
            _ => dependencies.extend(line.strip_prefix("require ")),
        }
    }
    let mut entries = vec![
        Entry::new(
            "Code/",
            "Folder",
            "Implement the shopping journey.",
            Value::Null,
        ),
        Entry::new(
            MODULE,
            "Go module",
            "Build the shop and run its tests.",
            json!({
                "Module path":manifest.split_whitespace().nth(1).unwrap(),
                "Go version":manifest.split_whitespace().nth(3).unwrap(), "Dependencies":dependencies
            }),
        ),
        Entry::new("Code/shop/cmd/", "Folder", "Start the shop.", Value::Null),
    ];
    package!(
        entries,
        "cmd/shop",
        "Accept checkout requests over HTTP.",
        "main.go" => "Connect the shop services and start the HTTP server.",
        "handler.go" => "Turn checkout requests into orders and return the result as JSON.",
        "handler_test.go" => "Check the HTTP response and the receipt sent to the shopper."
    );
    entries.push(Entry::new(
        "Code/shop/internal/",
        "Folder",
        "Keep shop behavior private to the module.",
        Value::Null,
    ));
    package!(
        entries,
        "internal/cart",
        "Combine products and calculate the cart total.",
        "cart.go" => "Merge items with the same SKU and calculate the cart total.",
        "item.go" => "Calculate the subtotal for one product and quantity.",
        "cart_test.go" => "Verify that combining identical products preserves their total."
    );
    package!(
        entries,
        "internal/checkout",
        "Validate guest orders and collect payment once.",
        "service.go" => "Place and cancel orders, store payment status and send receipts.",
        "payment.go" => "Define the payment and notification interfaces and retry timed-out charges.",
        "validation.go" => "Check the order ID, cart total and receipt address before payment.",
        "service_test.go" => "Test guest checkout, declined cards and retries. Benchmark order placement.",
        "validation_test.go" => "Exercise invalid email addresses with examples and fuzz tests."
    );
    // Reserve identities for the package proposal without exposing them in the original branch.
    add_file(
        &mut entries,
        RETRY,
        "Reject changes to a previously placed order.",
        RETRY_SOURCE,
    );
    package!(
        entries,
        "internal/orders",
        "Store orders and track their status.",
        "order.go" => "Keep the order ID, receipt address, total and payment status together.",
        "status.go" => "Define which payment and cancellation transitions are allowed.",
        "repository.go" => "Store orders in memory and look them up by ID.",
        "repository_test.go" => "Check that saving and retrieving an order preserves its details."
    );
    package!(
        entries,
        "internal/payment",
        "Simulate charges and refunds.",
        "gateway.go" => "Simulate one charge per order and reverse it on refund.",
        "errors.go" => "Distinguish declined payments from missing charges.",
        "gateway_test.go" => "Verify that a charge can only be refunded once."
    );
    package!(
        entries,
        "internal/notification",
        "Send one receipt for each purchase.",
        "email.go" => "Send receipt previews to the local outbox.",
        "receipt.go" => "Format the order number and paid amount for the receipt.",
        "receipt_test.go" => "Check that receipt amounts always have two decimal places."
    );
    entries.push(Entry::new(
        "Entity types/Go code",
        "Entity type package",
        "Browse, edit and test Go code.",
        Value::Null,
    ));
    entries.extend(TYPES.iter().map(|ty| {
        Entry::new(
            format!("Entity types/Go code/{}", ty.schema.name),
            "Entity type",
            "",
            Value::Null,
        )
    }));
    entries
});

fn all_entries() -> impl Iterator<Item = &'static Entry> {
    SHOP.iter().chain(external::LIBRARY.iter())
}

fn dependencies(entry: &'static Entry) -> Vec<Name> {
    let id = entry.key();
    let path = entry.path.trim_end_matches('/');
    let mut deps = vec![entry.kind];
    if let Some((parent, _)) = path.rsplit_once('/') {
        let key = SHOP
            .iter()
            .find(|other| other.path.trim_end_matches('/') == parent)
            .map_or_else(|| file_name(parent), Entry::key);
        deps.insert(0, key);
    } else {
        deps.insert(0, "brief.md");
    }
    let contents = &entry.values["Content"];
    if let Some(receiver) = contents["Receiver"].as_str() {
        let package = path.rsplitn(3, '/').nth(2).unwrap();
        let receiver = SHOP
            .iter()
            .find(|item| {
                item.path.rsplitn(3, '/').nth(2) == Some(package)
                    && matches!(item.kind, "Go struct" | "Go type")
                    && file_name(&item.path) == receiver
            })
            .expect("method receiver");
        deps.push(receiver.key());
    }
    // These are the relationships exercised by the shop's review scenarios.
    let symbol = id.split_once(".go/").map_or(id, |(_, symbol)| symbol);
    let uses: &[Name] = match symbol {
        "Code/shop/internal/cart" => &["Cart"],
        CHECKOUT => &["Checkout"],
        "Code/shop/internal/orders" => &["Orders"],
        "Code/shop/internal/payment" => &["Payment rules"],
        "Code/shop/internal/notification" => &["Order emails"],
        "main" => &["NewHandler"],
        "NewHandler" => &[
            "NewService",
            "NewRepository",
            "NewGateway",
            "email.go/Email",
        ],
        "Handler" => &["service.go/Service"],
        "Service" => &["OrderRepository", "PaymentGateway", "Notifier"],
        "Order" => &["order.go/ID", "status.go/Status"],
        "Request" => &["order.go/ID", "cart.go/Cart"],
        "PaymentID" => &["order.go/ID"],
        "Cart" => &["item.go/Item"],
        "PaymentGateway" => &["PaymentID"],
        "Notifier" => &["order.go/Order"],
        "OrderRepository" => &["order.go/ID", "order.go/Order"],
        "Service.PlaceOrder" => &[
            "Guest checkout",
            "Payment rules",
            "Request.Validate",
            "Service.processPayment",
            "Cart.Total",
            "OrderRepository",
            "Notifier",
        ],
        "Service.CancelOrder" => &["Refunds", "PaymentGateway", "Status.CanTransitionTo"],
        "Service.processPayment" => &[
            "PaymentGateway",
            "PaymentTimeout",
            "MaxPaymentAttempts",
            "ErrPaymentDeclined",
        ],
        "Request.Validate" => &["ValidateEmail", "Cart.Total"],
        "Request.checkRetry" => &["RetryConflict", "Cart.Total", "order.go/Order"],
        "RetryConflict" => &["order.go/ID"],
        "ValidateEmail" => &["ErrEmptyEmail", "ErrInvalidEmail", "MaxEmailLength"],
        "TestGuestCheckout"
        | "TestPaymentDeclined"
        | "TestRetryDoesNotChargeTwice"
        | "BenchmarkPlaceOrder"
        | "Handler.ServeHTTP" => &["Service.PlaceOrder"],
        "TestEmptyEmail" | "TestInvalidEmail" | "FuzzValidateEmail" | "ExampleValidateEmail" => {
            &["ValidateEmail"]
        }
        "Cart.Total" => &["Item.Subtotal", "Order total"],
        "TestCartTotal" => &["Cart.Total", "Cart.Add"],
        "TestSaveOrder" => &["Repository.Save", "Repository.FindByID"],
        "TestRefund" => &["Gateway.Refund"],
        "TestReceipt" | "Email.SendReceipt" => &["receipt.go/Receipt"],
        "TestCheckoutHandler" => &["Handler.ServeHTTP"],
        "NewService" => &[
            "service.go/Service",
            "OrderRepository",
            "PaymentGateway",
            "Notifier",
        ],
        "NewGateway" => &["Gateway"],
        "NewRepository" => &["Repository"],
        "Gateway" | "mockGateway" => &["PaymentGateway"],
        "Repository" => &["OrderRepository"],
        "Email" => &["Notifier"],
        "Pending" | "Paid" | "Cancelled" => &["status.go/Status"],
        _ => &[],
    };
    for &target in uses {
        let key = if super::DOCUMENTS.iter().any(|d| d.name == target) {
            target
        } else {
            SHOP.iter()
                .find(|item| {
                    item.path
                        .strip_suffix(target)
                        .is_some_and(|p| p.ends_with('/'))
                })
                .unwrap_or_else(|| panic!("missing reference to {target}"))
                .key()
        };
        deps.push(key);
    }
    deps
}

pub(super) fn entries(with_retry: bool) -> impl Iterator<Item = (Name, Document, &'static Value)> {
    static LINKS: LazyLock<Vec<Vec<Name>>> = LazyLock::new(|| {
        let references = links::imported_references();
        all_entries()
            .map(|entry| {
                let mut deps = if entry.external_source.is_some() {
                    Vec::new()
                } else {
                    dependencies(entry)
                };
                if let Some(targets) = references.get(entry.key()) {
                    deps.extend_from_slice(targets);
                }
                deps
            })
            .collect()
    });
    static RETRY_LINKS: LazyLock<Vec<Name>> = LazyLock::new(|| {
        let index = all_entries().position(|e| e.key() == PLACE_ORDER).unwrap();
        let mut deps = LINKS[index].clone();
        deps.push("Code/shop/internal/checkout/retry.go/Request.checkRetry");
        deps
    });
    all_entries()
        .enumerate()
        .filter(move |(_, entry)| {
            if with_retry {
                entry.key() != GUEST_TEST
            } else {
                source::file(entry.key()) != RETRY
            }
        })
        .map(move |(i, entry)| {
            let doc = Document {
                name: entry.key(),
                file: Some(source::file(entry.key())),
                kind: entry.kind,
                version: 0xb000 + i as u32,
                external_source: entry.external_source,
                child_field: entry.collection(),
                dependencies: if with_retry && entry.key() == PLACE_ORDER {
                    &RETRY_LINKS
                } else {
                    &LINKS[i]
                },
                ..Document::default()
            };
            (entry.path.as_str(), doc, &entry.values)
        })
}
