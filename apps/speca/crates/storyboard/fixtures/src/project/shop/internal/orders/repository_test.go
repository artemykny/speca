package orders

import "testing"

func TestSaveOrder(t *testing.T) {
	repo := NewRepository()
	order := Order{ID: "A17", Total: 2400, Status: Paid}
	repo.Save(order)
	if got, ok := repo.FindByID(order.ID); !ok || got != order {
		t.Fatalf("unexpected order: %+v", got)
	}
}
