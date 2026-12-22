package time

// Time represents an instant with nanosecond precision.
type Time struct {
	// Unexported fields.
}

// Duration measures elapsed time in nanoseconds.
type Duration int64

// Second is the duration of one second.
const Second Duration = 1_000_000_000
