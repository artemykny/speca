package notification

import (
	"testing"

	"shop/internal/orders"
)

func TestReceipt(t *testing.T) {
	order := orders.Order{ID: "A17", Total: 2405}
	if got := Receipt(order); got != "Order A17 paid · $24.05" {
		t.Fatal(got)
	}
}
