import { createTwoFilesPatch, diffLines, diffWordsWithSpace } from 'diff'

export function checklist(text) {
  let group
  const items = []
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith('## ')) group = line.slice(3)
    const match = line.match(/^- \[[ xX]\] \*\*([A-Z]\d+)\.\*\* (.+)$/)
    if (!match) continue
    const [, id, description] = match
    items.push({ id, group, description: description.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1') })
  }
  return items
}

// Resolve all edits against the same source, including when several approvals
// affect one document. Never search for an anchor in another change's output.
export function compare(edits, sources) {
  const files = []
  for (const [path, changes] of Object.entries(Object.groupBy(edits, edit => edit.path))) {
    const before = sources[path]
    if (!before) throw new Error('Missing document ' + path)
    const original = '\n' + before
    const spans = changes.map(edit => {
      const match = '\n' + edit.before + '\n'
      const start = original.indexOf(match)
      if (!edit.before || start < 0 || start !== original.lastIndexOf(match)) {
        throw new Error('The original lines no longer match exactly once in ' + path)
      }
      if (typeof edit.after !== 'string' || edit.before === edit.after) throw new Error('Invalid replacement in ' + path)
      return { start, end: start + edit.before.length + 1, replacement: edit.after ? edit.after + '\n' : '' }
    }).sort((a, b) => a.start - b.start)
    let cursor = 0, after = ''
    for (const { start, end, replacement } of spans) {
      if (start < cursor) throw new Error('Overlapping proposals in ' + path)
      after += before.slice(cursor, start) + replacement
      cursor = end
    }
    after += before.slice(cursor)
    let old = 0, next = 0, added = 0, removed = 0
    const rows = []
    for (const part of diffLines(before, after)) {
      if (part.added) added += part.count
      if (part.removed) removed += part.count
      for (const text of part.value.replace(/\n$/, '').split('\n')) {
        rows.push({ text, old: part.added ? null : ++old, next: part.removed ? null : ++next,
          kind: part.added ? 'add' : part.removed ? 'del' : 'same' })
      }
    }
    // Emphasize word edits in similar lines without marking entire rewrites.
    const deleted = []
    for (const row of rows) {
      if (row.kind === 'same') deleted.length = 0
      if (row.kind === 'del') deleted.push(row)
      if (row.kind !== 'add' || !deleted.length) continue
      const previous = deleted.shift()
      if (!row.text || !previous.text) continue
      const words = diffWordsWithSpace(previous.text, row.text)
      if (words.reduce((n, w) => n + (w.added || w.removed ? 0 : w.value.length), 0) <
          Math.min(previous.text.length, row.text.length) * .45) continue
      previous.words = words.filter(w => !w.added)
      row.words = words.filter(w => !w.removed)
    }
    files.push({ path, before, after, rows, added, removed })
  }
  return files
}

export function patchFor(items, sources) {
  return compare(items.flatMap(item => item.edits), sources).map(file => {
    const a = 'a/' + file.path, b = 'b/' + file.path
    return 'diff --git ' + a + ' ' + b + '\n' +
      createTwoFilesPatch(a, b, file.before, file.after).replace(/^=+\n/, '')
  }).join('')
}

export async function proposal(item, input, sources) {
  try {
    if (!input?.title || !input.edits?.length) throw new Error('No proposal available for ' + item.id)
    const files = compare(input.edits, sources)
    const content = JSON.stringify([item.description, files.map(({ path, before, after }) => [path, before, after])])
    const hash = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(content))
    const revision = Array.from(new Uint8Array(hash), byte => byte.toString(16).padStart(2, '0')).join('')
    return { ...item, title: input.title, edits: input.edits, files, revision }
  } catch (error) {
    return { ...item, title: input?.title || item.description, files: [], error: error.message }
  }
}

export function decision(item, entry) {
  return item.revision && entry?.revision === item.revision ? entry.status : 'Pending'
}

export function lineLabel(comment) {
  const { side, start, end, endSide } = comment
  if (endSide && endSide !== side) {
    return (side === 'old' ? 'Original' : 'Proposed') + ' L' + start + ' – ' +
      (endSide === 'old' ? 'original' : 'proposed') + ' L' + end
  }
  return (side === 'old' ? 'Original' : 'Proposed') + ' L' + start + (end === start ? '' : '–' + end)
}

export function report(items, data) {
  const lines = ['# Speca change review']
  for (const item of items) {
    const entry = data[item.id]
    const status = decision(item, entry)
    if (!entry || (status === 'Pending' && !entry.note?.trim() && !entry.comments?.length && !entry.revision)) continue
    lines.push('', '## ' + item.id + ' ' + item.title, '', status)
    if (entry.revision && entry.revision !== item.revision) lines.push('Previous decision applies to an earlier revision.')
    for (const file of item.files) lines.push('- ' + file.path)
    if (entry.note?.trim()) lines.push('', entry.note.trim())
    for (const comment of entry.comments || []) {
      const stale = comment.revision !== item.revision
      lines.push('', '### ' + comment.path + ' · ' + lineLabel(comment) + (stale ? ' (earlier revision)' : '') +
        (comment.resolved ? ' (resolved)' : ''), '', '> ' + comment.quote.replaceAll('\n', '\n> '), '', comment.text)
    }
  }
  return lines.join('\n') + '\n'
}
