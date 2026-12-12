import test from 'node:test'
import assert from 'node:assert/strict'
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs'
import { join } from 'node:path'
import { tmpdir } from 'node:os'
import { Readable } from 'node:stream'
import { feedbackStore } from './store.js'

async function request(store, body, origin = 'http://127.0.0.1:4177') {
  const req = Object.assign(Readable.from(body ? [JSON.stringify(body)] : []), {
    method: body ? 'PUT' : 'GET', url: '/api/change-review',
    headers: { origin, host: '127.0.0.1:4177', 'x-speca-review': '1' },
  })
  const res = { setHeader() {}, end(text) { if (text) this.data = JSON.parse(text) } }
  await store(req, res)
  return res
}

test('feedback survives restart and a stale tab cannot replace it', async t => {
  const folder = mkdtempSync(join(tmpdir(), 'speca-review-'))
  t.after(() => rmSync(folder, { recursive: true }))
  const store = feedbackStore(folder)
  const { version } = (await request(store)).data
  const reviews = { W02: { status: 'Approved', note: 'Keep both cases' } }
  assert.equal((await request(store, { version, reviews })).statusCode, 200)
  assert.equal((await request(store, { version, reviews: {} })).statusCode, 409)
  const saved = (await request(feedbackStore(folder))).data
  assert.deepEqual(saved.reviews, reviews)
  assert.deepEqual(JSON.parse(readFileSync(join(folder, 'feedback.json'))), saved)
  assert.deepEqual(readdirSync(folder), ['feedback.json'])
})

test('the feedback store rejects other origins and invalid change IDs', async t => {
  const folder = mkdtempSync(join(tmpdir(), 'speca-review-'))
  t.after(() => rmSync(folder, { recursive: true }))
  const store = feedbackStore(folder)
  assert.equal((await request(store, null, 'https://example.org')).statusCode, 403)
  assert.equal((await request(store, { version: null, reviews: { random: {} } })).statusCode, 400)
  assert.deepEqual(readdirSync(folder), [])
})
