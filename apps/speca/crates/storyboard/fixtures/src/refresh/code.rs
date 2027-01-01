use crate::project::go;
use app::models::inspector::{
    Inspector,
    refresh::{Edit, FileEdit, Outcome, PackageEdit, Report, Request},
};

pub(super) fn conflict(model: &mut Inspector) {
    model.set_autonomy(go::CHECKOUT, 2);
    let request = model.begin_refresh(go::CHECKOUT).unwrap();
    let source = |file| &request.files.iter().find(|s| s.file == file).unwrap().text;
    let tests = source(go::SERVICE_TEST);
    let files = vec![
        FileEdit {
            path: go::SERVICE,
            text: Some(proposal(go::SERVICE, source(go::SERVICE)).unwrap().0),
        },
        FileEdit {
            path: go::SERVICE_TEST,
            text: Some(tests.replace("i < 2", "i < 3")),
        },
    ];
    let disk = tests.replace("i < 2", "i < 4");
    let view = model
        .catalog()
        .custom_type("Go source file")
        .unwrap()
        .source
        .as_ref()
        .unwrap();
    (view.save)(model, go::SERVICE_TEST, &disk).unwrap();
    model.save(go::SERVICE_TEST);
    let package = PackageEdit {
        catalog: model.catalog().clone(),
        files,
    };
    model.finish_refresh(go::CHECKOUT, Outcome::Success(Report {
        summary: "Check for changed order details on retries and test a single charge across repeated attempts.".into(),
        edits: vec![Edit::Package(package)],
        ..Report::default()
    }));
    model.approve_refresh(go::CHECKOUT, true);
}

// Match the original Go fragments so a retry never overwrites unrelated edits.
pub(super) fn proposal(name: &str, text: &str) -> Option<(String, &'static str)> {
    let (old, new, summary) = match name {
        go::SERVICE | go::PLACE_ORDER => (
            r#"if saved, ok := s.orders.FindByID(req.ID); ok {
		return saved, nil
	}
	order := orders.Order{
		ID: req.ID, Email: req.Email, Total: req.Cart.Total(),"#,
            r#"total := req.Cart.Total()
	if saved, ok := s.orders.FindByID(req.ID); ok {
		if saved.Email != req.Email || saved.Total != total {
			return orders.Order{}, errors.New("order details changed")
		}
		return saved, nil
	}
	if err := ctx.Err(); err != nil {
		return orders.Order{}, err
	}
	order := orders.Order{
		ID: req.ID, Email: req.Email, Total: total,"#,
            "Reject retries with a different email or total. Stop before charging a cancelled request.",
        ),
        go::RETRY_TEST | go::SERVICE_TEST => (
            r#"for i := 0; i < 2; i++ {
		if _, err := service.PlaceOrder(context.Background(), guest()); err != nil {
			t.Fatal(err)
		}
	}"#,
            r#"req := guest()
	for attempt := 0; attempt < 3; attempt++ {
		order, err := service.PlaceOrder(context.Background(), req)
		if err != nil {
			t.Fatalf("attempt %d: %v", attempt, err)
		}
		if order.ID != req.ID || order.Total != req.Cart.Total() {
			t.Fatalf("unexpected order on retry: %+v", order)
		}
	}"#,
            "Check that every retry returns the original order and total with a single charge.",
        ),
        "Code/shop/internal/checkout/validation.go"
        | "Code/shop/internal/checkout/validation.go/ValidateEmail" => (
            r#"address, err := mail.ParseAddress(email)
	if err != nil || address.Address != email || len(email) > MaxEmailLength {"#,
            r#"if len(email) > MaxEmailLength {
		return ErrInvalidEmail
	}
	address, err := mail.ParseAddress(email)
	if err != nil || address.Address != email {"#,
            "Reject oversized addresses before parsing the email.",
        ),
        _ => return None,
    };
    text.contains(old)
        .then(|| (text.replacen(old, new, 1), summary))
}

pub(super) fn package(request: &Request) -> Outcome {
    let source = |file| {
        request
            .files
            .iter()
            .find(|s| s.file == file)
            .map(|s| s.text.as_str())
    };
    if source(go::RETRY).is_some() {
        return Outcome::Success(Report {
            summary: "Checkout already checks for conflicting retries.".into(),
            ..Report::default()
        });
    }
    let failure = || Outcome::Failure {
        report: Report {
            summary: "The checkout implementation changed. Check the retry logic before retrying."
                .into(),
            ..Report::default()
        },
        addressed: Vec::new(),
    };
    let (Some(service), Some(tests)) = (source(go::SERVICE), source(go::SERVICE_TEST)) else {
        return failure();
    };
    let guard = r#"if err := req.checkRetry(saved); err != nil {
			return orders.Order{}, err
		}"#;
    let previous = r#"if saved.Email != req.Email || saved.Total != total {
			return orders.Order{}, errors.New("order details changed")
		}"#;
    let updated = if service.contains(previous) {
        service.replacen(previous, guard, 1)
    } else {
        let find = "if saved, ok := s.orders.FindByID(req.ID); ok {\n\t\treturn saved, nil";
        if !service.contains(find) {
            return failure();
        }
        service.replacen(find, &format!("if saved, ok := s.orders.FindByID(req.ID); ok {{\n\t\t{guard}\n\t\treturn saved, nil"), 1)
    };
    let Some(updated_tests) = checkout_tests(tests) else {
        return failure();
    };
    let file = |path, text: String| FileEdit {
        path,
        text: Some(text),
    };
    let files = vec![
        file(go::RETRY, go::RETRY_SOURCE.into()),
        file(go::SERVICE, updated),
        file(go::SERVICE_TEST, updated_tests),
    ];
    Outcome::Success(Report {
        summary: "Reject conflicting retries. Update the test helpers and merge TestGuestCheckout into the retry test.".into(),
        edits: vec![Edit::Package(PackageEdit { catalog: crate::project::checkout_catalog(), files })],
        ..Report::default()
    })
}

