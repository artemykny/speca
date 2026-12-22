package payment

import "errors"

var ErrDeclined = errors.New("card declined")
var ErrUnknownPayment = errors.New("payment not found")
