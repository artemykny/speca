use Kind::{Array, Boolean, Choice, Entity, Markdown, Number, Text};
use app::{
    WorkspaceScreen,
    models::{
        fields::{ChildField, Field, Kind},
        inspector::Group,
    },
    screens::workspace_setup::{
        BriefStatus, Marketplace, Package, Repository, RootType, SetupFinished, SetupOptions,
        WorkspaceSetup,
    },
};
use gpui::{Context, prelude::*};

#[derive(Clone, Copy)]
pub(crate) enum SetupCase {
    NewFolder,
    EmptyFolder,
    Git,
    BriefExists,
    BriefAppears,
    InstallFails,
}

pub(super) fn mount(case: SetupCase, app: &mut WorkspaceScreen, cx: &mut Context<WorkspaceScreen>) {
    let options = SetupOptions {
        folder: "checkout",
        repository: match case {
            SetupCase::NewFolder | SetupCase::BriefAppears => {
                Repository::Folder { has_files: true }
            }
            SetupCase::EmptyFolder => Repository::Folder { has_files: false },
            _ => Repository::Git { branch: "develop" },
        },
        brief: match case {
            SetupCase::BriefExists => BriefStatus::Present,
            SetupCase::BriefAppears => BriefStatus::AppearsOnInitialize,
            _ => BriefStatus::Missing,
        },
        install_failure: matches!(case, SetupCase::InstallFails)
            .then_some("The package repository didn’t respond."),
        marketplaces: vec![
            Marketplace {
                name: "Community".into(),
                packages: community(),
            },
            Marketplace {
                name: "Internal company".into(),
                packages: internal(),
            },
        ],
        connect: |_| {
            vec![package(
                "Team projects",
                &["Project", "Feature", "Service"],
                ("Objective", Markdown),
                ("Owner", Text),
            )]
        },
        example_url: "https://git.example.com/team/marketplace.git",
        example_name: "Team",
    };
    let setup = cx.new(|_| WorkspaceSetup::new(options, app.theme));
    cx.subscribe(&setup, |app, _, _: &SetupFinished, cx| {
        app.clear_content();
        cx.notify();
    })
    .detach();
    app.set_content(move |parent, _, cx| {
        if setup.read(cx).theme.dark != parent.theme.dark {
            setup.update(cx, |view, cx| {
                view.theme = parent.theme;
                cx.notify();
            });
        }
        setup.clone().into_any_element()
    });
}

type Name = &'static str;

fn package(name: Name, names: &[Name], brief: (Name, Kind), content: (Name, Kind)) -> Package {
    Package {
        name,
        types: names
            .iter()
            .map(|&name| RootType {
                name,
                fields: if name == "Feature" {
                    feature_fields()
                } else {
                    vec![
                        Field::new(Group::Brief, brief.0, brief.1),
                        Field::new(Group::Content, content.0, content.1),
                    ]
                },
                children: children(name),
            })
            .collect(),
    }
}

fn feature_fields() -> Vec<Field> {
    use Group::{Brief, Content};
    vec![
        Field::new(Brief, "Intent", Markdown),
        Field::new(Brief, "Audience", Text),
        Field::new(Brief, "Success metric", Text),
        Field::new(Content, "Summary", Markdown),
        Field::new(Content, "Status", Choice(&["Draft", "In review", "Ready"])),
        Field::new(Content, "Priority", Choice(&["High", "Medium", "Low"])),
        Field::new(Content, "Estimate", Number),
        Field::new(Content, "Acceptance criteria", Markdown),
        Field::new(Content, "Labels", Array(&Text)),
    ]
}

fn named(name: Name, kind: Name) -> ChildField {
    ChildField {
        named: true,
        name,
        kind: Some(kind),
    }
}

fn collection(name: Name, kind: Name) -> ChildField {
    ChildField {
        named: false,
        name,
        kind: Some(kind),
    }
}

