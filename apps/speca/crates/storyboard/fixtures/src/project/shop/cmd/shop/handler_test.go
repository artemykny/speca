package main

import (
	"net/http/httptest"
	"strings"
	"testing"
)

func TestCheckoutHandler(t *testing.T) {
	var outbox strings.Builder
	handler := NewHandler(&outbox)
	body := `{
        "ID":"A17", "Email":"guest@example.com", "PaymentToken":"saved",
        "Cart":{"Items":[{"SKU":"mug","Price":1200,"Quantity":2}]}
    }`
	req := httptest.NewRequest("POST", "/checkout", strings.NewReader(body))
	res := httptest.NewRecorder()
	handler.ServeHTTP(res, req)
	if res.Code != 200 || !strings.Contains(outbox.String(), "Order A17 paid · $24.00") {
		t.Fatalf("response: %s, outbox: %s", res.Body, outbox.String())
	}
}
