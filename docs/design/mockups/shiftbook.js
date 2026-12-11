const shiftbook = [
  {
    id: 'frontend', parent: null, name: 'Frontend', type: 'Codebase', version: 8,
    brief: 'Give team members and managers a shared view of the working week.'
  },
  {
    id: 'routes', parent: 'frontend', name: 'routes', type: 'Directory', version: 5,
    brief: 'Connect each page to its data and navigation actions.'
  },
  {
    id: 'welcome-route', parent: 'routes', name: 'WelcomeChecklist.tsx', type: 'File', version: 7,
    brief: 'Guide members through setup and open the schedule when they finish.',
    body: `export function WelcomeChecklist() {
  const { steps, complete } = useSetup()

  if (complete) return <Navigate to="/schedule" />
  return <ChecklistProgress steps={steps} />
}`,
    refs: ['welcome-screen', 'setup-policy', 'setup-hook', 'progress-ui']
  },
  {
    id: 'schedule-route', parent: 'routes', name: 'WeeklySchedule.tsx', type: 'File', version: 12,
    brief: 'Show the selected week in the team’s time zone.',
    body: `import { WeekGrid } from "../components/WeekGrid"
import { useSchedule } from "../hooks/useSchedule"

export function WeeklySchedule() {
  const schedule = useSchedule()

  if (!schedule) {
    return <p role="status">Loading schedule…</p>
  }

  const { days, shifts, timeZone, start, end } = schedule
  const date = new Intl.DateTimeFormat("en", {
    timeZone,
    month: "short",
    day: "numeric"
  })

  return (
    <main aria-label="Weekly schedule">
      <header className="week-heading">
        <h1>{date.formatRange(start, end)}</h1>
        <span>{timeZone}</span>
      </header>

      <WeekGrid days={days} shifts={shifts} />
    </main>
  )
}`,
    refs: ['schedule-screen', 'schedule-hook', 'week-ui']
  },
  {
    id: 'swaps-route', parent: 'routes', name: 'SwapRequests.tsx', type: 'File', version: 6,
    brief: 'Let members track the progress of a shift exchange.',
    body: `export function SwapRequests({ requests }) {
  return requests.map(request => (
    <SwapStatus key={request.id} status={request.status} />
  ))
}`,
    refs: ['swaps-screen', 'badge-ui']
  },
  {
    id: 'sign-in-route', parent: 'routes', name: 'SignIn.tsx', type: 'File', version: 3,
    brief: 'Choose the next page after a successful sign-in.',
    body: `export function SignIn({ session }) {
  if (!session) return <SignInForm />
  const path = session.needsSetup ? "/welcome" : "/schedule"
  return <Navigate to={path} />
}`,
    refs: ['session-service']
  },
  {
    id: 'ui', parent: 'frontend', name: 'components', type: 'Directory', version: 9,
    brief: 'Keep controls and state indicators consistent across pages.'
  },
  {
    id: 'progress-ui', parent: 'ui', name: 'ChecklistProgress.tsx', type: 'File', version: 4,
    brief: 'Show each setup step and whether the member has finished it.',
    body: `export function ChecklistProgress({ steps }) {
  return <ol>{steps.map(step => (
    <li key={step.id}>{step.label} {step.done && "✓"}</li>
  ))}</ol>
}`,
    refs: ['progress-design']
  },
  {
    id: 'card-ui', parent: 'ui', name: 'ShiftCard.tsx', type: 'File', version: 8,
    brief: 'Identify the person and hours assigned to a shift.',
    body: `export function ShiftCard({ shift }) {
  return <article>
    <strong>{shift.member}</strong>
    <span>{formatHours(shift)}</span>
  </article>
}`,
    refs: ['shift-card', 'hours-util']
  },
  {
    id: 'week-ui', parent: 'ui', name: 'WeekGrid.tsx', type: 'File', version: 10,
    brief: 'Group shifts by day while keeping empty days visible.',
    body: `export function WeekGrid({ days, shifts }) {
  return days.map(day => (
    <section key={day}>
      <h2>{day}</h2>
      {shifts.filter(s => s.day === day).map(s =>
        <ShiftCard key={s.id} shift={s} />
      )}
    </section>
  ))
}`,
    refs: ['card-ui', 'week-design']
  },
  {
    id: 'badge-ui', parent: 'ui', name: 'SwapStatus.tsx', type: 'File', version: 3,
    brief: 'Display the outcome of a swap request in words.',
    body: `export function SwapStatus({ status }) {
  return <span data-status={status}>{status}</span>
}`,
    refs: ['swap-status']
  },
  {
    id: 'hooks', parent: 'frontend', name: 'hooks', type: 'Directory', version: 4,
    brief: 'Share data loading and update logic across pages.'
  },
  {
    id: 'setup-hook', parent: 'hooks', name: 'useSetup.ts', type: 'File', version: 5,
    brief: 'Load the signed-in member’s saved steps.',
    body: `export function useSetup() {
  const steps = useMember().setupSteps
  return { steps, complete: steps.every(step => step.done) }
}`,
    refs: ['setup-service']
  },
  {
    id: 'schedule-hook', parent: 'hooks', name: 'useSchedule.ts', type: 'File', version: 6,
    brief: 'Fetch the week selected in the calendar.',
    body: `export function useSchedule() {
  const week = useSelectedWeek()
  return useQuery(["schedule", week], () => loadWeek(week)).data
}`,
    refs: ['week-service']
  },
  {
    id: 'utils', parent: 'frontend', name: 'utils', type: 'Directory', version: 3,
    brief: 'Format schedule data for display.'
  },
  {
    id: 'hours-util', parent: 'utils', name: 'format-hours.ts', type: 'File', version: 2,
    brief: 'Format the start and end times in the team’s time zone.',
    body: `export function formatHours({ start, end, timeZone }) {
  const clock = new Intl.DateTimeFormat("en", {
    timeZone, timeStyle: "short"
  })
  return clock.formatRange(start, end)
}`,
    refs: ['time-spec']
  },

  {
    id: 'backend', parent: null, name: 'Backend', type: 'Codebase', version: 6,
    brief: 'Keep membership, schedules and swap requests consistent across devices.'
  },
  {
    id: 'members-api', parent: 'backend', name: 'members', type: 'Directory', version: 7,
    brief: 'Manage team membership and setup progress.'
  },
  {
    id: 'setup-policy', parent: 'members-api', name: 'onboarding-policy.ts', type: 'File', version: 3,
    brief: 'Decide which members need setup at sign-in.',
    body: `export function needsSetup(member: Member) {
  return !member.setupComplete
}`,
    refs: ['setup-spec']
  },
  {
    id: 'setup-service', parent: 'members-api', name: 'save-progress.ts', type: 'File', version: 4,
    brief: 'Record a completed step for the current member.',
    body: `export async function saveProgress(memberId, step) {
  await steps.upsert({ memberId, step, done: true })
  return steps.forMember(memberId)
}`,
    refs: ['setup-policy']
  },
  {
    id: 'session-service', parent: 'members-api', name: 'session.ts', type: 'File', version: 6,
    brief: 'Return the active team and setup state for each signed-in member.',
    body: `export function sessionFor(member: Member) {
  return {
    teamId: member.teamId,
    needsSetup: needsSetup(member)
  }
}`,
    refs: ['setup-policy', 'returning-spec']
  },
  {
    id: 'schedule-api', parent: 'backend', name: 'scheduling', type: 'Directory', version: 8,
    brief: 'Serve draft and published schedules to the right team members.'
  },
  {
    id: 'publish-service', parent: 'schedule-api', name: 'publish-schedule.ts', type: 'File', version: 9,
    brief: 'Make a complete draft available to the team.',
    body: `export async function publish(schedule, manager) {
  assertManager(manager, schedule.teamId)
  validateShifts(schedule.shifts)
  return schedules.publish(schedule.id)
}`,
    refs: ['publish-spec', 'shift-validator']
  },
  {
    id: 'week-service', parent: 'schedule-api', name: 'load-week.ts', type: 'File', version: 7,
    brief: 'Return the latest published schedule for a team and week.',
    body: `export function loadWeek(teamId, week) {
  return schedules.findPublished({ teamId, week })
}`,
    refs: ['time-spec', 'publish-service']
  },
  {
    id: 'shift-validator', parent: 'schedule-api', name: 'validate-shifts.ts', type: 'File', version: 4,
    brief: 'Check the start, end and assignee before publication.',
    body: `export function validateShifts(shifts: Shift[]) {
  for (const shift of shifts) {
    if (!shift.memberId) throw Error("Assign this shift")
    if (shift.end <= shift.start) throw Error("Check shift times")
  }
}`,
    refs: ['publish-spec']
  },
  {
    id: 'swaps-api', parent: 'backend', name: 'shift-swaps', type: 'Directory', version: 5,
    brief: 'Track a proposed exchange through its final decision.'
  },
  {
    id: 'swap-service', parent: 'swaps-api', name: 'approve-swap.ts', type: 'File', version: 5,
    brief: 'Apply an approved exchange to both shifts together.',
    body: `export function approveSwap(request, manager) {
  assertManager(manager, request.teamId)
  assertAccepted(request)
  return shifts.exchange(request.from, request.to)
}`,
    refs: ['swap-spec']
  },
  {
    id: 'swap-request', parent: 'swaps-api', name: 'request-swap.ts', type: 'File', version: 3,
    brief: 'Create a request for two eligible shifts on the same team.',
    body: `export function requestSwap(from, to) {
  assertEligible(from, to)
  return swaps.create({ from, to, status: "Pending" })
}`,
    refs: ['swap-eligibility']
  },
  {
    id: 'swap-cancel', parent: 'swaps-api', name: 'cancel-swap.ts', type: 'File', version: 2,
    brief: 'Let a member withdraw an undecided request.',
    body: `export function cancelSwap(request, member) {
  assertRequester(request, member)
  assertPending(request)
  return swaps.cancel(request.id)
}`,
    refs: ['swap-spec']
  },

  {
    id: 'design', parent: null, name: 'Design', type: 'Design library', version: 5,
    brief: 'Define how members see work hours, approvals and next steps.'
  },
  {
    id: 'screens', parent: 'design', name: 'Screens', type: 'Screen library', version: 4,
    brief: 'Describe the main tasks and states on each page.'
  },
  {
    id: 'welcome-screen', parent: 'screens', name: 'Welcome checklist', type: 'Screen', version: 5,
    brief: 'Help members see which setup steps remain.',
    body: 'Show the checklist to every team member after sign-in.\n\nOpen the first unfinished step. Keep completed steps visible so members can review their answers.\n\nWhen the last step is complete, open the weekly schedule.',
    refs: ['setup-spec', 'returning-spec']
  },
  {
    id: 'schedule-screen', parent: 'screens', name: 'Weekly schedule', type: 'Screen', version: 9,
    brief: 'Help members find their next shift at a glance.',
    body: 'Open the current week with today in view. Keep the date range and team time zone visible as members scroll.\n\nIf the manager has yet to publish the week, show the date of the last available schedule.',
    refs: ['publish-spec', 'time-spec']
  },
  {
    id: 'swaps-screen', parent: 'screens', name: 'Swap requests', type: 'Screen', version: 4,
    brief: 'Make each pending decision easy to find.',
    body: 'Put requests awaiting the viewer’s response first. Show both shift times and the name of the other member before offering a decision.',
    refs: ['swap-spec']
  },
  {
    id: 'availability-screen', parent: 'screens', name: 'Availability', type: 'Screen', version: 2,
    brief: 'Let members set recurring hours for each weekday.',
    body: 'List days in the team’s week order. Members can add several time ranges to a day or mark the whole day unavailable.',
    refs: ['availability-spec']
  },
  {
    id: 'components', parent: 'design', name: 'Components', type: 'Component library', version: 7,
    brief: 'Define reusable visual patterns for Shiftbook.'
  },
  {
    id: 'progress-design', parent: 'components', name: 'Checklist progress', type: 'Component', version: 3,
    brief: 'Distinguish finished steps from the one in progress.',
    body: 'Pair a check mark with each finished step. Keep the current step expanded and place its save action after the last field.',
    refs: ['welcome-screen']
  },
  {
    id: 'shift-card', parent: 'components', name: 'Shift card', type: 'Component', version: 6,
    brief: 'Keep shift assignments legible in a busy week.',
    body: 'Lead with the member’s name and put the time range on a separate line. Include the end date when a shift crosses midnight.',
    refs: ['schedule-screen']
  },
  {
    id: 'week-design', parent: 'components', name: 'Week grid', type: 'Component', version: 4,
    brief: 'Give each day a predictable position in the schedule.',
    body: 'Align the seven day headings above their shifts. Pin the headings while scrolling and highlight the current date.',
    refs: ['schedule-screen']
  },
  {
    id: 'swap-status', parent: 'components', name: 'Swap status', type: 'Component', version: 3,
    brief: 'Indicate who needs to act on a request.',
    body: 'Use a short text label for each state. For pending requests, name the member or manager whose response is needed.',
    refs: ['swaps-screen']
  },

  {
    id: 'product', parent: null, name: 'Product', type: 'Product', version: 5,
    brief: 'Help teams agree on a weekly schedule and handle changes.'
  },
  {
    id: 'onboarding', parent: 'product', name: 'Member onboarding', type: 'Feature', version: 3,
    brief: 'Guide new members through setup and let returning members skip onboarding.',
    body: 'A new member needs a profile and working hours before a manager can assign shifts. Returning members already have an active team and schedule.'
  },
  {
    id: 'setup-spec', parent: 'onboarding', name: 'Setup requirements', type: 'Specification', version: 4,
    brief: 'Define who completes setup and what information they provide.',
    body: 'Every team member must complete setup before opening the weekly schedule.\n\nAsk members to confirm their name, choose a time zone and set their availability.\n\nSave each step so members can resume setup after signing out.'
  },
  {
    id: 'returning-spec', parent: 'onboarding', name: 'Returning members', type: 'Specification', version: 2,
    brief: 'Recognize existing members when they sign in again.',
    body: 'Treat a member with an active team membership and a completed profile as returning. Keep their team, saved availability and assigned shifts across sessions.'
  },
  {
    id: 'scheduling', parent: 'product', name: 'Shift scheduling', type: 'Feature', version: 6,
    brief: 'Let managers prepare and publish a week of shifts.',
    body: 'Managers work on a draft while members continue to see the last published schedule.'
  },
  {
    id: 'publish-spec', parent: 'scheduling', name: 'Publishing rules', type: 'Specification', version: 7,
    brief: 'Define when a manager can publish a draft.',
    body: 'Require a team member and a valid time range for every shift. Once all shifts pass these checks, a manager can publish the selected week in one update.'
  },
  {
    id: 'time-spec', parent: 'scheduling', name: 'Time zones', type: 'Specification', version: 3,
    brief: 'Keep shift dates consistent for members in different locations.',
    body: 'Show all shifts in the team’s time zone. Place overnight shifts on the day they start and display both dates.'
  },
  {
    id: 'availability-spec', parent: 'scheduling', name: 'Member availability', type: 'Specification', version: 3,
    brief: 'Record when each team member can work.',
    body: 'Members can save multiple time ranges per day. Changing availability affects future drafts and leaves published shifts in place.'
  },
  {
    id: 'swaps', parent: 'product', name: 'Shift swaps', type: 'Feature', version: 4,
    brief: 'Let two members exchange assigned shifts with manager approval.',
    body: 'Both members see the proposed exchange before the manager makes a final decision.'
  },
  {
    id: 'swap-spec', parent: 'swaps', name: 'Swap approval rules', type: 'Specification', version: 5,
    brief: 'Define who can approve or withdraw an exchange.',
    body: 'The requester can withdraw a pending swap. Once the other member accepts, a manager can approve the exchange. Update both assignments together.',
    refs: ['swap-eligibility']
  },
  {
    id: 'swap-eligibility', parent: 'swaps', name: 'Eligible shifts', type: 'Specification', version: 2,
    brief: 'Limit swap requests to shifts that both members can work.',
    body: 'Both shifts must belong to the same team and start in the future. Reject a swap that overlaps either member’s other assignments.'
  },

  {
    id: 'tests', parent: null, name: 'Tests', type: 'Codebase', version: 4,
    brief: 'Check member and manager workflows before a release.'
  },
  {
    id: 'unit', parent: 'tests', name: 'unit', type: 'Directory', version: 3,
    brief: 'Check individual policy decisions with small examples.'
  },
  {
    id: 'setup-tests', parent: 'unit', name: 'onboarding.test.ts', type: 'File', version: 5,
    brief: 'Check that a new member starts setup.',
    body: `it("starts setup for a new member", () => {
  const member = newMember({ setupComplete: false })
  expect(needsSetup(member)).toBe(true)
})`,
    refs: ['setup-policy']
  },
  {
    id: 'shift-tests', parent: 'unit', name: 'shifts.test.ts', type: 'File', version: 3,
    brief: 'Reject a shift that ends when it starts.',
    body: `it("rejects an empty shift", () => {
  const shift = makeShift({ start: noon, end: noon })
  expect(() => validateShifts([shift])).toThrow("Check shift times")
})`,
    refs: ['shift-validator']
  },
  {
    id: 'integration', parent: 'tests', name: 'integration', type: 'Directory', version: 2,
    brief: 'Exercise the full path from a user action to a saved result.'
  },
  {
    id: 'publish-tests', parent: 'integration', name: 'publish.test.ts', type: 'File', version: 6,
    brief: 'Check that a published week reaches team members.',
    body: `it("shows the latest published shifts", async () => {
  await publish(draft, manager)
  const week = await loadWeek(draft.teamId, draft.week)
  expect(week.shifts).toEqual(draft.shifts)
})`,
    refs: ['publish-service', 'week-service']
  },
  {
    id: 'swap-tests', parent: 'integration', name: 'swaps.test.ts', type: 'File', version: 3,
    brief: 'Verify that both members receive their new shifts.',
    body: `it("exchanges both assignments", async () => {
  await approveSwap(acceptedRequest, manager)
  expect(await assignees()).toEqual([secondMember, firstMember])
})`,
    refs: ['swap-service']
  },

  {
    id: 'config', parent: null, name: 'Configuration', type: 'Directory', version: 2,
    brief: 'Share build and test settings across the project.'
  },
  {
    id: 'typescript', parent: 'config', name: 'tsconfig.json', type: 'File', version: 3,
    brief: 'Type-check the client and server using the same rules.',
    body: `{
  "compilerOptions": {
    "strict": true,
    "target": "ES2022",
    "jsx": "react-jsx"
  }
}`
  },
  {
    id: 'vitest', parent: 'config', name: 'vitest.config.ts', type: 'File', version: 2,
    brief: 'Find the unit and integration test suites.',
    body: `export default defineConfig({
  test: { include: ["tests/**/*.test.ts"] }
})`
  },
  {
    id: 'vite', parent: 'config', name: 'vite.config.ts', type: 'File', version: 4,
    brief: 'Build the web client from the frontend directory.',
    body: `export default defineConfig({
  root: "frontend",
  plugins: [react()]
})`
  }
]

