import React, { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import {
  ArrowLeft, ArrowRight, Check, ChevronRight, CircleCheck, MessageSquare, PanelLeft, X,
} from 'lucide-react'
import '@fontsource-variable/geist'
import './style.css'
import { specs } from './specs'
import { useReview } from './review'
import Sidebar from './Sidebar'
import { Inspector, Reader } from './Reader'

const mobile = window.matchMedia('(max-width: 800px)')
const current = () => specs.find(item => encodeURI(item.id) === location.hash.slice(1)) || specs[0]

function App() {
  const [spec, setSpec] = useState(current)
  const [sidebar, setSidebar] = useState(!mobile.matches)
  const [panel, setPanel] = useState(null)
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState('All specs')
  const search = useRef(null)
  const review = useReview(spec)
  const done = review.reviewed(spec)
  const count = review.count(spec)
  const matches = specs.filter(item => {
    if (filter === 'Reviewed' && !review.reviewed(item)) return false
    if (filter === 'Unreviewed' && review.reviewed(item)) return false
    if (filter === 'With notes' && !review.count(item)) return false
    return item.search.includes(query.trim().toLowerCase())
  })
  const index = specs.indexOf(spec)
  const previous = matches.findLast(item => specs.indexOf(item) < index)
  const next = matches.find(item => specs.indexOf(item) > index)
  const position = matches.indexOf(spec)
  const counter = position < 0
    ? matches.length + (matches.length === 1 ? ' match' : ' matches')
    : `${position + 1} of ${matches.length}`

  function clearFilters() {
    setQuery('')
    setFilter('All specs')
  }

  function go(item) {
    if (!item) return
    location.hash = encodeURI(item.id)
    if (mobile.matches) setSidebar(false)
  }

  useEffect(() => {
    const navigate = () => {
      setSpec(current())
      setPanel(null)
    }
    const resize = () => setSidebar(!mobile.matches)
    window.addEventListener('hashchange', navigate)
    mobile.addEventListener('change', resize)
    return () => {
      window.removeEventListener('hashchange', navigate)
      mobile.removeEventListener('change', resize)
    }
  }, [])

  useEffect(() => {
    document.title = spec.label + ' · Speca review'
  }, [spec])

  useEffect(() => {
    function shortcut(event) {
      if (event.key === 'Escape') {
        if (panel) setPanel(null)
        else if (mobile.matches) setSidebar(false)
      }
      if (event.target.matches('input, textarea, select') || event.metaKey || event.ctrlKey || event.altKey) return
      if (event.key === '/') {
        event.preventDefault()
        setPanel(null)
        setSidebar(true)
        requestAnimationFrame(() => search.current?.focus())
      }
      if (panel || (sidebar && mobile.matches) || event.target.closest('.markdown')) return
      if (event.key === 'ArrowLeft') go(previous)
      if (event.key === 'ArrowRight') go(next)
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  })

  return <div className="app">
    {sidebar && <>
      <button aria-label="Dismiss sidebar" className="backdrop nav-backdrop" onClick={() => setSidebar(false)} />
      <Sidebar {...{ spec, review, matches, query, filter, setQuery, setFilter, clearFilters, search, go }}
        close={() => setSidebar(false)} />
    </>}
    <main>
      <header>
        {!sidebar && <button className="icon" title="Show sidebar" onClick={() => setSidebar(true)}><PanelLeft size={18} /></button>}
        <div className="crumbs">
          <span>Specifications</span><ChevronRight size={14} />
          <span>{spec.group}</span><ChevronRight size={14} />
          <strong title={spec.path.slice(1)}>{spec.label}</strong>
        </div>
        <button className="outline notes" aria-label="Notes" aria-pressed={!!panel && !panel.url}
          onClick={() => setPanel(panel && !panel.url ? null : { note: '' })}>
          <MessageSquare /><span>Notes</span>{count > 0 && <b>{count}</b>}
        </button>
        <button className="primary" aria-pressed={done} onClick={review.toggle}>
          {done ? <><CircleCheck />Reviewed</> : <><Check />Mark reviewed</>}
        </button>
      </header>
      {!review.saved && <div role="alert">Browser storage unavailable. Export your review before closing.</div>}
      <div className="workspace">
        <div className="scroll" key={spec.id}>
          <Reader {...{ spec, review, setPanel }} />
        </div>
        {panel && <>
          <button aria-label="Dismiss panel" className="backdrop panel-backdrop" onClick={() => setPanel(null)} />
          <Inspector {...{ spec, panel, setPanel, review }} />
        </>}
      </div>
      <footer>
        <button disabled={!previous} title={previous?.label} onClick={() => go(previous)}><ArrowLeft />Previous</button>
        {query || filter !== 'All specs'
          ? <button className="clear" onClick={clearFilters} title="Clear filters">{counter}<X size={14} /></button>
          : <span>{counter}</span>}
        <button disabled={!next} title={next?.label} onClick={() => go(next)}>Next spec<ArrowRight /></button>
      </footer>
    </main>
  </div>
}

const root = createRoot(document.getElementById('root'))
if (location.pathname.replace(/\/$/, '') === '/changes') {
  const { default: ChangeReview } = await import('./changes/ChangeReview')
  root.render(<ChangeReview />)
} else {
  root.render(specs.length ? <App /> : <p>No specifications found in docs/specification.</p>)
}