fn children(name: Name) -> Vec<ChildField> {
    match name {
        "Project" => vec![
            named("Next release", "Release"),
            collection("Backlog", "Feature"),
            collection("Initiatives", "Initiative"),
        ],
        "Product roadmap" => vec![
            collection("Initiatives", "Initiative"),
            collection("Releases", "Release"),
        ],
        "Initiative" => vec![
            collection("Features", "Feature"),
            collection("Experiments", "Experiment"),
        ],
        "Feature" => vec![
            named("Overview", "Specification"),
            collection("Steps", "Specification"),
            collection("Rules", "Specification"),
        ],
        "Application" => vec![
            collection("Services", "Service"),
            collection("Libraries", "Library"),
            collection("Components", "Component"),
        ],
        "Library" => vec![
            collection("Components", "Component"),
            named("Tests", "Test suite"),
        ],
        "Service" => vec![
            named("Public API", "API"),
            collection("Integrations", "Integration"),
            named("Tests", "Test suite"),
        ],
        "Design system" => vec![
            collection("Components", "Component"),
            named("Icons", "Icon library"),
        ],
        "Prototype" => vec![named("Layouts", "Wireframes")],
        "Handbook" | "Knowledge base" => vec![
            collection("Guides", "Guide"),
            collection("References", "Reference"),
            collection("Tutorials", "Tutorial"),
        ],
        "Study" => vec![
            collection("Surveys", "Survey"),
            collection("Interviews", "Interview"),
            named("Results", "Dataset"),
        ],
        "Milestone" | "Sprint" | "Backlog" | "Release" => vec![collection("Features", "Feature")],
        "Plan" => vec![
            collection("Milestones", "Milestone"),
            collection("Workstreams", "Workstream"),
        ],
        "Website" => vec![named("News", "Blog"), collection("Pages", "Article")],
        "Blog" | "Newsletter" => vec![collection("Articles", "Article")],
        "Course" | "Book" => vec![
            collection("Lessons", "Tutorial"),
            collection("Guides", "Guide"),
        ],
        "Playbook" => vec![collection("Procedures", "Runbook")],
        "Infrastructure" => vec![
            collection("Environments", "Environment"),
            collection("Deployments", "Deployment"),
        ],
        _ => vec![],
    }
}

fn community() -> Vec<Package> {
    vec![
        package(
            "Product",
            &[
                "Project",
                "Product roadmap",
                "Feature",
                "Release",
                "Initiative",
                "Experiment",
            ],
            ("Goal", Markdown),
            ("Stage", Choice(&["Planning", "In progress", "Done"])),
        ),
        package(
            "Engineering",
            &[
                "Application",
                "Library",
                "Service",
                "API",
                "Component",
                "Integration",
                "Plugin",
                "Test suite",
                "Command line tool",
                "Database",
            ],
            ("Purpose", Markdown),
            ("Source", Entity("Code")),
        ),
        package(
            "Design",
            &[
                "Design system",
                "Prototype",
                "User journey",
                "Wireframes",
                "Icon library",
            ],
            ("Intent", Markdown),
            ("Status", Choice(&["Draft", "Approved"])),
        ),
        package(
            "Documentation",
            &[
                "Handbook",
                "Guide",
                "Reference",
                "Tutorial",
                "Knowledge base",
                "Specification",
            ],
            ("Audience", Text),
            ("Language", Text),
        ),
    ]
}

fn internal() -> Vec<Package> {
    vec![
        package(
            "Research",
            &[
                "Study",
                "Survey",
                "Interview",
                "Dataset",
                "Literature review",
            ],
            ("Question", Markdown),
            ("Method", Text),
        ),
        package(
            "Delivery",
            &["Milestone", "Sprint", "Backlog", "Plan", "Workstream"],
            ("Outcome", Markdown),
            ("Team", Text),
        ),
        package(
            "Content",
            &["Website", "Blog", "Article", "Newsletter", "Course", "Book"],
            ("Topic", Text),
            ("Body", Markdown),
        ),
        package(
            "Operations",
            &[
                "Runbook",
                "Playbook",
                "Infrastructure",
                "Incident",
                "Environment",
                "Process",
                "Deployment",
            ],
            ("Scope", Text),
            ("Production", Boolean),
        ),
    ]
}
