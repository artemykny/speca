package cart

type Cart struct {
	Items []Item
}

// Add combines identical products into one line.
func (c *Cart) Add(item Item) {
	for i, current := range c.Items {
		if current.SKU == item.SKU {
			c.Items[i].Quantity += item.Quantity
			return
		}
	}
	c.Items = append(c.Items, item)
}

func (c Cart) Total() int {
	total := 0
	for _, item := range c.Items {
		total += item.Subtotal()
	}
	return total
}
