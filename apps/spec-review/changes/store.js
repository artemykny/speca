import { readFileSync, mkdirSync, renameSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { randomUUID } from 'node:crypto'

const directory = fileURLToPath(new URL('../../../.speca-review/', import.meta.url))

export function feedbackStore(folder = directory) {
  const file = join(folder, 'feedback.json')
  function read() {
    try { return JSON.parse(readFileSync(file, 'utf8')) }
    catch (error) {
      if (error.code === 'ENOENT') return { version: null, reviews: {} }
      throw error
    }
  }
  return async (req, res, next) => {
    if (req.url !== '/api/change-review') return next()
    res.setHeader('Content-Type', 'application/json')
    res.setHeader('Cache-Control', 'no-store')
    function reply(status, data) {
      res.statusCode = status
      res.end(JSON.stringify(data))
    }
    if (req.headers['x-speca-review'] !== '1' ||
        (req.headers.origin && req.headers.origin !== 'http://' + req.headers.host)) return reply(403)
    try {
      if (req.method === 'GET') return reply(200, read())
      if (req.method !== 'PUT') return reply(405)
      let body = ''
      req.setEncoding('utf8')
      for await (const chunk of req) {
        body += chunk
        if (body.length > 4_000_000) return reply(413)
      }
      const { version, reviews } = JSON.parse(body)
      if (!reviews || typeof reviews !== 'object' || Array.isArray(reviews) ||
          Object.keys(reviews).some(id => !/^[A-Z]\d+$/.test(id))) return reply(400)
      if (version !== read().version) return reply(409)
      const update = { version: randomUUID(), reviews }
      mkdirSync(folder, { recursive: true })
      const tmp = file + '.' + update.version
      writeFileSync(tmp, JSON.stringify(update, null, 2) + '\n', { mode: 0o600 })
      renameSync(tmp, file)
      reply(200, { version: update.version })
    } catch (error) {
      reply(error instanceof SyntaxError ? 400 : 500)
    }
  }
}
