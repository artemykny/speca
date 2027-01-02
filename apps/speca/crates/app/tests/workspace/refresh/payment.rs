pub(super) const BEFORE: &str = r#"Show the **order total** alongside the saved card. Let shoppers use a different card without replacing their default.

## Payment details

| Field | Guest | Signed in |
| --- | --- | --- |
| Email | Hidden | From profile |
| Card | Sign in first | Saved card |
| Billing address | Hidden | From profile |
| Save card | Hidden | On by default |

## Choosing a card

- Ask guests to sign in before showing the card fields.
- Preselect the saved card for returning shoppers.
- List saved cards above the order total.
- Save the new card when the customer submits payment.
- Use the profile address for billing by default.
- Show a link to account settings under the address.

## Amounts and currency

- Use the currency selected in the cart.
- Show shipping and tax on separate lines.
- Group discounts under the subtotal.
- Show the final charge in bold.
- Keep the total visible while the keyboard is open.
- Announce changes to the total to screen readers.

## Payment request

Build the request from the latest order.

```ts
function payment(order, user) {
  return {
    amount: order.total,
    customerId: user.id,
    email: user.email,
    card: user.defaultCard,
    saveCard: true,
  };
}
```

## Recovering from errors

- Show a banner if a required field is empty.
- Clear the address if payment fails.
- Send the shopper back to the cart after a declined card.
- Ask the shopper to sign in again if the session expires.
- Keep the payment button enabled while the request runs.

## Confirmation

Open the receipt after a successful payment.
Send the confirmation to the account email.

```json
{
  "screen": "receipt",
  "requiresAccount": true
}
```"#;

pub(super) const AFTER: &str = r#"Show the **order total** above the card fields for guests. Let shoppers use a different card without replacing their default.

## Payment details

| Field | Guest | Signed in |
| --- | --- | --- |
| Email | Required | From profile |
| Card | Enter a card | Saved or new |
| Billing address | From delivery | From delivery |
| Save card | Hidden | Opt in |
| Receipt | By email | By email |

## Choosing a card

- Let guests enter a card without signing in.
- Preselect the saved card for returning shoppers.
- List saved cards below the order total.
- Save a new card only when the shopper opts in.
- Use the delivery address for billing by default.
- Let shoppers enter a different billing address.
- Keep the address when switching between cards.

## Amounts and currency

- Use the currency selected in the cart.
- Show shipping and tax on separate lines.
- Group discounts under the subtotal.
- Show the final charge in bold.
- Keep the total visible while the keyboard is open.
- Announce changes to the total to screen readers.

## Payment request

Build the request from the current cart and payment form.

```ts
function payment(cart, form, user) {
  return {
    amount: cart.total,
    customerId: user?.id ?? null,
    email: form.email,
    card: form.card,
    saveCard: Boolean(user && form.saveCard),
  };
}
```

## Recovering from errors

- Show an inline error if a required field is empty.
- Keep the address if payment fails.
- Offer another card after a declined payment.
- Let the shopper continue as a guest if the session expires.
- Disable the payment button while the request runs.
- Check the payment status before allowing a retry.

## Confirmation

Open the receipt after a successful payment.
Send the confirmation to the email entered at checkout.
Offer guests the option to create an account from the receipt.

```json
{
  "screen": "receipt",
  "requiresAccount": false,
  "allowSignUp": true
}
```"#;
