import React, { useEffect, useRef, useState } from 'react'
import {
  ArrowLeft, ArrowUpRight, BookOpen, ChevronDown, ChevronRight, ChevronsDownUp,
  ChevronsUpDown, MessageSquare, MessageSquarePlus, X,
} from 'lucide-react'
import { renderSource } from './specs'

function Markdown({ html }) {
  return <div className="markdown" dangerouslySetInnerHTML={{ __html: html }} />
}

export function Reader({ spec, review, setPanel }) {
  const [closed, setClosed] = useState([])
  const names = spec.scenarios.map(scenario => scenario.name)
  const collapsed = closed.length === names.length
  function toggle(name) {
    setClosed(closed.includes(name) ? closed.filter(n => n !== name) : [...closed, name])
  }

  if (spec.fallback) return <article><Markdown html={spec.fallback} /></article>
  return <article>
    <h1>{spec.title}</h1>
    {spec.sources.length > 0 && <div className="sources">
      <span><BookOpen />{spec.sources.length === 1 ? 'Source' : 'Sources'}</span>
      {spec.sources.map(({ label, url }) => <button key={url.href} title={url.pathname.slice(1)}
        onClick={() => setPanel({ url })}>{label}<ArrowUpRight size={14} /></button>)}
    </div>}
    {review.updated && <p className="changed">This spec has changed since your last review.</p>}
    <div className="scenario-tools">
      <h2>Scenarios <span>{names.length}</span></h2>
      <button onClick={() => setClosed(collapsed ? [] : names)}>
        {collapsed ? <><ChevronsUpDown />Expand all</> : <><ChevronsDownUp />Collapse all</>}
      </button>
    </div>
    {spec.scenarios.map(({ name, steps }) => {
      const open = !closed.includes(name)
      const written = review.notes[name]?.trim()
      return <section className="scenario" key={name}>
        <div className="scenario-head">
          <h3>
            <button aria-expanded={open} onClick={() => toggle(name)}>
              {open ? <ChevronDown size={18} /> : <ChevronRight size={18} />} {name}
            </button>
          </h3>
          <button className="icon" title={written ? 'Edit scenario note' : 'Add scenario note'}
            aria-label={`Notes on ${name}`} onClick={() => setPanel({ note: name })}>
            {written ? <MessageSquare className="has-notes" /> : <MessageSquarePlus size={17} />}
          </button>
        </div>
        {open && <div className="steps">
          {steps.map(({ kind, html }, index) => <div key={index} className="step">
            <span className={kind}>{kind}</span>
            <Markdown html={html} />
          </div>)}
        </div>}
      </section>
    })}
  </article>
}

export function Inspector({ spec, panel, setPanel, review }) {
  const body = useRef(null)
  const { url, note } = panel
  const html = url && renderSource(url.pathname)
  const fields = new Set(['', ...spec.scenarios.map(s => s.name), ...Object.keys(review.notes)])
  useEffect(() => {
    const root = body.current
    root.scrollTop = 0
    if (url) {
      const heading = document.getElementById(url.hash.slice(1))
      if (root.contains(heading)) heading.scrollIntoView({ block: 'start' })
    } else {
      const field = [...root.querySelectorAll('textarea')].find(input => input.name === note)
      field?.focus()
    }
  }, [panel])

  function followLink(event) {
    const link = event.target.closest('a')
    if (!link) return
    const next = new URL(link.getAttribute('href'), url)
    if (next.origin !== location.origin) return
    event.preventDefault()
    setPanel({ url: next, previous: panel })
  }

  return <aside className="inspector" aria-label={url ? 'Product source' : 'Review notes'}>
    <div className="inspector-head">
      {panel.previous && <button className="icon" title="Previous source" onClick={() => setPanel(panel.previous)}><ArrowLeft /></button>}
      {url ? <><BookOpen />Product source</> : <><MessageSquare />Review notes</>}
      <button className="icon" title="Close panel" onClick={() => setPanel(null)}><X size={19} /></button>
    </div>
    <div className="inspector-body" ref={body}>
      {url ? <div onClick={followLink}>
        {html ? <Markdown html={html} /> : <p>Source unavailable at {url.pathname.slice(1)}</p>}
      </div> : <>
        <p>{review.saved ? 'Notes save automatically in this browser.' : 'Storage unavailable. Export to keep your notes.'}</p>
        {[...fields].map(name => <label key={name}>
          {name || 'General notes'}
          <textarea name={name} value={review.notes[name] || ''} rows={4} placeholder="Write a note…"
            onChange={event => review.write(name, event.target.value)} />
        </label>)}
      </>}
    </div>
  </aside>
}
