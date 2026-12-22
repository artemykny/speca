package checkout

import (
	"context"
	"io"
	"testing"

	"shop/internal/cart"
	"shop/internal/notification"
	"shop/internal/orders"
)

type mockGateway struct {
	charges int
	err     error
}

func (g *mockGateway) Charge(context.Context, PaymentID, string, int) error {
	g.charges++
	return g.err
}

func (g *mockGateway) Refund(PaymentID) error {
	return nil
}

func guest() Request {
	var basket cart.Cart
	basket.Add(cart.Item{SKU: "mug", Price: 1200, Quantity: 2})
	return Request{ID: "A17", Email: "guest@example.com", Cart: basket, PaymentToken: "saved"}
}

func testService(gateway PaymentGateway) *Service {
	return NewService(orders.NewRepository(), gateway, notification.Email{Outbox: io.Discard})
}

func TestGuestCheckout(t *testing.T) {
	service := testService(&mockGateway{})
	order, err := service.PlaceOrder(context.Background(), guest())
	if err != nil || order.Total != 2400 || order.Status != orders.Paid {
		t.Fatalf("unexpected order: %+v, %v", order, err)
	}
}

func TestPaymentDeclined(t *testing.T) {
	gateway := &mockGateway{err: ErrPaymentDeclined}
	_, err := testService(gateway).PlaceOrder(context.Background(), guest())
	if err != ErrPaymentDeclined || gateway.charges != 1 {
		t.Fatal("expected a single declined payment")
	}
}

func TestRetryDoesNotChargeTwice(t *testing.T) {
	gateway := &mockGateway{}
	service := testService(gateway)
	for i := 0; i < 2; i++ {
		if _, err := service.PlaceOrder(context.Background(), guest()); err != nil {
			t.Fatal(err)
		}
	}
	if gateway.charges != 1 {
		t.Fatalf("charged %d times", gateway.charges)
	}
}

func BenchmarkPlaceOrder(b *testing.B) {
	for i := 0; i < b.N; i++ {
		service := testService(&mockGateway{})
		if _, err := service.PlaceOrder(context.Background(), guest()); err != nil {
			b.Fatal(err)
		}
	}
}
