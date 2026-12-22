use super::{Question, Section, SuggestedAnswer, edit};

pub(super) const ROLES: Section = Section {
    title: "Separate team and project roles",
    narration: "South wants Sam to review a proposed deployment. North already lets Sam approve changes. When the two projects appear in adjacent tabs, the same person should have a different set of actions in each. The organization role and the project assignment answer different parts of that decision.

**Who manages people**

Owners choose other owners and administrators. Administrators can invite members and viewers and change a member into a viewer. Members can create a project. Viewers can open projects they have been given and inspect their history. Put these choices in a single place so the server can explain which actions to show on the Members page.

**Who can change a deployment**

Check the project assignment first. An organization administrator may maintain the roster without belonging to the team that runs Production. If that administrator follows a Production link, the same project visibility rule applies as for everyone else.

Within a visible project, a viewer can read a deployment even when an older project record still lists them as an approver. A member can approve only if the project grants that ability. This lets South make a contractor read-only for a week without editing every project assignment individually.

The browser needs the outcome for the selected project. Return the allowed actions with the project detail response. A disabled approval control can then say whether the reviewer needs a different project assignment or a different organization role. Repeat the check on submission, since a page can stay open through several changes to the roster.

**Protect the last owner**

Two owners can each decide to step down on the same afternoon. Reading the owner count and saving the edit in separate transactions would let both see a count of two. Lock the organization before reading its roster and hold that lock through the role change. Each edit then observes the result of the previous one.

If only one owner remains, explain who must act next. That owner can promote another member and retry. Keep the existing selection in the role editor so the person can complete the transfer without starting over.",
    questions: &[Question {
        id: "owner-recovery",
        topic: "Owner recovery",
        text: "Who can restore access if the only owner is locked out?",
        choices: &[
            SuggestedAnswer {
                title: "Support staff",
                text: "Support verifies the owner’s identity and emails a one-time link.",
            },
            SuggestedAnswer {
                title: "A recovery contact",
                text: "A member chosen by the owner in advance can approve recovery.",
            },
            SuggestedAnswer {
                title: "Two administrators",
                text: "Two administrators must approve the same recovery request.",
            },
        ],
    }],
    files: &[
        edit("backend/services/permissions.py", 1, r#"+from enum import StrEnum
+
+
+class Role(StrEnum):
+    OWNER = "owner"
+    ADMIN = "admin"
+    MEMBER = "member"
+    VIEWER = "viewer"
+
+
+ASSIGNABLE = {
+    Role.OWNER: frozenset(Role),
+    Role.ADMIN: {Role.MEMBER, Role.VIEWER},
+    Role.MEMBER: set(),
+    Role.VIEWER: set(),
+}
+
+
+def may_change_role(actor, current_role, new_role):
+    allowed = ASSIGNABLE[actor.role]
+    return current_role in allowed and new_role in allowed
+
+
+def project_actions(member, assignment):
+    if assignment is None:
+        return set()
+    actions = {"project.read", "deployment.read"}
+    if member.role == Role.VIEWER:
+        return actions
+    if assignment.can_edit:
+        actions.add("project.edit")
+    if assignment.can_approve:
+        actions.add("deployment.approve")
+    return actions"#),
        edit("backend/routers/members.py", 81, r#"-@router.patch("/members/{user_id}")
-async def update_role(user_id, body, admin=Depends(require_admin)):
-    return await users.set_role(user_id, body.role)
+@router.patch("/organizations/{org_id}/members/{user_id}")
+async def update_role(
+    user_id: str,
+    body: RoleEdit,
+    member=Depends(current_membership),
+):
+    async with org_scope(member) as conn:
+        org_id = member.org_id
+        await orgs.lock(conn, org_id)
+        actor = await roster.require(conn, org_id, member.user_id)
+        target = await roster.require(conn, org_id, user_id)
+        if not may_change_role(actor, target.role, body.role):
+            raise HTTPException(403, "Role change unavailable")
+        if target.role == body.role:
+            return target
+
+        if target.role == Role.OWNER:
+            count = await roster.owner_count(conn, org_id)
+            if count == 1:
+                raise HTTPException(
+                    409, "Choose another owner before stepping down."
+                )
+
+        updated = await roster.change_role(
+            conn, org_id, user_id, body.role
+        )
+        await audit.record(
+            conn, actor, "member.role_changed", "member", user_id,
+            before=target.role, after=updated.role,
+        )
+        return updated"#),
        edit("backend/routers/approvals.py", 242, r#"-    if user.role != "admin":
-        raise HTTPException(403, "Administrator required")
-    return await approvals.submit(deployment_id, user.id)
+    async with org_scope(member) as conn:
+        access = await deployments.require_visible(
+            conn, member, deployment_id
+        )
+        allowed = project_actions(member, access.assignment)
+        if "deployment.approve" not in allowed:
+            raise HTTPException(403, "Approval unavailable")
+        return await approvals.submit(
+            conn, access.deployment.id, member.user_id
+        )"#),
    ],
};

pub(super) const INVITATIONS: Section = Section {
    title: "Send one invitation per address",
    narration: "South’s administrator enters Sam’s email, chooses Viewer and presses Send. The mail service takes several seconds to respond. The administrator clicks again, then refreshes the Members page to see whether either attempt worked. They should find one pending invitation with a clear delivery state and an explicit way to send another message.

Give each pending invitation a stable ID. A person looking at the roster can use it to inspect delivery attempts, revoke the invitation or explain to a colleague which message to open. The link in the email has a shorter life. Every intentional resend replaces it.

**A second click**

Normalize the address using the same routine as sign-in. Look for an existing membership before creating an invitation. Sending mail to someone already on the roster is particularly confusing when their current role differs from the one selected in the form. Take the administrator to that person’s row, where a role change is a separate decision.

Reserve one pending row for each organization and normalized address. Two administrators can submit the same address at nearly the same instant, so enforce this in the database. Return the existing row to the second caller. Keep the original role and the original delivery time. An accidental second click should leave the first message usable.

**A deliberate resend**

Keep the recipient and role fixed during a resend. Issue a new link that expires in seven days, replace the earlier link and record who requested the new message. To offer a different role, revoke the pending invitation and create another. That keeps the words the recipient reads in the email consistent with the decision the server will apply.

Expired invitations can remain visible while an administrator decides what to do. A new send to that address closes the expired record first, freeing the pending slot. Preserve the old row so the activity page can account for the original offer.

**When mail is unavailable**

Commit the invitation before contacting the mail service. If delivery fails, mark that attempt as failed and let the administrator resend from the roster. A retry of the original form submission should still find the same invitation. Keep a delivery number on each attempt so a late response from the previous send cannot turn a newer success into a failure.

Name South and the offered role in the subject and body. Sam may receive an invitation from North on the same day. In a crowded inbox the organization name is the one detail that distinguishes the two messages before either link is opened.",
    questions: &[Question {
        id: "invite-reminder",
        topic: "Invitation reminders",
        text: "Should we send a reminder before an invitation expires?",
        choices: &[
            SuggestedAnswer {
                title: "Remind the invitee one day before",
                text: "Email the original link 24 hours before expiry if the invitation is still pending.",
            },
            SuggestedAnswer {
                title: "Leave reminders to the team",
                text: "Skip automatic email. An administrator can resend the invitation from the roster.",
            },
        ],
    }],
    files: &[
        edit("backend/migrations/versions/045_invitations.py", 1, r#"+from alembic import op
+
+revision = "045"
+down_revision = "044"
+
+
+def upgrade():
+    op.execute("""
+        CREATE TABLE invitations (
+            id UUID PRIMARY KEY,
+            org_id UUID NOT NULL REFERENCES organizations(id),
+            email TEXT NOT NULL,
+            role TEXT NOT NULL CHECK (role IN ('member', 'viewer')),
+            invited_by VARCHAR(255) NOT NULL REFERENCES users(id),
+            token_digest TEXT NOT NULL UNIQUE,
+            attempt INT NOT NULL DEFAULT 1,
+            delivery TEXT NOT NULL DEFAULT 'sending',
+            created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
+            expires_at TIMESTAMPTZ NOT NULL,
+            accepted_at TIMESTAMPTZ,
+            revoked_at TIMESTAMPTZ,
+            CHECK (accepted_at IS NULL OR revoked_at IS NULL)
+        )
+    """)
+    op.execute("""
+        CREATE UNIQUE INDEX ux_pending_org_email
+        ON invitations (org_id, email)
+        WHERE accepted_at IS NULL AND revoked_at IS NULL
+    """)"#),
        edit("backend/services/invitations.py", 32, r#"-async def invite(user, address, role):
-    invitation = await invitations.create(user.id, address, role)
-    await email.send_invitation_email(address, invitation.url)
-    return invitation
+async def send(member, address, role, *, resend_id=None):
+    address = normalize_email(address)
+    if role not in (Role.VIEWER, Role.MEMBER):
+        raise HTTPException(422, "Choose Member or Viewer")
+
+    async with org_scope(member) as conn:
+        org_id = member.org_id
+        await orgs.lock(conn, org_id)
+        actor = await roster.require(conn, org_id, member.user_id)
+        if role not in ASSIGNABLE[actor.role]:
+            raise HTTPException(403, "Invitations unavailable")
+
+        existing = await roster.by_email(conn, org_id, address)
+        if existing:
+            raise AlreadyMember(existing.user_id)
+
+        pending = await invitations.pending_for_update(
+            conn, org_id, address
+        )
+        if resend_id is not None:
+            if pending is None or pending.id != resend_id:
+                raise HTTPException(409, "Invitation closed")
+            if pending.role != role:
+                raise HTTPException(409, "Role has changed")
+        elif pending:
+            if pending.expires_at > utc_now():
+                return pending.public()
+            await invitations.close(conn, org_id, pending.id)
+            pending = None
+
+        token = new_invitation_token()
+        expires = utc_now() + timedelta(days=7)
+        if pending:
+            invitation = await invitations.replace_link(
+                conn,
+                org_id=org_id,
+                invitation_id=pending.id,
+                token_digest=digest(token),
+                expires_at=expires,
+                attempt=pending.attempt + 1,
+                delivery="sending",
+            )
+            action = "invitation.resent"
+        else:
+            invitation = await invitations.create(
+                conn,
+                org_id=org_id,
+                email=address,
+                role=role,
+                invited_by=actor.user_id,
+                token_digest=digest(token),
+                expires_at=expires,
+            )
+            action = "invitation.created"
+        await audit.record(
+            conn, actor, action, "invitation", invitation.id
+        )
+
+    try:
+        await email.send_invitation_email(
+            to=address,
+            organization=member.name,
+            role=invitation.role,
+            url=invitation_url(token),
+            expires=expires,
+        )
+        delivery = "sent"
+    except MailUnavailable:
+        delivery = "failed"
+
+    async with org_scope(member) as conn:
+        await conn.execute(
+            text("""
+                UPDATE invitations SET delivery = :delivery
+                WHERE org_id = :org AND id = :id
+                  AND attempt = :attempt
+                  AND accepted_at IS NULL AND revoked_at IS NULL
+            """),
+            {
+                "delivery": delivery,
+                "org": org_id,
+                "id": invitation.id,
+                "attempt": invitation.attempt,
+            },
+        )
+        return await invitations.public(conn, org_id, invitation.id)"#),
        edit("backend/templates/invitation.txt", 1, r#"-Join a project on IaCGenie
+Join {{ organization }} as a {{ role }}

-Your team has invited you to collaborate.
+{{ organization }} invited you to IaCGenie.
+Sign in with {{ to }} to review the invitation.
+
+Your role will be {{ role }}. A project owner can add you
+to individual projects once you join the organization.

 {{ url }}
+
+This link expires on {{ expires | date_utc }}.
+If you received several invitations for this team,
+open the newest one."#),
    ],
};

pub(super) const JOIN: Section = Section {
    title: "Accept a place on the team",
    narration: "Sam opens the message from South on a laptop signed in with a personal account. The first page should give Sam a chance to change accounts. Opening a link is also something a mail preview service can do. Save the decision to join for a button on that page.

Show the organization, role and expiry once the signed-in account matches the invitation. Let Sam decline by closing the page. A different account sees a prompt to switch to the address that received the invitation. Preserve the link through that sign-in and return to the same decision.

**Two tabs, one decision**

The accept button submits the link to the server. Find the pending invitation for the verified email and mark it accepted in one database statement. Include the expiry and revocation tests in that statement. An administrator may have withdrawn the invitation since Sam opened the page.

Use the returned row to add the membership and write the activity entry in the same transaction. If the membership insert fails, rolling back the transaction makes the link usable again. If Sam already joined through a project invitation, keep the role on the existing membership. An old email should never undo a role change an administrator made in person.

One of two simultaneous submissions will find the invitation already closed. Give that tab a way back to the organization list. Sam can see South there after the first request succeeds, even if its response was lost.

**The first minute in South**

Open South’s project list after acceptance. At this point it may be empty. Tell Sam that they have joined the organization and that a project owner can add them to Production. Keeping the two steps visible helps an administrator distinguish a completed invitation from a missing project assignment when Sam asks for help.",
    questions: &[],
    files: &[
        edit("backend/repositories/invitations.py", 98, r#"-async def accept(conn, token):
-    row = await find_invitation_by_token(conn, token)
-    if row and row.accepted_at is None:
-        await mark_accepted(conn, row.id)
-        return row
+async def claim(conn, token, verified_email):
+    query = text("""
+        UPDATE invitations
+        SET accepted_at = now()
+        WHERE token_digest = :digest AND email = :email
+          AND accepted_at IS NULL
+          AND revoked_at IS NULL
+          AND expires_at > now()
+          AND EXISTS (
+              SELECT 1 FROM organizations AS o
+              WHERE o.id = invitations.org_id
+                AND o.archived_at IS NULL
+          )
+        RETURNING id, org_id, role
+    """)
+    result = await conn.execute(query, {
+        "digest": digest(token),
+        "email": normalize_email(verified_email),
+    })
+    return result.mappings().first()
+
+
+async def revoke(conn, member, invitation_id):
+    result = await conn.execute(
+        text("""
+            UPDATE invitations SET revoked_at = now()
+            WHERE id = :id AND org_id = :org
+              AND accepted_at IS NULL AND revoked_at IS NULL
+            RETURNING id
+        """),
+        {"id": invitation_id, "org": member.org_id},
+    )
+    if result.first() is None:
+        raise HTTPException(409, "Invitation closed")
+    await audit.record(
+        conn, member, "invitation.revoked", "invitation", invitation_id
+    )"#),
        edit("backend/routers/orgs.py", 52, r#"+@router.post("/invitations/accept")
+async def accept_invitation(
+    body: InvitationLink,
+    user=Depends(verified_account),
+):
+    async with engine.begin() as conn:
+        offer = await invitations.claim(conn, body.token, user.email)
+        if offer is None:
+            raise HTTPException(409, "Invitation unavailable")
+        await conn.execute(
+            text("""
+                INSERT INTO org_memberships (org_id, user_id, role)
+                VALUES (:org, :user, :role)
+                ON CONFLICT (org_id, user_id) DO NOTHING
+            """),
+            {"org": offer.org_id, "user": user.id, "role": offer.role},
+        )
+        member = await roster.require(conn, offer.org_id, user.id)
+        await audit.record(
+            conn, member, "invitation.accepted", "invitation", offer.id
+        )
+        return {"org_id": member.org_id, "role": member.role}"#),
    ],
};

pub(super) const ACTIVITY: Section = Section {
    title: "Keep a history for each team",
    narration: "A week after Sam joins, South asks who gave the new reviewer permission to approve deployments. The invitation said Viewer. The Members page now says Member. An operator needs to reconstruct what happened between those two points without drawing conclusions from the current roster.

Record the organization on the event when it happens. A role edit carries the previous and new roles, the account that made the edit and the account it affected. An invitation event points to the invitation record. This gives the operator a sequence they can follow even if Sam later leaves South or changes email.

**Read an old installation carefully**

The existing log has an actor, a resource type and a resource ID. Some entries point straight at a project. Others identify a deployment, and a few only mention a person. Match projects first, then reach deployments through the project they belong to. Use the migration connection that can read the complete set of projects during this step.

Leave events with no reliable match unassigned. Sam’s membership in two organizations makes a guess based on account ID particularly dangerous. A historical entry about a former client could appear in the activity feed of a new one. Retain the unassigned records in the installation export so operators can still inspect the evidence they had before upgrading.

**Read the activity page**

Show the newest records first and break ties with the event ID. When the operator opens the next page, use the time and ID of the last row as the boundary. A new invitation arriving between requests will then appear on the next refresh without shifting an already visible row onto page two.

Limit the organization feed to owners and administrators. Resolve account names at display time and keep the recorded ID available when an account has since been deleted. In the detail view use the role values stored with the event. Looking up today’s role for an old change would erase precisely the distinction the operator came to investigate.",
    questions: &[],
    files: &[
        edit("backend/migrations/versions/046_audit_org.py", 1, r#"+from alembic import op
+
+revision = "046"
+down_revision = "045"
+
+
+def upgrade():
+    op.execute("ALTER TABLE audit_logs ADD COLUMN org_id UUID")
+    op.execute("""
+        UPDATE audit_logs AS log SET org_id = p.org_id
+        FROM projects AS p
+        WHERE log.org_id IS NULL
+          AND log.resource_type = 'project'
+          AND log.resource_id = p.id
+    """)
+    op.execute("""
+        UPDATE audit_logs AS log SET org_id = p.org_id
+        FROM deployments AS d
+        JOIN projects AS p
+          ON p.org_id = d.org_id AND p.id = d.project_id
+        WHERE log.org_id IS NULL
+          AND log.resource_type = 'deployment'
+          AND log.resource_id = d.id
+    """)
+    op.execute("""
+        CREATE INDEX ix_audit_org_time
+        ON audit_logs (org_id, created_at DESC, id DESC)
+    """)"#),
        edit("backend/services/audit.py", 26, r#"-async def log_action(actor, action, resource_id):
-    await write_event(
-        user_id=actor.id,
-        action=action,
-        resource_id=resource_id,
+async def record(conn, actor, action, kind, key, **details):
+    await conn.execute(
+        audit_logs.insert().values(
+            id=new_event_id(),
+            org_id=actor.org_id,
+            user_id=actor.user_id,
+            action=action,
+            resource_type=kind,
+            resource_id=str(key),
+            details=details,
+            created_at=func.now(),
+        )
     )
+
+
+async def activity(conn, member, cursor=None):
+    if member.role not in (Role.OWNER, Role.ADMIN):
+        raise HTTPException(403, "Administrator access required")
+    log = audit_logs.c
+    rows = select(audit_logs).where(log.org_id == member.org_id)
+    if cursor:
+        rows = rows.where(
+            tuple_(log.created_at, log.id)
+            < tuple_(cursor.created_at, cursor.id)
+        )
+    rows = rows.order_by(log.created_at.desc(), log.id.desc())
+    result = await conn.execute(rows.limit(51))
+    items = list(result.mappings())
+    return {
+        "items": items[:50],
+        "next": event_cursor(items[49]) if len(items) > 50 else None,
+    }"#),
    ],
};
