mod access;
mod migration;
mod people;
mod release;
mod workspace;

use super::{Plan, Question, Section, SuggestedAnswer, edit};

// Illustrative changes inspired by IaCGenie's tenancy and self-hosting plan.
// https://github.com/manjufkanavi/iacgenie-platform/blob/35e5bbb9514cce47300e20b91510352751e503e3/platform/docs/EXECUTION-PLAN-PHASE4-5.md
pub(crate) const IACGENIE: Plan = Plan {
    name: "Organizations in IaCGenie",
    summary: "Let teams share a self-hosted installation while keeping their projects, reviews and deployment history separate. People on several teams can switch organizations without signing out.",
    sections: &[
        migration::PROJECTS,
        migration::OWNERSHIP,
        migration::MEMBERS,
        migration::SESSIONS,
        access::REQUESTS,
        access::TRANSACTIONS,
        access::LISTS,
        access::JOBS,
        people::ROLES,
        people::INVITATIONS,
        people::JOIN,
        people::ACTIVITY,
        workspace::SWITCH,
        workspace::PICKER,
        workspace::ROSTER,
        workspace::BROWSER,
        release::ISOLATION,
        release::RESTORE,
        release::ROLLOUT,
    ],
};
