import { useEffect, useState } from 'react'
import { specs } from './specs'

const key = 'speca:review:v1'

function read() {
  try {
    return JSON.parse(localStorage.getItem(key)) || {}
  } catch {
    return {}
  }
}

export function useReview(spec) {
  const [data, setData] = useState(read)
  const [saved, setSaved] = useState(true)
  useEffect(() => {
    const sync = event => { if (event.key === key) setData(read()) }
    window.addEventListener('storage', sync)
    return () => window.removeEventListener('storage', sync)
  }, [])

  const current = data[spec.id] || {}
  const updated = current.revision && current.revision !== spec.revision
  const reviewed = item => data[item.id]?.revision === item.revision
  const notes = item => data[item.id]?.notes || {}
  const count = item => Object.values(notes(item)).filter(note => note.trim()).length

  function update(patch) {
    const next = { ...data, [spec.id]: { ...current, ...patch } }
    setData(next)
    try {
      localStorage.setItem(key, JSON.stringify(next))
      setSaved(true)
    } catch {
      setSaved(false)
    }
  }

  function download() {
    const lines = ['# Speca review', '']
    for (const item of specs) {
      lines.push(`- [${reviewed(item) ? 'x' : ' '}] ${item.path.slice(1)}`)
    }
    for (const [id, entry] of Object.entries(data)) {
      const written = Object.entries(entry.notes || {}).filter(([, note]) => note.trim())
      if (!written.length) continue
      lines.push('', '## ' + id)
      for (const [name, note] of written) {
        lines.push('', '### ' + (name || 'General notes'), '', note.trim())
      }
    }
    const link = document.createElement('a')
    link.href = URL.createObjectURL(new Blob([lines.join('\n') + '\n'], { type: 'text/markdown' }))
    link.download = 'speca-review.md'
    link.click()
    setTimeout(() => URL.revokeObjectURL(link.href), 1000)
  }

  return {
    reviewed, count, saved, updated, download,
    toggle: () => update({ revision: reviewed(spec) ? null : spec.revision }),
    notes: notes(spec),
    write: (name, value) => update({ notes: { ...notes(spec), [name]: value } }),
  }
}
