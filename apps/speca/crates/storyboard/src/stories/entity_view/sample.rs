use super::{
    Field,
    Group::{Brief, Content},
    Inspector,
    Kind::*,
};
use serde_json::{Value, json};

const INTENT: Field = Field::new(Brief, "Intent", Markdown);
const FEATURE_REF: Field = Field::new(Brief, "Feature", Entity("Feature"));
const BODY: Field = Field::new(Content, "Body", Markdown);
const COMPONENT: &[Field] = &[INTENT, FEATURE_REF, BODY];
const DESIGN_RULE: &[Field] = &[
    INTENT,
    Field::new(Brief, "Priority", Choice(&["Required", "Optional"])),
    BODY,
];
const SCREEN: &[Field] = &[
    INTENT,
    FEATURE_REF,
    BODY,
    Field::new(Content, "Primary action", Text).optional(),
    Field::new(
        Content,
        "Status",
        Choice(&["Draft", "In review", "Approved"]),
    ),
    Field::new(Content, "Step", Number),
    Field::new(Content, "Requires sign-in", Boolean),
];
const FEATURE: &[Field] = &[
    INTENT,
    Field::new(
        Brief,
        "Audience",
        Choice(&["All shoppers", "Guests", "Account holders"]),
    ),
    Field::new(Content, "Summary", Markdown),
    Field::new(Content, "Acceptance criteria", Array(&Text)),
    Field::new(Content, "Labels", Map(&Text)).optional(),
];

pub(super) struct ChildField {
    pub name: &'static str,
    pub kind: Option<&'static str>,
}

const fn collection(name: &'static str, kind: &'static str) -> ChildField {
    ChildField {
        name,
        kind: Some(kind),
    }
}

pub(super) fn child_fields(kind: &str) -> &'static [ChildField] {
    const SCREEN_CHILDREN: &[ChildField] = &[
        collection("Components", "Component"),
        collection("Design rules", "Design rule"),
    ];
    const FEATURE_CHILDREN: &[ChildField] = &[
        collection("Steps", "Specification"),
        collection("Rules", "Specification"),
    ];
    match kind {
        "Screen" => SCREEN_CHILDREN,
        "Feature" => FEATURE_CHILDREN,
        "Folder" | "Brief" => &[ChildField {
            name: "Items",
            kind: None,
        }],
        _ => &[],
    }
}

pub(super) fn schema(kind: &str) -> &'static [Field] {
    match kind {
        "Screen" => SCREEN,
        "Feature" => FEATURE,
        "Component" => COMPONENT,
        "Design rule" => DESIGN_RULE,
        "Specification" => &[INTENT, BODY],
        "Folder" | "Brief" => &[INTENT],
        "Entity type" => &[],
        _ => unreachable!("missing schema for {kind}"),
    }
}

pub(super) fn fields(name: &'static str, model: &Inspector) -> Vec<(Field, Option<Value>)> {
    let source = initial(name);
    schema(Inspector::kind(name))
        .iter()
        .map(|&field| {
            let changed = model.changed(name, field.group, field.name);
            let value = changed.or_else(|| source.get(field.group.label())?.get(field.name));
            (field, value.cloned())
        })
        .collect()
}