// Only replace the known test cases. Keep local edits to imports and the mock,
// and accept either the initial retry test or its standalone refresh.
fn checkout_tests(tests: &str) -> Option<String> {
    let original = include_str!("../project/shop/internal/checkout/service_test.go");
    let cases = &original[original.find("func guest()")?..];
    let refreshed;
    let previous = if tests.contains(cases) {
        cases
    } else {
        refreshed = proposal(go::SERVICE_TEST, cases)?.0;
        tests.contains(&refreshed).then_some(refreshed.as_str())?
    };
    let updated = r#"func guest(email string) Request {
	var basket cart.Cart
	basket.Add(cart.Item{SKU: "mug", Price: 1200, Quantity: 2})
	return Request{ID: "A17", Email: email, Cart: basket, PaymentToken: "saved"}
}

func testService() (*Service, *mockGateway) {
	gateway := &mockGateway{}
	service := NewService(orders.NewRepository(), gateway, notification.Email{Outbox: io.Discard})
	return service, gateway
}

func TestPaymentDeclined(t *testing.T) {
	service, gateway := testService()
	gateway.err = ErrPaymentDeclined
	_, err := service.PlaceOrder(context.Background(), guest("guest@example.com"))
	if err != ErrPaymentDeclined || gateway.charges != 1 {
		t.Fatal("expected a single declined payment")
	}
}

func TestRetryDoesNotChargeTwice(t *testing.T) {
	service, gateway := testService()
	req := guest("guest@example.com")
	for attempt := 0; attempt < 3; attempt++ {
		order, err := service.PlaceOrder(context.Background(), req)
		if err != nil {
			t.Fatalf("attempt %d: %v", attempt, err)
		}
		if order.ID != req.ID || order.Total != 2400 || order.Status != orders.Paid {
			t.Fatalf("unexpected guest order: %+v", order)
		}
	}
	total := guest(req.Email)
	total.Cart.Add(cart.Item{SKU: "cup", Price: 500, Quantity: 1})
	for field, retry := range map[string]Request{"email": guest("other@example.com"), "total": total} {
		_, err := service.PlaceOrder(context.Background(), retry)
		conflict, ok := err.(*RetryConflict)
		if !ok || conflict.Field != field || conflict.ID != req.ID {
			t.Fatalf("expected a %s conflict, got %v", field, err)
		}
	}
	if gateway.charges != 1 {
		t.Fatalf("charged %d times", gateway.charges)
	}
}

func BenchmarkPlaceOrder(b *testing.B) {
	for i := 0; i < b.N; i++ {
		service, _ := testService()
		if _, err := service.PlaceOrder(context.Background(), guest("guest@example.com")); err != nil {
			b.Fatal(err)
		}
	}
}
"#;
    Some(tests.replacen(previous, updated, 1))
}
