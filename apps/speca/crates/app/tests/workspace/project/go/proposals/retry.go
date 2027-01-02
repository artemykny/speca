package checkout

import "shop/internal/orders"

// RetryConflict identifies a field that changed on a repeated order.
type RetryConflict struct {
	ID    orders.ID
	Field string
}

// Error omits the original payment and contact details.
func (e *RetryConflict) Error() string {
	return "checkout retry changed " + e.Field
}

// checkRetry compares the request with the first successful checkout.
func (req Request) checkRetry(saved orders.Order) error {
	if saved.Email != req.Email {
		return &RetryConflict{ID: req.ID, Field: "email"}
	}
	if saved.Total != req.Cart.Total() {
		return &RetryConflict{ID: req.ID, Field: "total"}
	}
	return nil
}