fn initial(name: &str) -> Value {
    match name {
        "Payment form" => json!({
            "Brief": {
                "Intent": "Let shoppers check the final amount and pay by card without leaving checkout.",
                "Feature": "Checkout"
            },
            "Content": {
                "Body": "Show the **order total** alongside the saved card. Let shoppers use a different card without replacing their default.\n\n- Use the delivery address for billing by default.\n- Keep the address if payment fails.\n- Open the receipt after a successful payment.",
                "Primary action": "Pay now", "Status": "In review", "Step": 2, "Requires sign-in": true
            }
        }),
        // This screen predates the new optional action and still has a retired status.
        "Cart drawer" => json!({
            "Brief": {
                "Intent": "Let shoppers review their cart without losing their place in the catalog.",
                "Feature": "Cart"
            },
            "Content": {
                "Body": "Show the image, price and quantity for each item. Keep the **subtotal** visible as the list scrolls.",
                "Status": "Published", "Step": 1, "Requires sign-in": false
            }
        }),
        "Receipt" => json!({
            "Brief": {"Intent": "Give shoppers a record of their purchase.", "Feature": "Orders"},
            "Content": {
                "Body": "Show the **order number**, amount paid and delivery estimate. Include the email address that received the confirmation and a link to track the order.",
                "Primary action": null, "Status": "Approved", "Step": 3, "Requires sign-in": false
            }
        }),
        "Cart" => json!({
            "Brief": {"Intent": "Keep a shopper’s choices together across visits.", "Audience": "All shoppers"},
            "Content": {
                "Summary": "Combine identical variants into one line. Update the subtotal and discounts after every change.",
                "Acceptance criteria": ["Quantities persist across visits.", "Removing the last item clears the subtotal."],
                "Labels": {"empty": "Your cart is empty", "continue": "Keep shopping"}
            }
        }),
        "Checkout" => json!({
            "Brief": {"Intent": "Let shoppers place an order with or without an account.", "Audience": "All shoppers"},
            "Content": {
                "Summary": "**Guests** enter an email for receipts and delivery updates. Returning shoppers can sign in to use their saved details.",
                "Acceptance criteria": ["Guests can pay without creating an account.", "Show the full shipping cost before payment."],
                "Labels": {"guest": "Continue as guest", "account": "Sign in"}
            }
        }),
        "Guest checkout" => specification(
            "Allow checkout without an account.",
            "Ask for an email address to send the receipt. Offer sign-in, and keep the current cart if the shopper continues as a guest.",
        ),
        "Delivery options" => specification(
            "Show shipping costs before requesting payment.",
            "List each delivery method with its price and estimated arrival date. Recalculate the total when the shopper changes methods.",
        ),
        "Payment rules" => specification(
            "Avoid charging shoppers twice.",
            "Disable the **Pay now** button while a charge is pending. Reuse the same payment attempt when retrying after a timeout.",
        ),
        "Delivery area" => specification(
            "Check that the store can deliver to the address.",
            "Check the postal code before showing delivery options. If the address is outside the delivery area, offer pickup or a change of address.",
        ),
        "Card selector" => json!({
            "Brief": {"Intent": "Choose a saved card or add a new one.", "Feature": "Checkout"},
            "Content": {"Body": "Show the card brand, last four digits and expiration date. Select the default card initially and keep **Add a card** at the end of the list."}
        }),
        "Billing address" => json!({
            "Brief": {"Intent": "Use the delivery address by default.", "Feature": "Checkout"},
            "Content": {"Body": "Start with **Same as delivery address** checked. Show the billing fields when the shopper clears it. Preserve any edits if they switch back."}
        }),
        "Order total" => json!({
            "Brief": {"Intent": "Keep the final price visible before payment.", "Feature": "Cart"},
            "Content": {"Body": "Show the subtotal, shipping, discounts and tax above the final amount. Update the total whenever the cart changes."}
        }),
        "Inline errors" => json!({
            "Brief": {"Intent": "Show how to correct each invalid field.", "Priority": "Required"},
            "Content": {"Body": "Place the error below the field and describe the correction in plain language. Move focus to the first invalid field on submit."}
        }),
        "Payment progress" => json!({
            "Brief": {"Intent": "Show when payment is in progress.", "Priority": "Optional"},
            "Content": {"Body": "Change the button label to **Processing payment…** while waiting for confirmation. Keep the order total visible."}
        }),
        "Orders" => json!({
            "Brief": {"Intent": "Keep past purchases available for tracking and returns.", "Audience": "Account holders"},
            "Content": {
                "Summary": "List purchases by date, newest first.",
                "Acceptance criteria": ["Show the total and delivery status."], "Labels": null
            }
        }),
        "Order emails" => json!({
            "Brief": {"Intent": "Send shoppers a copy of their receipt.", "Audience": "All shoppers"},
            "Content": {
                "Summary": "Send one confirmation after payment succeeds.",
                "Acceptance criteria": ["Include the order number and total.", "Link to tracking."],
                "Labels": {"subject": "Order confirmed"}
            }
        }),
        "Refunds" => json!({
            "Brief": {"Intent": "Tell shoppers when a refund is issued.", "Audience": "All shoppers"},
            "Content": {
                "Summary": "Include the order number, refunded items and amount.",
                "Acceptance criteria": ["Give the expected arrival date."], "Labels": null
            }
        }),
        "Product" => brief("Define the shopping journey from the cart through delivery."),
        "Emails" => brief("Keep shoppers informed about purchases and refunds."),
        "Design" => brief(
            "Describe the screens shoppers use to review their cart, pay and confirm an order.",
        ),
        "Entity types" => brief("Define the fields and children available to each kind of entity."),
        "brief.md" => {
            brief("Make it easy to buy a product on any device, with or without an account.")
        }
        "Screen" | "Feature" | "Specification" | "Component" | "Design rule" => Value::Null,
        _ => unreachable!("missing sample for {name}"),
    }
}

fn brief(intent: &str) -> Value {
    json!({ "Brief": {"Intent": intent} })
}

fn specification(intent: &str, body: &str) -> Value {
    json!({ "Brief": {"Intent": intent}, "Content": {"Body": body} })
}
