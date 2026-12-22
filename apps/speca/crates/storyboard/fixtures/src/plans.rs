mod iacgenie;
mod rpmguard;

use app::models::plan::{FileDiff, Plan, Question, Section, SuggestedAnswer};

pub(crate) use iacgenie::IACGENIE;
pub(crate) use rpmguard::RPMGUARD;

const fn edit(path: &'static str, start: usize, patch: &'static str) -> FileDiff {
    FileDiff { path, start, patch }
}

pub(crate) const GUEST_CHECKOUT: Plan = Plan {
    name: "Guest checkout",
    summary: "Let guests retry payment after a lost connection without paying twice or sending a receipt to a different address.",
    sections: &[
        Section {
            title: "Keep one address per order",
            narration: "A shopper can lose the confirmation page after the bank accepts a payment. Returning to checkout should recover that order. Changing the email at this point would make it unclear where the receipt went.",
            questions: &[],
            files: &[edit("Product/Checkout/Guest checkout.md", 3, r#" ## Contact details
-Ask for an email address to send the receipt.
+Ask guests where to send the receipt before they pay.
+Let them edit the address until payment succeeds.
+Keep that address on every retry of the same order.
 Offer sign-in, and keep the current cart if the shopper continues as a guest."#)],
        },
        Section {
            title: "Check the saved order first",
            narration: "`PlaceOrder` already looks up an order by ID before it calls the payment gateway. Compare the receipt address there. A matching request gets the saved result, even if the original response never reached the browser.

On a mismatch, return a short error without exposing the original address. The guest can go back and enter the address they used to pay.",
            questions: &[],
            files: &[edit("internal/checkout/service.go", 39, r#"     if saved, ok := s.orders.FindByID(req.ID); ok {
+        if saved.Email != req.Email {
+            return orders.Order{}, errors.New(
+                "use the email from your original order",
+            )
+        }
         return saved, nil
     }
     order := orders.Order{"#)],
        },
        Section {
            title: "Replay the interrupted payment",
            narration: "The current test sends the same request twice. Keep that case and add a second one that changes only the email. Check the gateway call count as well as the error so a second charge cannot slip through.",
            questions: &[],
            files: &[edit("internal/checkout/service_test.go", 64, r#" }
+
+func TestGuestRetryWithDifferentEmail(t *testing.T) {
+    gateway := &mockGateway{}
+    service := testService(gateway)
+    req := guest()
+    ctx := context.Background()
+    if _, err := service.PlaceOrder(ctx, req); err != nil {
+        t.Fatal(err)
+    }
+
+    req.Email = "other@example.com"
+    if _, err := service.PlaceOrder(ctx, req); err == nil {
+        t.Fatal("accepted a different email")
+    }
+    if gateway.charges != 1 {
+        t.Fatalf("charged %d times", gateway.charges)
+    }
+}
"#)],
        },
    ],
};

pub(crate) const SAVE_CART: Plan = Plan {
    name: "Save a cart",
    summary: "Let shoppers save a set of items and continue shopping without changing the saved copy.",
    sections: &[
        Section {
            title: "Define what gets saved",
            narration: "An item might go on sale between visits. Save the shopper’s choices and calculate the price again when they return.",
            questions: &[Question {
                id: "guest-cart",
                topic: "Guest carts",
                text: "Can guests save a cart on this device?",
                choices: &[
                    SuggestedAnswer {
                        title: "Yes, on this device",
                        text: "Save the guest’s cart in this browser until they clear site data.",
                    },
                    SuggestedAnswer {
                        title: "Require sign-in",
                        text: "Ask guests to sign in so their cart is available on all devices.",
                    },
                ],
            }],
            files: &[edit(
                "Product/Cart.md",
                8,
                r#" ## Saving items
-Quantities persist across visits.
+Save each product variant and its quantity.
+Use current prices when the shopper restores the cart.
 Removing the last item clears the subtotal."#,
            )],
        },
        Section {
            title: "Take a copy before the next edit",
            narration: "`Cart.Add` updates an existing line in place. Copying the cart alone would leave both carts pointing at the same items. Build a separate list that has no price field.

By the time a shopper restores that copy, the active cart may already contain other items.",
            questions: &[Question {
                id: "restore-cart",
                topic: "Restoring a cart",
                text: "What happens to the current items when a shopper restores a cart?",
                choices: &[
                    SuggestedAnswer {
                        title: "Replace the current cart",
                        text: "Ask for confirmation, then load only the items and quantities in the saved cart.",
                    },
                    SuggestedAnswer {
                        title: "Merge both carts",
                        text: "Keep current items and add the saved quantities for each matching variant.",
                    },
                ],
            }],
            files: &[edit(
                "internal/cart/cart.go",
                5,
                r#" }
+
+type SavedItem struct {
+    SKU      string
+    Quantity int
+}
+
+func (c Cart) Snapshot() []SavedItem {
+    saved := make([]SavedItem, 0, len(c.Items))
+    for _, item := range c.Items {
+        saved = append(saved, SavedItem{item.SKU, item.Quantity})
+    }
+    return saved
+}"#,
            )],
        },
    ],
};
