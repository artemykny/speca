package main

import (
	"io"
	"log"
	"net/http"
	"os"

	"shop/internal/checkout"
	"shop/internal/notification"
	"shop/internal/orders"
	"shop/internal/payment"
)

func main() {
	handler := NewHandler(os.Stdout)
	log.Fatal(http.ListenAndServe("127.0.0.1:8080", handler))
}

func NewHandler(outbox io.Writer) Handler {
	service := checkout.NewService(
		orders.NewRepository(),
		payment.NewGateway(),
		notification.Email{Outbox: outbox},
	)
	return Handler{Service: service}
}
