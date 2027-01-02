package orders

import "sync"

// Repository stores orders for the lifetime of the shop.
type Repository struct {
	mu     sync.Mutex
	orders map[ID]Order
}

func NewRepository() *Repository {
	return &Repository{orders: make(map[ID]Order)}
}

func (r *Repository) Save(order Order) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.orders[order.ID] = order
}

func (r *Repository) FindByID(id ID) (Order, bool) {
	r.mu.Lock()
	defer r.mu.Unlock()
	order, ok := r.orders[id]
	return order, ok
}
