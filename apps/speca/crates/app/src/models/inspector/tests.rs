use super::*;
use refresh::{Comment, Outcome, Phase, Report, Selection};

#[test]
fn unknown_entity_has_no_references() {
    let details = Inspector::default().details("Missing", true);
    assert_eq!(details.document.name, "Missing");
    assert_eq!(details.document.kind, "Unknown");
    assert!(details.depends_on.is_empty());
    assert!(details.used_by.is_empty());
    assert!(details.available.is_empty());
}

fn pending_iteration() -> Inspector {
    let names = ["checkout", "invoice"];
    let docs = names.map(|name| Document {
        name,
        kind: "Feature",
        ..Document::default()
    });
    let mut model = Inspector::new(Catalog::new(&names, &docs, &[], []));
    for name in names {
        model.add_feedback(name, "Check the payment terms.");
    }
    let plan = model.propagation_plan(|_| false);
    for name in model.schedule_iteration(plan) {
        model.begin_refresh(name).unwrap();
        model.collect_refresh(
            name,
            Outcome::Success(Report {
                summary: format!("Checked {name}"),
                ..Report::default()
            }),
        );
    }
    assert!(model.can_approve_iteration());
    model
}

#[test]
fn propagation_comments_block_only_their_proposal_and_joint_approval() {
    let mut model = pending_iteration();
    model.add_feedback("checkout", "Include a tax example.");
    assert!(!model.approve_iteration());
    model.approve_refresh("checkout", false);
    assert!(model.refresh_phase("checkout") == Some(Phase::Review));

    model.approve_refresh("invoice", false);
    assert!(model.refresh_phase("invoice") == Some(Phase::Approved));
    assert_eq!(model.propagation.current, ["checkout"]);
    assert!(!model.can_advance());
    let id = model.refreshes["checkout"].feedback[0].id;
    model.remove_comment("checkout", id);
    assert!(model.approve_iteration());
    assert!(model.can_advance());
}

#[test]
fn revising_in_propagation_uses_the_latest_proposal_and_preserves_new_feedback() {
    let mut model = pending_iteration();
    let name = "checkout";
    model.add_feedback(name, "Check the total.");
    model.begin_revision(name).unwrap();
    model.collect_refresh(
        name,
        Outcome::Success(Report {
            summary: "Total includes tax.".into(),
            ..Report::default()
        }),
    );
    model.refreshes.get_mut(name).unwrap().selected_revision = Some(0);
    let mut comment = Comment {
        text: "Mention shipping.".into(),
        selection: Some(Selection {
            field: "Summary".into(),
            quote: "includes tax".into(),
            offset: 6,
            revision: Some(2),
        }),
    };
    model.add_comment(name, comment.clone());
    let id = model.refreshes[name].feedback[0].id;
    let request = model.begin_revision(name).unwrap();
    assert_eq!(
        request.previous_proposal.as_ref().unwrap().summary,
        "Total includes tax."
    );
    assert_eq!(request.feedback, [comment.clone()]);
    assert!(!model.can_approve_iteration());
    comment.text = "Include the shipping rate.".into();
    model.edit_comment(name, id, comment.clone());
    model.collect_refresh(name, Outcome::Success(Report::default()));
    assert_eq!(model.propagation.iteration, 1);
    assert_eq!(model.refreshes[name].revisions.len(), 2);
    assert!(model.refreshes[name].selected().is_none());
    assert_eq!(model.refreshes["invoice"].report.summary, "Checked invoice");
    assert!(!model.can_approve_iteration());
    assert_eq!(model.begin_revision(name).unwrap().feedback, [comment]);
    model.collect_refresh(name, Outcome::Success(Report::default()));
    assert!(model.can_approve_iteration());
}
