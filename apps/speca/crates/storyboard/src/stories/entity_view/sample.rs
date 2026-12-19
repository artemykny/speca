// The checkout project uses Intent for the brief and one content field per leaf type.
pub(super) fn fields(name: &str) -> (&'static str, Option<&'static str>) {
    match name {
        "Payment form" => (
            "Let shoppers check the final amount and pay by card without leaving checkout.",
            Some(
                "Show the saved card and the order total together. Let shoppers use a different card without replacing their default.\n\nUse the delivery address for billing unless the shopper enters another address.\n\nWhen payment succeeds, open the receipt. If the card is declined, keep the address and let the shopper try again.",
            ),
        ),
        "Cart drawer" => (
            "Let shoppers review their cart without losing their place in the catalog.",
            Some(
                "Show each item’s image, price and quantity. Keep the subtotal and checkout button visible while the list scrolls.",
            ),
        ),
        "Receipt" => (
            "Give shoppers a record of their purchase.",
            Some(
                "Show the order number, amount paid and delivery estimate. Include the email address that received the confirmation and a link to track the order.",
            ),
        ),
        "Cart" => (
            "Keep a shopper’s choices together across visits.",
            Some(
                "Combine identical variants into one line. Update the subtotal and discounts whenever the shopper changes a quantity or removes an item.",
            ),
        ),
        "Checkout" => (
            "Let shoppers place an order with or without an account.",
            Some(
                "Guests enter an email address for receipts and delivery updates. Returning shoppers can sign in to use their saved details.\n\nConfirm the delivery address, shipping cost and total before collecting payment.",
            ),
        ),
        "Orders" => (
            "Keep confirmed purchases available for tracking and returns.",
            Some(
                "List purchases by date, newest first. Show the total and fulfillment status alongside each order number.",
            ),
        ),
        "Order emails" => (
            "Send shoppers a copy of their receipt.",
            Some(
                "Send one confirmation after payment succeeds. Include the order number, itemized total and tracking link.",
            ),
        ),
        "Refunds" => (
            "Tell shoppers when a refund is issued.",
            Some("Include the order number, refunded items, amount and expected arrival date."),
        ),
        "Product" => (
            "Define the shopping journey from the cart through delivery.",
            None,
        ),
        "Emails" => ("Keep shoppers informed about purchases and refunds.", None),
        "Design" => (
            "Describe the screens shoppers use to review their cart, pay and confirm an order.",
            None,
        ),
        "Entity types" => (
            "Define the fields and children available to each kind of entity.",
            None,
        ),
        "brief.md" => (
            "Make it easy to buy a product on any device, with or without an account.",
            None,
        ),
        _ => unreachable!("missing sample for {name}"),
    }
}

pub(super) fn schema(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "Screen" => ("Body", "File"),
        "Feature" => ("Summary", "Specification"),
        _ => unreachable!("missing schema for {kind}"),
    }
}
