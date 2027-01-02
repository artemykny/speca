package checkout

import (
	"context"
	"errors"
	"time"

	"shop/internal/orders"
)

type PaymentID = orders.ID

type PaymentGateway interface {
	Charge(ctx context.Context, id PaymentID, token string, cents int) error
	Refund(id PaymentID) error
}

type Notifier interface {
	SendReceipt(order orders.Order)
}

const MaxPaymentAttempts = 2
const PaymentTimeout = 3 * time.Second

var ErrPaymentDeclined = errors.New("payment declined")

// processPayment retries only timeouts, using the same payment ID.
func (s *Service) processPayment(ctx context.Context, order orders.Order, token string) error {
	for attempt := 0; attempt < MaxPaymentAttempts; attempt++ {
		payment, cancel := context.WithTimeout(ctx, PaymentTimeout)
		err := s.payments.Charge(payment, order.ID, token, order.Total)
		cancel()
		if err == nil {
			return nil
		}
		if ctx.Err() != nil {
			return ctx.Err()
		}
		if !errors.Is(err, context.DeadlineExceeded) {
			return ErrPaymentDeclined
		}
	}
	return context.DeadlineExceeded
}
