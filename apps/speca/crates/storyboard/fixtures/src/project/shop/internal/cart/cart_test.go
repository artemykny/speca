package cart

import "testing"

func TestCartTotal(t *testing.T) {
	var c Cart
	c.Add(Item{SKU: "mug", Price: 1200, Quantity: 1})
	c.Add(Item{SKU: "mug", Price: 1200, Quantity: 2})
	if len(c.Items) != 1 || c.Total() != 3600 {
		t.Fatalf("unexpected cart: %+v", c)
	}
}
