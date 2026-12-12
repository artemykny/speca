import { useEffect, useRef, useState } from 'react'

async function request(payload) {
  const response = await fetch('/api/change-review', {
    headers: { 'X-Speca-Review': '1', 'Content-Type': 'application/json' },
    method: payload ? 'PUT' : 'GET',
    body: payload && JSON.stringify(payload),
  })
  if (!response.ok) throw new Error(response.status === 409
    ? 'Another tab saved feedback. Export this review before reloading.'
    : 'Cannot reach the local review file.')
  return response.json()
}

// Save in order and coalesce typing while a previous save is in flight.
export function useFeedback() {
  const [data, setData] = useState(null)
  const [error, setError] = useState('')
  const [saving, setSaving] = useState(false)
  const store = useRef({ busy: false, pending: null })
  useEffect(() => {
    request().then(({ reviews, version }) => {
      store.current.version = version
      setData(reviews)
    }).catch(err => setError(err.message))
    const warn = event => {
      if (!store.current.pending) return
      event.preventDefault()
      event.returnValue = true
    }
    window.addEventListener('beforeunload', warn)
    return () => window.removeEventListener('beforeunload', warn)
  }, [])

  async function save() {
    const state = store.current
    if (state.busy) return
    state.busy = true
    setSaving(true)
    setError('')
    try {
      while (state.pending) {
        const reviews = state.pending
        const result = await request({ version: state.version, reviews })
        state.version = result.version
        if (reviews === state.pending) state.pending = null
      }
    } catch (err) {
      setError(err.message)
    } finally {
      state.busy = false
      setSaving(false)
    }
  }

  function update(id, patch) {
    const next = { ...data, [id]: { ...data[id], ...patch } }
    setData(next)
    store.current.pending = next
    save()
  }
  return { data, error, saving, update, save }
}
