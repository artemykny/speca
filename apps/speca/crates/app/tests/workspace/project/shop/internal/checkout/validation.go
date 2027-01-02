package checkout

import (
	"errors"
	"net/mail"
)

const MaxEmailLength = 254

var ErrEmptyEmail = errors.New("email required")
var ErrInvalidEmail = errors.New("invalid email")

// ValidateEmail accepts a single address for delivery updates.
func ValidateEmail(email string) error {
	if email == "" {
		return ErrEmptyEmail
	}
	address, err := mail.ParseAddress(email)
	if err != nil || address.Address != email || len(email) > MaxEmailLength {
		return ErrInvalidEmail
	}
	return nil
}

func (req Request) Validate() error {
	if req.ID == "" || req.Cart.Total() <= 0 {
		return errors.New("order ID and cart required")
	}
	return ValidateEmail(req.Email)
}
