import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { globSync, readFileSync } from 'node:fs'
import test from 'node:test'
import { applyPatch, parsePatch } from 'diff'
import { checklist, compare, decision, patchFor, proposal, report } from './model.js'

const root = new URL('../../../', import.meta.url)
const read = path => readFileSync(new URL(path, root), 'utf8').replaceAll('\r\n', '\n')
const paths = pattern => globSync(pattern, { cwd: root })
const sources = Object.fromEntries(paths('docs/{product,specification}/**/*.md').map(path => [path, read(path)]))
const items = checklist(read('docs/changes.md'))
const directory = 'apps/spec-review/proposals/'

test('each checklist item has exactly one proposal and none are unlisted', () => {
  assert.ok(items.length)
  assert.deepEqual(paths(directory + '*.json').sort(), items.map(item => directory + item.id + '.json').sort())
})

function checkPatch(selection) {
  const files = compare(selection.flatMap(item => item.edits), sources)
  const input = patchFor(selection, sources)
  const patches = parsePatch(input)
  assert.equal(patches.length, files.length)
  for (const [index, file] of files.entries()) {
    assert.equal(patches[index].newFileName, 'b/' + file.path)
    assert.equal(applyPatch(file.before, patches[index]), file.after)
  }
  execFileSync('git', ['apply', '--check', '-'], { cwd: root, input })
}

test('each patch and the combined patch match their previews and apply to the docs', async () => {
  const proposals = []
  for (const item of items) {
    const change = await proposal(item, JSON.parse(read(directory + item.id + '.json')), sources)
    assert.ok(change.revision, item.id + ' ' + change.error)
    checkPatch([change])
    proposals.push(change)
  }
  checkPatch(proposals)
})

const path = 'docs/example.md'
const original = { [path]: 'One\nTwo\nThree\n' }
const edit = (before, after = 'Updated') => ({ path, before, after })

test('edits must match unique, non-overlapping lines in the original document', () => {
  assert.throws(() => compare([edit('Tw')], original), /exactly once/)
  assert.throws(() => compare([edit('One')], { [path]: 'One\nOne\n' }), /exactly once/)
  assert.throws(() => compare([edit('One\nTwo'), edit('Two\nThree')], original), /Overlapping/)
  assert.throws(() => compare([edit('One'), edit('Updated', 'Final')], original), /exactly once/)
})

test('a revised proposal requires fresh approval', async () => {
  const version = after => proposal({ id: 'W02' }, { title: 'Update setup', edits: [edit('One', after)] }, original)
  const first = await version('First')
  const entry = { revision: first.revision, status: 'Approved' }
  assert.equal(decision(await version('First'), entry), 'Approved')
  assert.equal(decision(await version('Revised'), entry), 'Pending')
})

test('Markdown feedback includes the decision, note, location and quoted selection', () => {
  const item = { id: 'W02', title: 'Update setup', revision: 'r1', files: [{ path }] }
  const comment = { path, revision: 'r1', side: 'new', start: 2, end: 3, quote: 'Two\nThree', text: 'Keep both lines.' }
  const entry = { status: 'Changes requested', revision: 'r1', note: 'Check setup.', comments: [comment] }
  const text = report([item], { W02: entry })
  assert.ok(text.includes('## W02 Update setup\n\nChanges requested'))
  assert.ok(text.includes('Check setup.'))
  assert.ok(text.includes('### docs/example.md · Proposed L2–3\n\n> Two\n> Three\n\nKeep both lines.'))
})
