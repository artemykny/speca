package payment

import (
	"context"
	"testing"
)

func TestRefund(t *testing.T) {
	gateway := NewGateway()
	if err := gateway.Charge(context.Background(), "A17", "saved", 2400); err != nil {
		t.Fatal(err)
	}
	if err := gateway.Refund("A17"); err != nil {
		t.Fatal(err)
	}
	if gateway.Refund("A17") != ErrUnknownPayment {
		t.Fatal("refunded the same charge twice")
	}
}