function changedLine(id, before, match) {
  const {body} = shiftbook.find(item => item.id === id);
  const after = body.split('\n').find(line => line.includes(match)).trim();
  return {id, before, after};
}

const gitHistory = {
  main: [
    {
      hash: '8cd40b7', subject: 'Use the team time zone', author: 'Mira', when: '35m ago',
      changes: [changedLine('hours-util', 'timeStyle: "short"', 'timeStyle')]
    },
    {
      hash: '3d69a12', subject: 'Reject zero-length shifts', author: 'Alex', when: '2h ago',
      changes: [
        changedLine('shift-validator', 'if (shift.end < shift.start) throw Error("Check shift times")', 'shift.end'),
        changedLine('shift-tests', 'const shift = makeShift({ start: noon, end: dawn })', 'makeShift')
      ]
    },
    {
      hash: 'caa6281', subject: 'Hide unpublished schedules', author: 'Alex', when: '5h ago',
      changes: [changedLine('week-service', 'return schedules.find({ teamId, week })', 'findPublished')]
    },
    {
      hash: '91e53c0', subject: 'Mark completed setup steps', author: 'Mira', when: 'Yesterday',
      changes: [changedLine('progress-ui', '<li key={step.id}>{step.label}</li>', 'step.done')]
    },
    {
      hash: '265db53', subject: 'Cache schedules by week', author: 'Kai', when: '2 days ago',
      changes: [changedLine('schedule-hook', 'return useQuery(["schedule"], () => loadWeek(week)).data', 'useQuery')]
    },
    {
      hash: 'fbc844f', subject: 'Enable strict type checks', author: 'Kai', when: '3 days ago',
      changes: [changedLine('typescript', '"strict": false,', '"strict"')]
    }
  ],
  'shift-swaps': [
    {
      hash: '457dc18', subject: 'Show swap status in words', author: 'Mira', when: '12m ago',
      changes: [changedLine('badge-ui', 'return <span data-status={status} />', 'data-status')]
    },
    {
      hash: 'b5268df', subject: 'Require both members to agree', author: 'Alex', when: '1h ago',
      changes: [changedLine('swap-service', 'assertPending(request)', 'assertAccepted')]
    }
  ]
};
gitHistory['shift-swaps'].push(...gitHistory.main.slice(1));
