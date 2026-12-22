package orders

type Status string

const (
	Pending   Status = "pending"
	Paid      Status = "paid"
	Cancelled Status = "cancelled"
)

func (s Status) CanTransitionTo(next Status) bool {
	return (s == Pending && next == Paid) || (s == Paid && next == Cancelled)
}
