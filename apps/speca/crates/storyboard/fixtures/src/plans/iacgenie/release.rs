use super::{Section, edit};

pub(super) const ISOLATION: Section = Section {
    title: "Reuse one database connection",
    narration: "Keep the small isolation tests that run with the rest of the server suite. They are good at finding a route that forgot to check project access. Add a second set of tests against PostgreSQL for the guarantees that depend on the database role, the transaction and the connection pool working together.

Create the organizations and projects with the migration account. Then open the same database with the credentials used by the web server and restrict its pool to a single connection. The test should fail at setup if the chosen account can skip row policies. Otherwise an operator could run a green test with credentials that never exercise the feature.

**Three reads in a row**

Read the project table without adding an organization condition to the query. Begin as North and expect the ID of North’s Production project. Finish that transaction and read again without setting an organization. Expect an empty result. Start a third transaction as South and expect its own Production project. Capture the database connection ID during the first and last reads to prove that the pool actually handed back the same connection.

Repeat the middle step after an exception interrupts the first transaction. A canceled request is more likely to reveal a forgotten cleanup path than a successful one. Use the same fixture for both cases and keep the first positive read in each run.

**Two different write failures**

Try to edit South’s project while working in North. The update should find no row. Now try to move a visible North project into South by changing its organization. The database should reject the new value and leave the original record intact. Read the record again in a fresh transaction after the failure.

Run the suite in the normal pull request check with a fresh database. Report the failing operation and the expected and observed project IDs. Those details let a maintainer tell a broken fixture from a policy that exposed an extra row without collecting any customer project names or deployment content.",
    questions: &[],
    files: &[
        edit("backend/tests/isolation/test_rls_policies.py", 1, r#"+import pytest
+from sqlalchemy import text
+from sqlalchemy.exc import DBAPIError
+from sqlalchemy.ext.asyncio import create_async_engine
+
+from db import tenant_scope
+
+pytestmark = [pytest.mark.asyncio, pytest.mark.integration]
+
+
+@pytest.fixture
+async def pool(app_url, migrated_teams, monkeypatch):
+    engine = create_async_engine(
+        app_url, pool_size=1, max_overflow=0
+    )
+    monkeypatch.setattr(tenant_scope, "engine", engine)
+    try:
+        async with engine.begin() as conn:
+            enforced = await conn.scalar(
+                text("SELECT row_security_active('projects')")
+            )
+            assert enforced, "Use the application role"
+        yield engine
+    finally:
+        await engine.dispose()
+
+
+async def visible_ids(conn):
+    result = await conn.scalars(
+        text("SELECT id FROM projects ORDER BY id")
+    )
+    return list(result)
+
+
+async def connection_id(conn):
+    return await conn.scalar(text("SELECT pg_backend_pid()"))
+
+
+class CanceledReview(Exception):
+    pass
+
+
+@pytest.mark.parametrize("cancel", [True, False])
+async def test_reuse(pool, migrated_teams, cancel):
+    north, south = migrated_teams
+    try:
+        async with tenant_scope.org_scope(north.member) as conn:
+            pid = await connection_id(conn)
+            assert await visible_ids(conn) == [north.project.id]
+            if cancel:
+                raise CanceledReview()
+    except CanceledReview:
+        assert cancel
+
+    async with pool.begin() as conn:
+        assert await connection_id(conn) == pid
+        assert await visible_ids(conn) == []
+
+    async with tenant_scope.org_scope(south.member) as conn:
+        assert await connection_id(conn) == pid
+        assert await visible_ids(conn) == [south.project.id]
+
+
+async def test_other_team_cannot_be_edited(pool, migrated_teams):
+    north, south = migrated_teams
+    async with tenant_scope.org_scope(north.member) as conn:
+        result = await conn.execute(
+            text("UPDATE projects SET name = :name WHERE id = :id"),
+            {"id": south.project.id, "name": "Changed"},
+        )
+        assert result.rowcount == 0
+
+    async with tenant_scope.org_scope(south.member) as conn:
+        name = await conn.scalar(
+            text("SELECT name FROM projects WHERE id = :id"),
+            {"id": south.project.id},
+        )
+        assert name == "Production"
+
+
+async def test_project_cannot_move(pool, migrated_teams):
+    north, south = migrated_teams
+    async with tenant_scope.org_scope(north.member) as conn:
+        with pytest.raises(DBAPIError) as failure:
+            async with conn.begin_nested():
+                await conn.execute(
+                    text("""
+                        UPDATE projects SET org_id = :target
+                        WHERE id = :project
+                    """),
+                    {"project": north.project.id, "target": south.id},
+                )
+        assert failure.value.orig.sqlstate == "42501"
+
+    async with tenant_scope.org_scope(north.member) as conn:
+        assert await visible_ids(conn) == [north.project.id]"#),
        edit(".github/workflows/isolation-gate.yml", 8, r#"   isolation:
     runs-on: ubuntu-latest
+    services:
+      postgres:
+        image: postgres:15-alpine
+        env:
+          POSTGRES_DB: isolation
+          POSTGRES_PASSWORD: ${{ secrets.TEST_DB_PASSWORD }}
+        ports:
+          - 5432:5432
+        options: >-
+          --health-cmd "pg_isready -U postgres"
+          --health-interval 5s
+          --health-timeout 5s
+          --health-retries 10
     steps:
       - uses: actions/checkout@v4
       - uses: actions/setup-python@v5
         with:
           python-version: "3.11"
       - run: pip install -r requirements-test.txt
-      - run: python -m pytest tests/isolation -q
+      - name: Create the application role and run migrations
+        run: python -m tests.isolation.prepare
+      - name: Check route and database isolation
+        run: python -m pytest tests/isolation -v --tb=short -ra"#),
    ],
};

pub(super) const RESTORE: Section = Section {
    title: "Rehearse a restore before rollout",
    narration: "North runs IaCGenie on its own servers. Its operator has a nightly database backup and a separate copy of the object store. The easiest way to discover a gap between them is to open a recent deployment whose comparison file was written just before the backup finished.

Use a separate installation for the rehearsal. Give it a private database, a copy of the objects and a mail sink. Disable scheduled deployments and outbound notifications before starting the restored services. The first person to open an old review on that machine should be able to inspect it without contacting anyone outside the rehearsal.

**Pick a recovery point**

Pause new writes and let active jobs finish. Record the last completed comparison ID and the location of its report. Take the database snapshot and copy the objects while the installation is still quiet. Record the server version and migration revision alongside the backup. A database made by one revision can look healthy under another until someone opens a less common page.

Start the rehearsal on the version that produced the backup. Open a project, read the selected comparison and recover one saved draft. This establishes that the backup itself is useful. If the report is missing here, fixing the organization migration would be the wrong response.

**Compare what people can open**

Save a list of account and project IDs from the original application. Include a creator who never joined through the team screen, a reviewer on several projects, a user with only a pending invitation and an account with no project history. Run the upgrade on the restored installation and collect the same list through the new project route.

Compare the pairs in both directions. A missing pair means someone lost access. An extra pair is just as important. Treat either difference as a reason to stop the rollout and show the affected IDs in the report.

Finally create a new comparison on the rehearsal server. Confirm that its report uses the new organization prefix while the copy of the older report still opens from its recorded location. Measure the time spent waiting for jobs, copying data and running the migration separately. North can use those numbers to choose a maintenance window that includes the slowest part of the actual upgrade.",
    questions: &[],
    files: &[
        edit("platform/docs/self-host/restore.md", 22, r#" ## Verify a restored installation
-Start the application and check the health endpoint.
+Keep the restored instance isolated from customer traffic.
+Use a private copy of the database and object store.
+Route mail to the test inbox and pause scheduled deployments.
+
+### Before changing versions
+
+1. Match the application version to the backup manifest.
+2. Compare the database revision with the recorded revision.
+3. Open the last completed comparison listed in the manifest.
+4. Verify that the report opens and a saved draft is readable.
+5. Export the visible account and project pairs.
+
+### After the organization migration
+
+Run the access comparison with the original export.
+Investigate each account that gained or lost a project.
+Keep the report with the rehearsal record.
+
+Open the original comparison again, then create one.
+Check both report locations in the private object store.
+Record the elapsed time for each part of the rehearsal."#),
        edit("scripts/bundle/check_access.py", 1, r#"+import argparse
+import csv
+from collections import defaultdict
+from pathlib import Path
+
+
+def read_export(path):
+    by_account = defaultdict(set)
+    with path.open(newline="", encoding="utf-8") as source:
+        reader = csv.DictReader(source)
+        if reader.fieldnames != ["account_id", "project_id"]:
+            raise ValueError(f"Unexpected columns in {path}")
+        for line, row in enumerate(reader, 2):
+            user = row["account_id"]
+            project = row["project_id"]
+            if not user or project is None:
+                raise ValueError(f"Missing field in {path} line {line}")
+            projects = by_account[user]
+            if project:
+                projects.add(project)
+    if not by_account:
+        raise ValueError(f"Empty export in {path}")
+    return by_account
+
+
+def changes(before, after):
+    for user in sorted(before.keys() | after.keys()):
+        if user not in after:
+            yield user, "account missing", ""
+            continue
+        if user not in before:
+            yield user, "account added", ""
+            continue
+        for project in sorted(before[user] - after[user]):
+            yield user, "lost", project
+        for project in sorted(after[user] - before[user]):
+            yield user, "gained", project
+
+
+def main():
+    parser = argparse.ArgumentParser()
+    parser.add_argument("before", type=Path)
+    parser.add_argument("after", type=Path)
+    args = parser.parse_args()
+    before = read_export(args.before)
+    after = read_export(args.after)
+    differences = list(changes(before, after))
+    for user, action, project in differences:
+        print(user, action, project)
+    print(len(before), "accounts checked")
+    return 1 if differences else 0
+
+
+if __name__ == "__main__":
+    raise SystemExit(main())"#),
    ],
};

pub(super) const ROLLOUT: Section = Section {
    title: "Open the second organization",
    narration: "The operator has a working restore, a measured maintenance window and a list of the projects each account can open. The remaining decision is when to let a second team start using the installation. Keep that decision separate from starting the new server so the operator has time to inspect North under the new rules.

**Friday evening**

Run the first two migrations while the old application still serves North. Once the new tables are present, pause writes and drain the remaining workers. Repeat the membership import with the migration account. Finish the session, deployment, invitation and activity migrations before starting the new server.

Remove the temporary default on projects and retire the roster import view in the final revision. An accidental rerun of the original import after launch could restore a membership an administrator deliberately removed. Record the chosen owner and rename Default to North. Check the owner’s identity with a second operator before enabling invitations.

Leave the installation limited to one organization for the first sign-in. Compare the access export, test a saved link and open the old report from the rehearsal. If an account gained or lost a project, keep the installation closed to new work. The original backup is still a valid recovery point while writes remain paused.

**Monday morning**

Enable organization creation and create South with its own owner. Invite Sam as a viewer and assign South’s Production project. Keep the North deployment open in the first tab and open South’s in a second. Have Sam read the deployment IDs aloud while the operator checks the two records against the installation log.

The final check is deliberately small. Approve a test change in North, then refresh both tabs. Only North’s history should contain the approval. South’s review should still show the same deployment, the same draft and no approval action.

Once either team has recorded new work, restoring Friday’s backup would discard it. Keep the current database and object store together if the operator has to pause service. Repair the affected version with the organization checks in place.",
    questions: &[],
    files: &[
        edit("backend/migrations/versions/047_finish_upgrade.py", 1, r#"+from alembic import op
+from sqlalchemy import text
+
+revision = "047"
+down_revision = "046"
+
+
+def upgrade():
+    conn = op.get_bind()
+    missing = conn.execute(text("""
+        SELECT org_id, user_id FROM initial_roster
+        EXCEPT
+        SELECT org_id, user_id FROM org_memberships
+        LIMIT 1
+    """)).first()
+    if missing:
+        raise RuntimeError(f"Missing membership for {missing.user_id}")
+    op.execute("ALTER TABLE projects ALTER COLUMN org_id DROP DEFAULT")
+    op.execute("DROP VIEW initial_roster")"#),
        edit("platform/docs/self-host/upgrade.md", 38, r#" ## Upgrade an existing installation
-Install the new bundle and restart the services.
-Run the database upgrade on the first server to start.
+Complete the [restore rehearsal](restore.md) before the outage.
+
+### Prepare the shared database
+
+1. Keep organization creation disabled.
+2. Upgrade the schema through revision `042`.
+3. Pause writes, drain workers and stop the old servers.
+4. Repeat the roster import using the migration account.
+5. Apply revisions `043` through `047`.
+6. Designate the first owner and name the organization.
+
+### Check the first organization
+
+Start one server with access restricted to the operators.
+Compare the access exports and verify an existing deployment link.
+Keep writes paused if the comparison reports any differences.
+
+### Admit the second team
+
+Start the remaining servers and workers on the new version.
+Enable creation and ask the second owner to invite a reviewer.
+Verify that an approval in one organization leaves the other
+organization’s deployment and review history unchanged.
+
+After accepting new writes, keep the current data for recovery.
+An older server cannot enforce organization boundaries."#),
    ],
};
