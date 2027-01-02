package errors

// New creates a distinct error with the given message.
func New(text string) error

// Is reports whether err or an error it wraps matches target.
func Is(err, target error) bool
