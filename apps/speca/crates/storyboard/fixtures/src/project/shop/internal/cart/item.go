package cart

// Item keeps the unit price in cents.
type Item struct {
	SKU      string
	Price    int
	Quantity int
}

func (i Item) Subtotal() int {
	return i.Price * i.Quantity
}
