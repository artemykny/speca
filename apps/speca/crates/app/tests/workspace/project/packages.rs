use super::{
    fields::{DEFINITIONS, INTENT},
    go,
};
use app::models::{
    fields::{Field, Kind},
    inspector::{
        Group::Content,
        types::{Definition, Library, Package, Release, Rename, Source},
    },
};

const REPOSITORY: &str = "https://git.example.com/team/marketplace.git";

fn remote(
    name: &'static str,
    path: &'static str,
    revision: &'static str,
    types: Vec<Definition>,
) -> Package {
    Package {
        name,
        source: Source::Git {
            repository: REPOSITORY,
            path,
            revision,
        },
        types,
    }
}

fn release(name: &'static str, path: &'static str, ty: &'static str, field: Field) -> Release {
    let definition = Definition {
        name: ty,
        fields: vec![INTENT, field],
        ..Definition::default()
    };
    Release {
        package: remote(name, path, "7a2db41", vec![definition]),
        renames: vec![],
    }
}

pub(crate) fn library(blocked: bool) -> Library {
    let definition =
        |name| Definition::from(*DEFINITIONS.iter().find(|ty| ty.name == name).unwrap());
    let packages = vec![
        Package {
            name: "Product",
            source: Source::Local,
            types: vec![definition("Feature")],
        },
        Package {
            name: "Design",
            source: Source::Local,
            types: vec![
                definition("Screen"),
                definition("Component"),
                definition("Design rule"),
            ],
        },
        remote(
            "Writing",
            "packages/writing",
            "ca18fe0",
            vec![definition("Specification")],
        ),
        Package {
            name: "Go code",
            source: Source::Plugin,
            types: go::TYPES.iter().map(|ty| ty.schema.into()).collect(),
        },
    ];
    let mut writing = release(
        "Writing",
        "packages/writing",
        "Milestone",
        Field::new(Content, "Schedule", Kind::Entity("Date range")),
    );
    if !blocked {
        writing.package.types.insert(
            0,
            Definition {
                name: "Specification",
                fields: vec![
                    INTENT,
                    Field::new(Content, "Details", Kind::Markdown),
                    Field::new(Content, "Reviewer", Kind::Text).optional(),
                ],
                ..Definition::default()
            },
        );
        writing.renames.push(Rename {
            ty: "Specification",
            group: Content,
            from: "Body",
            to: "Details",
        });
    }
    Library {
        root: "Entity types/",
        packages,
        marketplace: vec![
            writing,
            release(
                "Roadmap",
                "packages/roadmap",
                "Release",
                Field::new(Content, "Window", Kind::Entity("Date range")),
            ),
            release(
                "Calendar",
                "packages/calendar",
                "Date range",
                Field::new(Content, "Days", Kind::Array(&Kind::Entity("Date"))),
            ),
            release(
                "Dates",
                "packages/dates",
                "Date",
                Field::new(Content, "Day", Kind::Text),
            ),
        ],
    }
}
