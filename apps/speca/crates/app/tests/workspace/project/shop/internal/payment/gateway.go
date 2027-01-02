package payment

import (
	"context"
	"sync"

	"shop/internal/orders"
)

// Gateway simulates a card provider that accepts each order ID once.
type Gateway struct {
	mu      sync.Mutex
	charges map[orders.ID]int
}

func NewGateway() *Gateway {
	return &Gateway{charges: make(map[orders.ID]int)}
}

func (g *Gateway) Charge(ctx context.Context, id orders.ID, token string, cents int) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	if token == "" || token == "declined" {
		return ErrDeclined
	}
	g.mu.Lock()
	defer g.mu.Unlock()
	if _, paid := g.charges[id]; !paid {
		g.charges[id] = cents
	}
	return nil
}

func (g *Gateway) Refund(id orders.ID) error {
	g.mu.Lock()
	defer g.mu.Unlock()
	if _, ok := g.charges[id]; !ok {
		return ErrUnknownPayment
	}
	delete(g.charges, id)
	return nil
}
