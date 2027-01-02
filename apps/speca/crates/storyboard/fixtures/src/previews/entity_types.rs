use super::{Host, placeholder};
use app::{
    entities::kind_icon,
    models::{
        fields::{ChildField, Field, Kind, Schema},
        inspector::{
            Group::{Brief, Content},
            types::Source,
        },
    },
    views::{
        entity_types::{
            PackageGroup, PackageList, PackageOffer, PackageSource, PackageStatus, PackageType,
            PackageUpdate, TypeDefinition, TypeMembers, UpdateBlocker, UpdateReport,
        },
        entity_view::page,
    },
};
use components::Icon;
use gpui::{AnyElement, Context, Window, prelude::*, px};

const FEATURE: Schema = Schema {
    name: "Feature",
    fields: &[
        Field::new(Brief, "Intent", Kind::Markdown),
        Field::new(
            Brief,
            "Audience",
            Kind::Choice(&["All shoppers", "Guests", "Account holders"]),
        ),
        Field::new(Content, "Summary", Kind::Markdown),
        Field::new(Content, "Acceptance criteria", Kind::Array(&Kind::Text)),
        Field::new(Content, "Labels", Kind::Map(&Kind::Text)).optional(),
    ],
    children: &[
        ChildField {
            name: "Steps",
            kind: Some("Specification"),
            named: false,
        },
        ChildField {
            name: "Rules",
            kind: Some("Specification"),
            named: false,
        },
    ],
};

const REPOSITORY: &str = "https://git.example.com/team/marketplace.git";
const WRITING: &str = "packages/writing";
const CURRENT: &str = "ca18fe0";

pub fn definition<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let feature = TypeDefinition::new(
        FEATURE,
        Some(("Product", Source::Local)),
        5,
        host.case() == 0,
    );
    let definition = feature.render(t, |members| {
        if host.structure() {
            placeholder(members.title(), Icon::Table, t)
                .h(px(110.))
                .into_any_element()
        } else {
            members.table(t)
        }
    });
    page("type-definition", definition, t).into_any_element()
}

pub fn members<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let table = match host.case() {
        1 => TypeMembers::children(FEATURE.children, true),
        2 => TypeMembers::fields(Content, &[], true),
        _ => TypeMembers::fields(Content, FEATURE.fields, true),
    };
    page("type-members", table.render(t), t).into_any_element()
}

pub fn packages<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let ty = |name, usage| PackageType {
        name,
        icon: kind_icon(name, t),
        usage,
    };
    let list = PackageList {
        editable: true,
        groups: vec![
            PackageGroup {
                name: "Product",
                source: Source::Local,
                status: None,
                dependencies: vec!["Writing"],
                expanded: true,
                types: vec![ty("Feature", 5)],
            },
            PackageGroup {
                name: "Design",
                source: Source::Local,
                status: None,
                dependencies: vec!["Product"],
                expanded: true,
                types: vec![ty("Screen", 3), ty("Component", 3), ty("Design rule", 2)],
            },
            PackageGroup {
                name: "Writing",
                source: Source::Git {
                    repository: REPOSITORY,
                    path: WRITING,
                    revision: CURRENT,
                },
                status: Some(PackageStatus::UpdateAvailable),
                dependencies: vec![],
                expanded: true,
                types: vec![ty("Specification", 4)],
            },
            PackageGroup {
                name: "Go code",
                source: Source::Plugin,
                status: None,
                dependencies: vec![],
                expanded: false,
                types: vec![],
            },
        ],
    };
    page("type-packages", list.render(t), t).into_any_element()
}

pub fn source<H: Host>(host: &H, window: &mut Window, cx: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let (source, offer) = match host.case() {
        1 => (
            PackageSource::Git {
                repository: REPOSITORY.into(),
                path: WRITING.into(),
            },
            PackageOffer::Update(vec!["Specification", "Milestone"]),
        ),
        2 => (
            PackageSource::Git {
                repository: REPOSITORY.into(),
                path: "packages/maps".into(),
            },
            PackageOffer::Missing,
        ),
        _ => (
            PackageSource::Marketplace {
                packages: vec!["Writing", "Roadmap", "Calendar", "Dates"],
                selected: Some(1),
            },
            PackageOffer::Install(vec!["Release"]),
        ),
    };
    source
        .dialog(offer, t, window, cx)
        .inline()
        .render(t, window, cx)
}

pub fn update<H: Host>(host: &H, _: &mut Window, _: &mut Context<H>) -> AnyElement {
    let t = host.theme();
    let blocked = host.case() == 1;
    let update = PackageUpdate {
        name: "Writing",
        repository: REPOSITORY,
        path: WRITING,
        current: Some(CURRENT),
        revision: "7a2db41",
        blocked,
    };
    let report = if host.structure() {
        placeholder("Impact report", Icon::GitDiff, t).h(px(220.))
    } else {
        impact_report(blocked).render(t)
    };
    page("package-update", update.render(report, t), t).into_any_element()
}

fn impact_report(blocked: bool) -> UpdateReport {
    let mut report = if blocked {
        let reference = |reason: &'static str| UpdateBlocker {
            reason: reason.into(),
            target: Some(("Entity types/Feature", "Feature".into())),
        };
        UpdateReport {
            blockers: vec![
                UpdateBlocker {
                    reason: "4 entities still use Specification.".into(),
                    target: None,
                },
                reference("Feature.Steps uses Specification"),
                reference("Feature.Rules uses Specification"),
            ],
            changes: vec!["Remove Specification".into()],
            ..Default::default()
        }
    } else {
        UpdateReport {
            changes: vec![
                "Rename Specification.Body to Details".into(),
                "Add Specification.Reviewer (optional, initially unset)".into(),
            ],
            affected: 4,
            references: 1,
            invalid: true,
            ..Default::default()
        }
    };
    report.changes.extend([
        "Add Milestone type".into(),
        "Install Calendar with Date range".into(),
        "Install Dates with Date".into(),
    ]);
    report
}
