package notification

import (
	"fmt"
	"io"

	"shop/internal/orders"
)

// Email writes a preview of each message to the shop's outbox.
type Email struct {
	Outbox io.Writer
}

func (e Email) SendReceipt(order orders.Order) {
	fmt.Fprintln(e.Outbox, order.Email, Receipt(order))
}
