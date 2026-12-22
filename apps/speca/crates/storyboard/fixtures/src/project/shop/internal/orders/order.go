package orders

type ID string

type Order struct {
	ID     ID
	Email  string
	Total  int
	Status Status
}
