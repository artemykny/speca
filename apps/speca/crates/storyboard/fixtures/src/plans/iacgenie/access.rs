use super::{Section, edit};

pub(super) const REQUESTS: Section = Section {
    title: "Resolve the team on each request",
    narration: "Sam opens North in one tab and South in another. Both tabs share a sign-in cookie. If choosing South updates a field on the account, refreshing a deployment in the first tab could ask the server for South’s data. Put the organization in the address of each resource so either tab can be reloaded independently.

Start with two calls that behave differently. The organization list only needs the signed-in person. It returns names and IDs for the memberships that person holds. Opening one of those organizations then requires a current membership in that particular team.

**From an address to a membership**

Read the account ID from the verified sign-in. Take the organization ID from the route and look up that exact pair. Carry the returned membership through the request, including the role and the name needed for the page heading. Do the lookup again on the next request so a role change takes effect even when the browser still has an older list.

An account can disappear from a team between opening the picker and following a link. Return the same missing-page response for an unknown organization and a membership that no longer exists. Let the browser offer a route back to the organization list without guessing which case occurred.

**Links people have already shared**

Old project links contain only a project ID. Give them a small resolver that starts with the caller’s memberships and checks project access within each one. On a match, send the browser to the full address. Preserve the part of the link that identifies a deployment so reviewers land where their colleague intended.

Keep the resolver read-only. Requests that create or change something must name the organization explicitly. A client that submits an edit to an old address needs to reload the page and let the user check the destination before trying again.

Measure how often the resolver runs on a copy of the largest customer installation. Its cost grows with a person’s memberships. New links should go straight to their destination, keeping that extra work confined to bookmarks and messages that are already out in the world.",
    questions: &[],
    files: &[
        edit("backend/middleware/membership.py", 1, r#"+from dataclasses import dataclass
+from uuid import UUID
+
+from fastapi import Depends, HTTPException
+from sqlalchemy import text
+
+from db.engine import engine
+from middleware.auth_middleware import current_user
+
+
+@dataclass(frozen=True)
+class Membership:
+    org_id: UUID
+    user_id: str
+    name: str
+    role: str
+
+
+async def memberships_for(user_id, org_id=None):
+    query = text("""
+        SELECT m.org_id, m.user_id, o.name, m.role
+        FROM org_memberships m
+        JOIN organizations o ON o.id = m.org_id
+        WHERE m.user_id = :user_id
+          AND o.archived_at IS NULL
+          AND (CAST(:org_id AS UUID) IS NULL OR o.id = :org_id)
+        ORDER BY o.name, o.id
+    """)
+    async with engine.connect() as conn:
+        rows = await conn.execute(
+            query, {"user_id": user_id, "org_id": org_id}
+        )
+        return [Membership(**r) for r in rows.mappings()]
+
+
+async def current_membership(
+    org_id: UUID,
+    user=Depends(current_user),
+) -> Membership:
+    rows = await memberships_for(user.id, org_id)
+    if not rows:
+        raise HTTPException(404, "Organization unavailable")
+    return rows[0]"#),
        edit("backend/routers/links.py", 26, r#" @router.get("/projects/{project_id}/deployments/{deployment_id}")
-async def open_deployment(project_id, deployment_id):
-    return await deployments.open(project_id, deployment_id)
+async def open_deployment(
+    project_id: str,
+    deployment_id: str,
+    user=Depends(current_user),
+):
+    for member in await memberships_for(user.id):
+        async with org_scope(member) as conn:
+            project = await projects.find_visible(
+                conn, member, project_id
+            )
+            if project is None:
+                continue
+            return RedirectResponse(
+                url=deployment_url(
+                    member.org_id, project.id, deployment_id
+                ),
+                status_code=307,
+            )
+    raise HTTPException(404, "Project unavailable")"#),
    ],
};

pub(super) const TRANSACTIONS: Section = Section {
    title: "Keep each transaction in one team",
    narration: "A deployment review starts with a project lookup. The next query reads a saved session, and a third may fetch an older deployment for comparison. These queries come from different parts of the server. Adding a condition to the first one leaves the other two free to return records from a different organization.

Give the database the organization for the duration of a transaction. The application still decides which projects Sam can review. The database supplies a second check when a query asks for records outside the team Sam chose.

**Follow one connection**

Picture the smallest possible pool, with one connection for the entire server. North opens a review, closes it, and South immediately opens another. The second request will reuse the physical connection. Anything that survives the first transaction is now capable of changing the second result.

Begin a transaction before setting the organization. Set the value locally and pass that connection to each repository involved in the operation. Opening a separate connection inside a repository would lose the value. Committing early would end its lifetime before the last query. Make a missing value yield no project rows so either mistake produces a visible failure in the tests.

Use the same rule for rows a caller can read and values a caller can write. An update that starts with a visible project could otherwise change its organization while editing its name. The row would disappear from the original list and turn up in another team without anyone choosing to transfer it.

**Turn the rule on in stages**

- Give existing deployments the organization of their parent project. Stop if a deployment has no matching project and report its ID to the operator.
- Compare the old project list with a list read through the application’s database role on an upgraded copy. Run both against the same saved data and compare IDs in order.
- Require the policy on the live tables once the application, the job workers and the import tool all pass their connection into the repositories.

The comparison needs a positive case. Two empty lists can agree because the test account never had access to anything. Start with a reviewer who can open one known deployment and check its ID before comparing the rest.

Leave the account directory available to the membership lookup. A person needs to discover which organizations they can enter before the server can start a transaction for one of them.",
    questions: &[],
    files: &[
        edit("backend/db/tenant_scope.py", 1, r#"+from contextlib import asynccontextmanager
+
+from sqlalchemy import text
+
+from db.engine import engine
+
+
+@asynccontextmanager
+async def org_scope(member):
+    async with engine.begin() as conn:
+        await conn.execute(
+            text("""
+                SELECT set_config(
+                    'app.current_org_id', :org_id, true
+                )
+            """),
+            {"org_id": str(member.org_id)},
+        )
+        yield conn"#),
        edit("backend/migrations/versions/044_project_scope.py", 1, r#"+from alembic import op
+from sqlalchemy import text
+
+revision = "044"
+down_revision = "043"
+
+TABLES = ("projects", "deployments", "session_states")
+
+
+def upgrade():
+    op.execute("ALTER TABLE deployments ADD COLUMN org_id UUID")
+    op.execute("""
+        UPDATE deployments AS d SET org_id = p.org_id
+        FROM projects p
+        WHERE d.project_id = p.id AND d.org_id IS NULL
+    """)
+    orphan = op.get_bind().execute(text("""
+        SELECT id FROM deployments
+        WHERE org_id IS NULL ORDER BY id LIMIT 1
+    """)).first()
+    if orphan:
+        raise RuntimeError(f"Unmatched deployment {orphan.id}")
+
+    op.execute("""
+        ALTER TABLE deployments
+            ALTER COLUMN org_id SET NOT NULL,
+            ADD CONSTRAINT fk_deployment_project
+                FOREIGN KEY (org_id, project_id)
+                REFERENCES projects (org_id, id)
+    """)
+    op.execute("""
+        CREATE INDEX ix_deployments_project_time
+        ON deployments (org_id, project_id, created_at DESC)
+    """)
+    op.execute("""
+        CREATE FUNCTION current_organization()
+        RETURNS UUID LANGUAGE sql STABLE AS $$
+            SELECT NULLIF(
+                current_setting('app.current_org_id', true), ''
+            )::uuid
+        $$
+    """)
+
+    for table in TABLES:
+        op.execute(f"""
+            CREATE POLICY organization_only ON {table}
+            USING (org_id = current_organization())
+            WITH CHECK (org_id = current_organization())
+        """)
+        op.execute(f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY")
+        op.execute(f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY")
+
+
+def downgrade():
+    for table in reversed(TABLES):
+        op.execute(f"ALTER TABLE {table} NO FORCE ROW LEVEL SECURITY")
+        op.execute(f"ALTER TABLE {table} DISABLE ROW LEVEL SECURITY")
+        op.execute(f"DROP POLICY organization_only ON {table}")
+    op.execute("DROP FUNCTION current_organization()")
+    op.execute("ALTER TABLE deployments DROP COLUMN org_id")"#),
    ],
};

pub(super) const LISTS: Section = Section {
    title: "Page through visible projects",
    narration: "The project picker shows a short list. The Projects page shows a total and lets Sam move through twenty rows at a time. Both need the same answer to a surprisingly easy question to get wrong. What is the twenty-first project Sam can open in North?

Take forty projects in alphabetical order and alternate their owners between North and South. Give Sam access to all of them. A server that reads twenty rows and then discards South’s projects will deliver a half-empty first page. It might even tell the browser there are forty results. A person searching for an entry near the end would have to guess whether to keep going.

Start with projects in the selected organization. Keep projects Sam created and those with an active team record for Sam. Use an existence check for the team record so a creator who also belongs to the project contributes one row. Derive the total and the page from that same query.

**A stable place in the list**

Sort by name and then by ID. Two projects named Production within North still need a consistent order when one falls at the end of a page and the next begins another. Include the short project reference in the picker so someone can distinguish those entries.

Keep search inside this query as well. If the user changes the search text, start again at page one. If they change organization, clear the search entirely. A filter that made sense in North can otherwise make a perfectly healthy South installation look empty.",
    questions: &[],
    files: &[
        edit("backend/routers/projects.py", 63, r#"-@router.get("/projects")
+@router.get("/organizations/{org_id}/projects")
 async def list_projects(
-    user: User = Depends(current_user),
-    page: int = 1,
+    membership: Membership = Depends(current_membership),
+    page: int = Query(1, ge=1),
+    search: str = Query("", max_length=120),
 ):
-    return await projects.visible_to(user.id, page=page)
+    async with org_scope(membership) as conn:
+        return await projects.visible_to(
+            conn, membership, page=page, search=search
+        )"#),
        edit("backend/repositories/projects.py", 48, r#"-async def visible_to(user_id, *, page):
-    query = visible_projects(user_id)
-    return await paginate(
-        query.order_by(projects.c.name), page
+def visible_projects(member):
+    p = projects.c
+    m = team_members.c
+    active = (
+        select(m.user_id)
+        .where(
+            m.project_id == p.id,
+            m.user_id == member.user_id,
+            m.status == "active",
+        )
+        .exists()
+    )
+    return select(p.id, p.name, p.org_id).where(
+        p.org_id == member.org_id,
+        or_(p.created_by == member.user_id, active),
     )
+
+
+async def find_visible(conn, member, project_id):
+    query = visible_projects(member).where(
+        projects.c.id == project_id
+    )
+    return (await conn.execute(query)).mappings().first()
+
+
+async def visible_to(conn, member, *, page, search):
+    p = projects.c
+    rows = visible_projects(member)
+    if term := search.strip():
+        rows = rows.where(p.name.icontains(term, autoescape=True))
+
+    count = select(func.count()).select_from(rows.subquery())
+    items = (
+        rows.order_by(p.name, p.id)
+        .offset((page - 1) * 20)
+        .limit(20)
+    )
+    total = await conn.scalar(count)
+    results = await conn.execute(items)
+    return {
+        "items": list(results.mappings()),
+        "total": total,
+        "page": page,
+    }"#),
    ],
};

pub(super) const JOBS: Section = Section {
    title: "Keep queued work with its project",
    narration: "Sam asks IaCGenie to prepare a comparison for a North deployment. The queue is busy, so Sam switches to South while the request waits. Five minutes later a worker starts the comparison. There is no browser attached to that worker and the last team Sam visited has nothing to do with the job.

**What travels with the job**

Save the organization, project, deployment and requesting account together when the server accepts the request. Pass the saved job ID to the queue. A retry should pick up the same inputs even if the user has since opened another review. The job record also gives the activity page a stable link to show while the worker is waiting.

Look up the requesting account’s current membership when the worker starts. Sam might have left North in those five minutes. Check project access again before reading a snapshot. If either check fails, mark the job unavailable and finish without sending results to the requester. Retrying an unavailable job every minute would only keep a dead entry in the queue.

A slow comparison may finish after a membership change. Check again before publishing the result. The browser will also need normal project access to download a completed comparison. A job ID in a notification should be enough to find a result and insufficient to open it by itself.

**Two copies of the same result**

The comparison service uses a short-lived cache for the summary and object storage for the full report. Give both the same organization and project prefix. Include the deployment and the saved input revision so a second review of an edited plan gets a fresh result.

Write the report first. Once storage confirms the write, record its location and mark the job complete. Populate the cache last. A failed cache write costs an extra read on the next visit, while a cached success pointing to a missing object sends the reviewer to a broken page.

For the upgrade, let old cache entries expire. Keep existing report locations on their original deployment records. The download handler can reach them after checking access to the parent deployment. This avoids copying every historical report in the middle of an installation upgrade.",
    questions: &[],
    files: &[
        edit("backend/services/comparisons.py", 74, r#"-    task = compare.delay(deployment.id, user.id)
-    return {"job": task.id}
+    job = await jobs.create(
+        conn,
+        org_id=member.org_id,
+        project_id=deployment.project_id,
+        deployment_id=deployment.id,
+        revision=deployment.revision,
+        requested_by=member.user_id,
+    )
+    await outbox.enqueue(conn, "compare", job.id)
+    return {"job": job.id}"#),
        edit("backend/workers/compare.py", 18, r#"-async def compare(deployment_id, user_id):
-    snapshot = await deployments.latest(deployment_id)
-    report = await render_report(snapshot)
-    await storage.put(f"reports/{deployment_id}", report)
-    await cache.set(deployment_id, report.summary)
-    await notify(user_id, deployment_id)
+async def resolve_access(job):
+    members = await memberships_for(job.requested_by, job.org_id)
+    if not members:
+        return None
+    member = members[0]
+    async with org_scope(member) as conn:
+        project = await projects.find_visible(
+            conn, member, job.project_id
+        )
+        return member if project else None
+
+
+async def compare(job_id):
+    job = await jobs.claim(job_id)
+    if job is None:
+        return
+    member = await resolve_access(job)
+    if member is None:
+        return await jobs.unavailable(job.id)
+
+    async with org_scope(member) as conn:
+        snapshot = await deployments.at_revision(
+            conn, job.project_id, job.deployment_id, job.revision
+        )
+    if snapshot is None:
+        return await jobs.unavailable(job.id)
+
+    report = await render_report(snapshot)
+    member = await resolve_access(job)
+    if member is None:
+        return await jobs.unavailable(job.id)
+
+    prefix = report_prefix(job)
+    path = f"{prefix}/comparison.json"
+    await storage.put(path, report.as_bytes())
+
+    async with org_scope(member) as conn:
+        await jobs.complete(conn, job.id, path)
+        await notifications.ready(
+            conn,
+            org_id=member.org_id,
+            user_id=member.user_id,
+            project_id=job.project_id,
+            job_id=job.id,
+        )
+
+    try:
+        await cache.set(f"{prefix}/summary", report.summary, ttl=300)
+    except CacheUnavailable:
+        logger.info("Summary uncached for job %s", job.id)"#),
        edit("backend/utils/cache_keys.py", 1, r#"+from urllib.parse import quote
+
+
+def cache_key(org_id, namespace, *parts):
+    return "/".join(
+        quote(str(part), safe="")
+        for part in ("org", org_id, namespace, *parts)
+    )
+
+
+def report_prefix(job):
+    return cache_key(
+        job.org_id,
+        "reports",
+        job.project_id,
+        job.deployment_id,
+        job.revision,
+    )"#),
    ],
};
