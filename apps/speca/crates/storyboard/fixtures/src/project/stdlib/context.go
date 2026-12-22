package context

import "time"

// Context carries deadlines, cancellation signals and
// request-scoped values. Goroutines can share a Context.
type Context interface {
	// Deadline reports when work should stop, if set.
	Deadline() (deadline time.Time, ok bool)

	// Done returns a channel that closes on cancellation.
	Done() <-chan struct{}

	// Err explains why Done closed. Until then it is nil.
	Err() error

	// Value returns the value for key, or nil.
	Value(key any) any
}

// Background returns an empty context that never expires.
func Background() Context

// CancelFunc tells an operation to stop.
type CancelFunc func()

// WithTimeout sets a time limit on the derived context.
func WithTimeout(
	parent Context, timeout time.Duration,
) (Context, CancelFunc)

// DeadlineExceeded signals that the deadline has passed.
var DeadlineExceeded error
