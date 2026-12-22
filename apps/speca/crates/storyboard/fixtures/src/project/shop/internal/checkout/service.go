package checkout

import (
	"context"
	"errors"

	"shop/internal/cart"
	"shop/internal/orders"
)

type OrderRepository interface {
	Save(order orders.Order)
	FindByID(id orders.ID) (orders.Order, bool)
}

// Service coordinates payment, order storage and receipts.
type Service struct {
	orders   OrderRepository
	payments PaymentGateway
	notifier Notifier
}

type Request struct {
	ID           orders.ID
	Email        string
	Cart         cart.Cart
	PaymentToken string
}

func NewService(repo OrderRepository, gateway PaymentGateway, email Notifier) *Service {
	return &Service{orders: repo, payments: gateway, notifier: email}
}

// PlaceOrder reuses the order ID when a shopper retries checkout.
func (s *Service) PlaceOrder(ctx context.Context, req Request) (orders.Order, error) {
	if err := req.Validate(); err != nil {
		return orders.Order{}, err
	}
	if saved, ok := s.orders.FindByID(req.ID); ok {
		return saved, nil
	}
	order := orders.Order{
		ID: req.ID, Email: req.Email, Total: req.Cart.Total(),
		Status: orders.Pending,
	}
	if err := s.processPayment(ctx, order, req.PaymentToken); err != nil {
		return orders.Order{}, err
	}
	order.Status = orders.Paid
	s.orders.Save(order)
	s.notifier.SendReceipt(order)
	return order, nil
}

func (s *Service) CancelOrder(id orders.ID) error {
	order, ok := s.orders.FindByID(id)
	if !ok || !order.Status.CanTransitionTo(orders.Cancelled) {
		return errors.New("order cannot be cancelled")
	}
	if err := s.payments.Refund(id); err != nil {
		return err
	}
	order.Status = orders.Cancelled
	s.orders.Save(order)
	return nil
}
