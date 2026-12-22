use super::{Section, edit};

pub(super) const SWITCH: Section = Section {
    title: "Clear the old project immediately",
    narration: "Start the switch to South while North’s Production deployment is on screen. For an instant the new organization name could sit above the old deployment, with its Approve button still active. Even if the server would reject the request, Sam has seen the wrong evidence under the new team’s name.

Make the first change in the browser synchronous. Replace the organization ID, clear the project and its actions, and empty the project list together. The router should close the deployment panel as soon as the project disappears. Show South in the top bar with the project control disabled until the first page is ready.

**The first request can finish last**

Consider three visits in quick succession. North starts loading, Sam chooses South, then a colleague calls about North and Sam switches back. A request that began on the first visit to North may arrive after the one from the third visit. Comparing the organization IDs would accept both responses.

Give each visit its own request number. Check that number before changing the project list, handling a failure or clearing the loading state. Give a retry a fresh number too. A slow failure can otherwise replace a perfectly good list with an error screen.

An organization switch also breaks the connection between a search and its results. Clear the query, current page and total together. When typing within the same team, preserve the current project as the search changes. A reviewer should be able to look for another project without closing an unfinished comparison until they actually choose a result.

**Where to come back**

Use the address to restore a tab after a refresh. On a fresh visit with no organization in the address, select the only available organization automatically. When several are available, wait for a choice. The last organization used in another tab gives us little evidence about where Sam wants to work now.

If the saved address names a team Sam can no longer open, clear the selection and say that access changed. Offer the available teams. Redirecting straight into the only remaining one could lead Sam to mistake South’s Production project for the North deployment in the original link.",
    questions: &[],
    files: &[
        edit("frontend/store/useAppStore.ts", 151, r#" export const useAppStore = create<AppState>((set, get) => ({
+  orgs: [],
+  currentOrgId: null,
   currentProjectId: null,
   projects: [],
-  loading: false,
-  listProjects: async () => {
-    set({ loading: true })
+  projectActions: [],
+  requestId: 0,
+  search: '',
+  page: 1,
+  total: 0,
+  status: 'idle',
+  error: null,
+
+  start: async (route) => {
+    const requestId = get().requestId + 1
+    set({
+      requestId,
+      orgs: [],
+      currentOrgId: null,
+      currentProjectId: null,
+      projectActions: [],
+      projects: [],
+      status: 'starting',
+      error: null,
+    })
     try {
-      const projects = await api.listProjects()
-      set({ projects })
-      const last = localStorage.getItem('project')
-      if (last && projects.some(p => p.id === last)) {
-        set({ currentProjectId: last })
+      const orgs = await api.listOrganizations()
+      if (get().requestId !== requestId) return
+      set({ orgs, status: 'idle' })
+      if (route.orgId) {
+        if (!orgs.some(org => org.id === route.orgId)) {
+          set({ error: 'Access to this organization changed.' })
+          return
+        }
+        await get().switchOrg(route.orgId, route.projectId)
+      } else if (orgs.length === 1) {
+        await get().switchOrg(orgs[0].id)
       }
-    } finally {
-      set({ loading: false })
+    } catch {
+      if (get().requestId !== requestId) return
+      set({ status: 'failed', error: 'Could not load organizations.' })
     }
   },
-  selectProject: (id) => {
-    localStorage.setItem('project', id)
-    set({ currentProjectId: id })
+
+  switchOrg: async (orgId, projectId = null) => {
+    set({
+      currentOrgId: orgId,
+      currentProjectId: null,
+      projectActions: [],
+      projects: [],
+      total: 0,
+      search: '',
+      page: 1,
+      status: 'loading',
+      error: null,
+    })
+    await get().loadPage(1, '', projectId)
+  },
+
+  loadPage: async (page, search, restoreId = null) => {
+    const orgId = get().currentOrgId
+    if (!orgId) return
+    const requestId = get().requestId + 1
+    set({ requestId, page, search, status: 'loading', error: null })
+    try {
+      const [result, project] = await Promise.all([
+        api.listProjects(orgId, { page, search }),
+        restoreId ? api.project(orgId, restoreId) : null,
+      ])
+      if (get().requestId !== requestId) return
+      set({
+        projects: result.items,
+        total: result.total,
+        status: 'ready',
+        ...(project && {
+          currentProjectId: project.id,
+          projectActions: project.actions,
+        }),
+      })
+    } catch (error) {
+      if (get().requestId !== requestId) return
+      set({
+        projects: [],
+        total: 0,
+        status: 'failed',
+        error: projectError(error),
+      })
+    }
+  },
+
+  searchProjects: (query) => get().loadPage(1, query),
+
+  retry: () => {
+    const { page, search } = get()
+    return get().loadPage(page, search)
   },
 }))"#),
        edit("frontend/services/orgService.ts", 1, r#"+import { get } from './client'
+import type { Org, Page, Project } from './types'
+
+export function listOrganizations() {
+  return get<Org[]>('/organizations')
+}
+
+export function listProjects(
+  orgId: string,
+  options: { page: number, search: string },
+) {
+  const query = new URLSearchParams({
+    page: String(options.page),
+    search: options.search,
+  })
+  const org = encodeURIComponent(orgId)
+  return get<Page<Project>>(
+    '/organizations/' + org + '/projects?' + query,
+  )
+}"#),
    ],
};

pub(super) const PICKER: Section = Section {
    title: "Keep both names in view",
    narration: "The organization belongs directly before the project in the top bar. That order matches the decision a reviewer makes. It also keeps the destination visible when the navigation sidebar is closed or a large deployment plan takes over most of the window.

Give the organization name the same place in the layout for a person who belongs to only one team. Render it as text once the team is active. A menu with a single item invites the user to go looking for another organization. Keep the picker available when someone has to recover from a link to a team they have left.

**Four ways to have no project**

- While memberships load, reserve space for both names. Flashing an invitation prompt here would imply an account problem on every slow connection.
- With no memberships, explain where an invitation comes from. Offer a way to check again after accepting a link in another tab.
- With a team selected and no visible projects, name the team in the message. Give members who can create projects an action to do so and viewers a way to contact an administrator.
- When the request fails, keep the selected organization and offer Retry. A blank project list would suggest that the team had removed Sam’s access.

On a narrow screen, shorten the project label first. Show both full names again in the deployment review heading, where there is room to wrap. A keyboard user tabbing through the controls should hear Organization followed by Project, even if the labels happen to contain exactly the same word.",
    questions: &[],
    files: &[
        edit("frontend/layout/TopBar.tsx", 57, r#"   <WorkspaceControls>
-    <ProjectDropdown />
+    <OrgSwitcher />
+    {currentOrgId && (
+      <ProjectDropdown
+        aria-label="Project"
+        disabled={status !== 'ready'}
+        items={projects}
+        labelFor={p => p.name + ' · ' + shortId(p.id)}
+        onSearch={searchProjects}
+      />
+    )}
   </WorkspaceControls>"#),
        edit("frontend/layout/OrgSwitcher.tsx", 1, r#"+export function OrgSwitcher() {
+  const { orgs, currentOrgId, status } = useAppStore()
+  const navigate = useNavigate()
+
+  if (status === 'starting') return <OrgPlaceholder />
+  if (!orgs.length) return null
+  if (orgs.length === 1 && currentOrgId === orgs[0].id) {
+    return <span>{orgs[0].name}</span>
+  }
+
+  return (
+    <Select
+      aria-label="Organization"
+      placeholder="Choose an organization"
+      value={currentOrgId ?? ''}
+      options={orgs.map(({ id, name }) => ({
+        value: id, label: name,
+      }))}
+      onValueChange={id => navigate(orgPath(id))}
+    />
+  )
+}
+
+export function WorkspaceLanding() {
+  const state = useAppStore()
+  const route = useWorkspaceRoute()
+  const org = state.orgs.find(o => o.id === state.currentOrgId)
+
+  if (state.status === 'starting') return <Loading />
+  if (state.error) {
+    return (
+      <LoadError
+        message={state.error}
+        onRetry={org ? state.retry : () => state.start(route)}
+      />
+    )
+  }
+  if (!state.orgs.length) {
+    return <InvitationNotice onRefresh={() => state.start(route)} />
+  }
+  if (!org) return <p>Choose an organization to see its projects.</p>
+  if (state.status === 'loading') return <Loading label={org.name} />
+  if (state.search && !state.total) {
+    return <EmptySearch onClear={() => state.searchProjects('')} />
+  }
+  if (!state.total) {
+    return (
+      <section>
+        <h2>No projects available in {org.name}</h2>
+        {org.role === 'viewer'
+          ? <ContactAdmin org={org} />
+          : <NewProject org={org} />}
+      </section>
+    )
+  }
+  return <ProjectList org={org} />
+}"#),
    ],
};

pub(super) const ROSTER: Section = Section {
    title: "Show who is still waiting",
    narration: "The administrator who sent Sam the invitation needs to answer two questions at a glance. Did the message leave the server? Has Sam actually joined? A single list sorted by email makes those questions harder to answer because an address can appear while its invitation is still waiting for delivery.

Put pending invitations above the roster and show the offered role, delivery state and expiry beside the address. Use the time of the most recent send for the delivery details. The original creation time still belongs in the activity view, where it helps explain how long someone has been waiting.

**Let the server settle the result**

When the administrator chooses Resend, disable the actions on that row while the request runs. Leave the other rows available. Reload the pending and active lists together on completion. Sam could accept the offer between the administrator reading the row and pressing the button. In that case the most useful result is Sam’s new place in the roster.

Before revoking an invitation, name the recipient and organization in the confirmation. When the request succeeds, return keyboard focus to the next pending entry or to the invitation button if the list is empty. A success message alone leaves a keyboard user searching for their position after a row disappears.

**Edit a role in place**

Show the current role as text to people who cannot change it. For administrators who can, constrain the choices to the roles the server returned for that person. Keep a failed edit in the row with the saved role still visible and the explanation immediately below it.

Key the whole panel by organization. Switching from South to North while a role editor is open should discard the local draft and dismiss its confirmation. Otherwise an address shared by the two teams could make the pending edit appear to follow the administrator into the wrong roster.",
    questions: &[],
    files: &[
        edit("frontend/pages/TeamManagementPage.tsx", 35, r#"-export function TeamManagementPage() {
-  const { members, invite, changeRole } = useTeam()
+export function TeamManagementPage({ org }: { org: Org }) {
+  return <OrganizationMembers key={org.id} org={org} />
+}
+
+function OrganizationMembers({ org }: { org: Org }) {
+  const { members, invitations, refresh, api } = useRoster(org.id)
+  const [busy, setBusy] = useState<Set<string>>(new Set())
+  const [errors, setErrors] = useState<Record<string, string>>({})
+  const focus = useRosterFocus()
+
+  async function submit(id: string, send: () => Promise<void>) {
+    setBusy(prev => new Set(prev).add(id))
+    setErrors(prev => ({ ...prev, [id]: '' }))
+    try {
+      await send()
+    } catch (error) {
+      setErrors(prev => ({ ...prev, [id]: describe(error) }))
+    } finally {
+      try {
+        await refresh()
+      } finally {
+        setBusy(prev => {
+          const next = new Set(prev)
+          next.delete(id)
+          return next
+        })
+      }
+    }
+  }
+
   return (
-    <TeamTable
-      members={members}
-      onInvite={invite}
-      onChangeRole={changeRole}
-    />
+    <section>
+      <h1>Members of {org.name}</h1>
+      {api.canInvite && (
+        <InviteButton ref={focus.invite} org={org} onSent={refresh} />
+      )}
+      {invitations.length > 0 && (
+        <section>
+          <h2>Pending invitations</h2>
+          {invitations.map((offer, index) => (
+            <InvitationRow
+              key={offer.id}
+              ref={focus.row(offer.id)}
+              invitation={offer}
+              busy={busy.has(offer.id)}
+              error={errors[offer.id]}
+              onResend={() => submit(offer.id, () => api.resend(offer))}
+              onRevoke={async () => {
+                if (!await confirmRevoke(org.name, offer.email)) return
+                focus.afterRemoval(offer.id, invitations[index + 1]?.id)
+                await submit(offer.id, () => api.revoke(offer.id))
+              }}
+            />
+          ))}
+        </section>
+      )}
+      <h2>Current members</h2>
+      {members.map(person => (
+        <MemberRow key={person.id} person={person}>
+          {person.allowedRoles.length ? (
+            <RoleEditor
+              saved={person.role}
+              choices={person.allowedRoles}
+              busy={busy.has(person.id)}
+              error={errors[person.id]}
+              onSave={role => submit(
+                person.id, () => api.changeRole(person.id, role)
+              )}
+            />
+          ) : <RoleLabel role={person.role} />}
+        </MemberRow>
+      ))}
+    </section>
   )
 }"#),
    ],
};

pub(super) const BROWSER: Section = Section {
    title: "Replay a slow switch",
    narration: "A quick tour of the picker on a development laptop will probably show three successful switches. To see the case that matters, take control of when each response arrives. Give the first visit a promise the test can resolve, finish the other two visits normally and only then return the oldest list.

Use Production as the display name for both projects. A test that checks only the label would pass with the wrong project on screen. Compare the selected organization, the project IDs and the actions available to the reviewer. Change the data on the second visit to North so an old North response is distinguishable from a current one.

Run the sequence again with a rejected first request. The most recent list should remain usable. Then reverse the outcome. A failure on the current visit should leave a retry action visible even if a successful response arrives from the team Sam left.

**One check outside the store**

Render the top bar with the deployment view and a real in-memory router. Start on an approval screen and pause the next organization request. In that interval, look for the old project name and the approval button. Both should already be gone. A test that waits for the second organization to finish loading would miss the only moment when the wrong deployment could appear under its name.",
    questions: &[],
    files: &[
        edit("frontend/tests/orgSwitch.test.ts", 36, r#"-it('loads the project list', async () => {
-  api.listProjects.mockResolvedValue([north])
-  await store.getState().listProjects()
-  expect(store.getState().projects).toHaveLength(1)
+const north = { id: 'n1', name: 'Production' }
+const south = { id: 's1', name: 'Production' }
+const archived = { id: 'n0', name: 'Production' }
+
+function page(project: Project) {
+  return { items: [project], page: 1, total: 1 }
+}
+
+it.each(['success', 'failure'])(
+  'ignores a late %s from the first visit to North',
+  async outcome => {
+    const first = deferred<Page<Project>>()
+    api.listProjects
+      .mockReturnValueOnce(first.promise)
+      .mockResolvedValueOnce(page(south))
+      .mockResolvedValueOnce(page(north))
+
+    const pending = store.getState().switchOrg('north')
+    await store.getState().switchOrg('south')
+    expect(store.getState().projects).toEqual([south])
+    await store.getState().switchOrg('north')
+    if (outcome === 'success') first.resolve(page(archived))
+    else first.reject(new Error('Timed out'))
+    await pending
+
+    expect(store.getState()).toMatchObject({
+      currentOrgId: 'north',
+      currentProjectId: null,
+      projectActions: [],
+      projects: [north],
+      status: 'ready',
+      error: null,
+    })
+  },
+)
+
+it('retries the failed visit in the selected team', async () => {
+  const first = deferred<Page<Project>>()
+  api.listProjects
+    .mockReturnValueOnce(first.promise)
+    .mockRejectedValueOnce(new Error('Timed out'))
+    .mockResolvedValueOnce(page(south))
+
+  const pending = store.getState().switchOrg('north')
+  await store.getState().switchOrg('south')
+  first.resolve(page(north))
+  await pending
+
+  expect(store.getState().status).toBe('failed')
+  expect(store.getState().projects).toEqual([])
+  await store.getState().retry()
+  expect(api.listProjects).toHaveBeenLastCalledWith(
+    'south', { page: 1, search: '' },
+  )
+  expect(store.getState().projects).toEqual([south])
 })"#),
        edit("frontend/tests/OrgSwitcher.test.tsx", 18, r#"+it('closes the old review before South responds', async () => {
+  const next = deferred<Page<Project>>()
+  const ui = await openReview({ org: 'north', project: north })
+  api.listProjects.mockReturnValueOnce(next.promise)
+  await ui.choose('Organization', 'South')
+
+  expect(screen.queryByText('Production')).toBeNull()
+  expect(screen.queryByRole('button', { name: 'Approve' })).toBeNull()
+  expect(screen.getByRole('combobox', { name: 'Project' }))
+    .toBeDisabled()
+
+  next.resolve(page(south))
+  await waitFor(() => {
+    expect(screen.getByRole('combobox', { name: 'Project' }))
+      .toBeEnabled()
+  })
+  expect(ui.currentProject()).toBeNull()
+})"#),
    ],
};
