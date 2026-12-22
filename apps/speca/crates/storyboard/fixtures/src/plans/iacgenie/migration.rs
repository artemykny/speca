use super::{Section, edit};

pub(super) const PROJECTS: Section = Section {
    title: "Put the team beside the project",
    narration: "Sam reviews deployments for North and South. Both teams have a project called Production. In the current picker Sam has to open one, inspect its deployment history and back out if it belongs to the wrong client.

Start with that choice. Make the organization visible before Sam opens a project, and keep it in sight through the final review.",
    questions: &[],
    files: &[
        edit("platform/docs/projects.md", 12, r#" ## Opening a project
-Choose a project from the list in the top bar.
+Choose an organization in the top bar, then a project.
+If you belong to one organization, it opens automatically.
+Each browser tab remembers its own selection.
+
+## Reviewing a deployment
+
+Check the organization and project above the proposed changes.
+Switching organizations closes the review in this tab.
+Reopen the original link to pick up where you left off.

 The project name stays visible while you work."#),
    ],
};

pub(super) const OWNERSHIP: Section = Section {
    title: "Give existing projects a home",
    narration: "First consider the installation that hosts North today. Its operators will upgrade on Friday and invite South on Monday. Between those two events, every saved link, scheduled job and deployment review has to keep working. They need a way to install the new version without making decisions about the second team during the maintenance window.

**One starting organization**

Create an organization called Default and put every existing project in it. The operator can rename it North before sending invitations. Give it a fixed ID so that the migration, the old project writer and the installation tests all agree on which row to use. Treat the display name like any other editable label from the moment the row exists.

The database already gives each project a string ID. Deployment records and approval links both carry it. Replacing those IDs with pairs of organization and project IDs would force us to rewrite every stored reference at the point where we have the least evidence that the migration worked. Keep the primary key and add a separate organization column. A query can still locate a project by its old ID and then check who may open it.

**While two versions are running**

The first migration follows revision `040`. It installs the column and its temporary default together. An old server that creates a project during the upgrade gets the default organization from the database. A new server always supplies the organization it selected for the request.

- Fill only rows whose organization is missing. A repeated backfill must leave an explicit assignment alone.
- Check for references to missing organizations before requiring the column on every project.
- Put the organization first in the index used to walk a project list. Use the project ID to break ties between identical names.

Remove the temporary default once every writer has been replaced. At that point a missing organization is a useful error. A job that forgets to pass one must stop before it can create a project in the first customer’s account.

Keep the second organization disabled during this interval. The old server can still see the entire project table. The first time another team stores a project is the point at which rolling back to that server becomes unsafe.",
    questions: &[],
    files: &[
        edit("backend/migrations/versions/041_organizations.py", 1, r#"+from alembic import op
+
+revision = "041"
+down_revision = "040"
+
+DEFAULT_ORG_ID = "00000000-0000-0000-0000-000000000001"
+
+
+def upgrade():
+    op.execute("""
+        CREATE TABLE IF NOT EXISTS organizations (
+            id UUID PRIMARY KEY,
+            name TEXT NOT NULL,
+            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
+            archived_at TIMESTAMPTZ,
+            CHECK (length(trim(name)) > 0)
+        )
+    """)
+    op.execute(f"""
+        INSERT INTO organizations (id, name)
+        VALUES ('{DEFAULT_ORG_ID}', 'Default')
+        ON CONFLICT (id) DO NOTHING
+    """)
+
+    op.execute("""
+        ALTER TABLE projects
+        ADD COLUMN IF NOT EXISTS org_id UUID
+        REFERENCES organizations(id) ON DELETE RESTRICT
+    """)
+    op.execute(f"""
+        ALTER TABLE projects ALTER COLUMN org_id
+        SET DEFAULT '{DEFAULT_ORG_ID}'
+    """)
+    op.execute(f"""
+        UPDATE projects SET org_id = '{DEFAULT_ORG_ID}'
+        WHERE org_id IS NULL
+    """)
+
+    missing = op.get_bind().exec_driver_sql("""
+        SELECT p.id FROM projects p
+        LEFT JOIN organizations o ON p.org_id = o.id
+        WHERE o.id IS NULL
+        LIMIT 1
+    """).first()
+    if missing:
+        raise RuntimeError(f"Unassigned project {missing.id}")
+
+    op.execute("""
+        ALTER TABLE projects ALTER COLUMN org_id SET NOT NULL
+    """)
+    op.execute("""
+        CREATE INDEX IF NOT EXISTS ix_projects_org_name
+        ON projects (org_id, name, id)
+    """)
+    op.execute("""
+        CREATE UNIQUE INDEX IF NOT EXISTS ux_projects_org_id
+        ON projects (org_id, id)
+    """)"#),
        edit("backend/db/adapters/persistence_adapter.py", 86, r#" projects = Table(
     "projects", metadata,
     Column("id", String, primary_key=True),
+    Column("org_id", UUID, nullable=False),
     Column("name", String, nullable=False),
     Column("created_by", String, nullable=False),
     Column("created_at", DateTime),
 )
+
+
+async def create_project(conn, membership, draft):
+    values = {
+        "id": new_project_id(),
+        "name": draft.name.strip(),
+        "org_id": membership.org_id,
+        "created_by": membership.user_id,
+    }
+    query = projects.insert().values(**values).returning(projects)
+    result = await conn.execute(query)
+    return result.mappings().one()"#),
    ],
};

pub(super) const MEMBERS: Section = Section {
    title: "Carry over the right people",
    narration: "North has twelve projects. Sam belongs to three, created one of those three and still has an old invitation to a fourth. After the upgrade Sam should see North once in the organization picker and exactly three projects in the project picker. This example gives us two different counts to verify during the move.

**Who goes on the roster**

Take the union of project creators and active team members. Match people by their account IDs, since a person may have changed their primary email between accepting a project invitation and joining another team. Deduplicate the pairs of organization and account before inserting memberships.

A pending invitation says someone offered access. It tells us nothing about whether the recipient accepted it. Keep those invitations in the project system. When someone accepts one of them, create the missing organization membership in the same transaction as the team record. Otherwise a successful acceptance would leave the new member with a project they could never reach.

An account with no project history can still sign in. Its landing page explains how to join an organization. Counting those accounts as migration failures would force operators to assign people to a customer without any evidence that they work there.

**Who can administer the installation**

Project creators keep their rights on their own projects. A person who created a sandbox years ago should have no say in who joins the whole company. Ask the operator to identify the first owner explicitly during setup. Show the account name and ID together before recording that choice.

Run the roster import once during the migration and once more after draining the old servers. The second pass catches anyone added through a legacy team screen during deployment. A conflict leaves the existing role untouched, including an owner chosen between passes.

Compare the result with a small report grouped by account. Investigate every project visible before the upgrade that disappears afterwards, even when total membership counts match. A swapped pair of assignments can keep both totals exactly right while putting two people on the wrong teams.",
    questions: &[],
    files: &[
        edit("backend/migrations/versions/042_memberships.py", 1, r#"+from alembic import op
+
+revision = "042"
+down_revision = "041"
+
+
+def upgrade():
+    op.execute("""
+        CREATE TABLE org_memberships (
+            org_id UUID REFERENCES organizations(id),
+            user_id VARCHAR(255) REFERENCES users(id),
+            role TEXT NOT NULL DEFAULT 'member',
+            joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
+            PRIMARY KEY (org_id, user_id),
+            CHECK (role IN ('owner', 'admin', 'member', 'viewer'))
+        )
+    """)
+    op.execute("""
+        CREATE INDEX ix_memberships_user
+        ON org_memberships (user_id, org_id)
+    """)
+    op.execute("""
+        CREATE VIEW initial_roster AS
+            SELECT org_id, created_by AS user_id
+            FROM projects
+            WHERE created_by IS NOT NULL
+            UNION
+            SELECT p.org_id, m.user_id
+            FROM team_members m
+            JOIN projects p ON p.id = m.project_id
+            WHERE m.status = 'active'
+    """)
+    op.execute("""
+        INSERT INTO org_memberships (org_id, user_id)
+        SELECT org_id, user_id FROM initial_roster
+        ON CONFLICT (org_id, user_id) DO NOTHING
+    """)"#),
        edit("backend/services/team_service.py", 117, r#" async def join_team(conn, invitation, user):
     project = await projects.get(conn, invitation.project_id)
-    return await teams.add(conn, project.id, user.id, invitation.role)
+    await conn.execute(
+        text("""
+            INSERT INTO org_memberships (org_id, user_id)
+            VALUES (:org, :user)
+            ON CONFLICT (org_id, user_id) DO NOTHING
+        """),
+        {"org": project.org_id, "user": user.id},
+    )
+    return await teams.add(
+        conn, project.id, user.id, invitation.role
+    )"#),
    ],
};

pub(super) const SESSIONS: Section = Section {
    title: "Recover unfinished reviews",
    narration: "Sam has a deployment review open when the upgrade begins. The browser has saved a draft note and the server has a session record. When Sam follows the old link, the interesting question is whether we can put that note back beside the exact deployment it describes.

The session table carries a user ID and a JSON payload. Recent clients saved a project ID in the payload. Older versions only saved a page name. Looking up the user’s most recent project would appear to work on a fresh installation and fail quietly for anyone moving between customers.

**Separate the recoverable sessions**

Match the saved project ID against a real project. Copy the project and organization together, then enforce that pairing with a foreign key. Keep the original payload during the upgrade so an operator can trace a bad assignment back to its source.

Some records have a recognizable project but an owner who left the team. Assign the record to its original location and let the normal access check decide whether it can be opened. Moving that record to the owner’s current employer would take the old review notes with it.

Leave unrecognized records out of the recent list. Give operators a count of unresolved records in the upgrade report, grouped by saved page type. They can distinguish an old preferences page with no project from a deployment editor whose payload changed shape.

**On the first visit**

Fetch the most recent session for the signed-in person and the open project. If the lookup returns nothing, open a fresh review with the deployment fetched from the link. Explain that no draft was recovered and leave the stored record alone. Opening a page should never overwrite the only remaining copy of a note.",
    questions: &[],
    files: &[
        edit("backend/migrations/versions/043_sessions.py", 1, r#"+from alembic import op
+
+revision = "043"
+down_revision = "042"
+
+
+def upgrade():
+    op.execute("""
+        ALTER TABLE session_states
+            ADD COLUMN org_id UUID,
+            ADD COLUMN project_id VARCHAR(255),
+            ADD CONSTRAINT fk_session_project
+                FOREIGN KEY (org_id, project_id)
+                REFERENCES projects (org_id, id) MATCH FULL
+    """)
+    op.execute("""
+        UPDATE session_states AS s
+        SET org_id = p.org_id, project_id = p.id
+        FROM projects p
+        WHERE s.payload ->> 'project_id' = p.id
+          AND s.project_id IS NULL
+    """)
+    op.execute("""
+        CREATE INDEX ix_recent_project_session
+        ON session_states (
+            org_id, project_id, user_id, updated_at DESC
+        )
+    """)"#),
        edit("backend/repositories/sessions.py", 41, r#"-async def last_session(conn, user_id=None):
-    query = select(sessions)
-    if user_id:
-        query = query.where(sessions.c.user_id == user_id)
-    query = query.order_by(sessions.c.updated_at.desc())
-    return (await conn.execute(query)).first()
+async def last_session(conn, access):
+    s = sessions.c
+    query = (
+        select(sessions)
+        .where(
+            s.org_id == access.org_id,
+            s.user_id == access.user_id,
+            s.project_id == access.project_id,
+        )
+        .order_by(s.updated_at.desc(), s.id.desc())
+        .limit(1)
+    )
+    return (await conn.execute(query)).mappings().first()
+
+
+async def save_draft(conn, access, payload):
+    await conn.execute(
+        sessions.insert().values(
+            id=new_session_id(),
+            user_id=access.user_id,
+            org_id=access.org_id,
+            project_id=access.project_id,
+            payload=payload,
+            updated_at=func.now(),
+        )
+    )"#),
    ],
};
