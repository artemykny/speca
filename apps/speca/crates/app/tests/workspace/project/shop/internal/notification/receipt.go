package notification

import (
	"fmt"

	"shop/internal/orders"
)

func Receipt(order orders.Order) string {
	return fmt.Sprintf("Order %s paid · $%d.%02d", order.ID, order.Total/100, order.Total%100)
}
