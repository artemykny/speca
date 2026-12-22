package checkout

import (
	"fmt"
	"testing"
)

func TestEmptyEmail(t *testing.T) {
	if ValidateEmail("") != ErrEmptyEmail {
		t.Fatal("expected an empty email error")
	}
}

func TestInvalidEmail(t *testing.T) {
	if ValidateEmail("guest@") != ErrInvalidEmail {
		t.Fatal("expected an invalid email error")
	}
}

func FuzzValidateEmail(f *testing.F) {
	f.Add("guest@example.com")
	f.Fuzz(func(t *testing.T, email string) {
		if len(email) > MaxEmailLength && ValidateEmail(email) == nil {
			t.Fatal("accepted a long address")
		}
	})
}

func ExampleValidateEmail() {
	fmt.Println(ValidateEmail("guest@"))
	// Output: invalid email
}
