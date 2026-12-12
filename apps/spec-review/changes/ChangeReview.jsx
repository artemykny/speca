import React, { useEffect, useRef, useState } from 'react'
import {
  ArrowLeft, ArrowRight, Check, ChevronRight, CircleCheck, Columns2, Eye, FileDiff, HardDrive,
  MessageSquare, MessageSquareReply, PanelLeft, Rows2, Undo2, X,
} from 'lucide-react'
import { items } from './data'
import { decision } from './model'
import { useFeedback } from './useFeedback'
import { Queue, Status, hasFeedback } from './Queue'
import { DiffFile } from './Diff'
import { Feedback } from './Feedback'
import './changes.css'

const narrow = matchMedia('(max-width: 800px)')
const compact = matchMedia('(max-width: 1170px)')
const current = () => items.find(i => i.id === location.hash.slice(1)) || items[0]
const modes = { Unified: Rows2, Split: Columns2, Preview: Eye }
const draftKey = 'speca:change-comment-drafts'

function readDrafts() {
  try { return JSON.parse(sessionStorage.getItem(draftKey)) || {} }
  catch { return {} }
}

function Description({ text }) {
  return <p>{text.split(/(`[^`]+`|\*\*[^*]+\*\*)/).map((part, i) =>
    part.startsWith('`') ? <code key={i}>{part.slice(1, -1)}</code> :
    part.startsWith('**') ? <strong key={i}>{part.slice(2, -2)}</strong> : part)}</p>
}

export default function ChangeReview() {
  const { data, error, saving, update, save } = useFeedback()
  const [item, setItem] = useState(current)
  const [sidebar, setSidebar] = useState(!narrow.matches)
  const [feedback, setFeedback] = useState(!compact.matches)
  const [mode, setMode] = useState('Unified')
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState('All changes')
  const [drafts, setDrafts] = useState(readDrafts)
  const [active, setActive] = useState(null)
  const [jump, setJump] = useState(null)
  const search = useRef(null)
  const draft = drafts[item?.id]
  function setDraft(value) {
    const updated = { ...drafts, [item.id]: value }
    setDrafts(updated)
    try { sessionStorage.setItem(draftKey, JSON.stringify(updated)) }
    catch { /* The draft remains in memory when browser storage is disabled. */ }
  }
  const matches = items.filter(i => {
    const record = data?.[i.id]
    if (filter === 'With feedback' ? !hasFeedback(record)
      : filter !== 'All changes' && decision(i, record) !== filter) return false
    const keywords = [i.id, i.group, i.title, i.description, ...i.files.map(f => f.path), record?.note,
      ...record?.comments?.map(c => c.text) || []]
    return keywords.join(' ').toLowerCase().includes(query.trim().toLowerCase())
  })
  const previous = matches.findLast(i => items.indexOf(i) < items.indexOf(item))
  const next = matches.find(i => items.indexOf(i) > items.indexOf(item))

  function go(target) {
    if (!target) return
    location.hash = target.id
    if (narrow.matches) setSidebar(false)
  }
  useEffect(() => {
    function navigate() {
      setItem(current())
      setJump(null)
      setActive(null)
      if (compact.matches) setFeedback(false)
    }
    const navResize = () => setSidebar(!narrow.matches)
    const panelResize = () => setFeedback(!compact.matches)
    window.addEventListener('hashchange', navigate)
    narrow.addEventListener('change', navResize)
    compact.addEventListener('change', panelResize)
    return () => {
      window.removeEventListener('hashchange', navigate)
      narrow.removeEventListener('change', navResize)
      compact.removeEventListener('change', panelResize)
    }
  }, [])

  useEffect(() => {
    if (item) document.title = item.id + ' · ' + item.title + ' · Speca'
    function key(e) {
      if (e.target.closest('input,textarea,select') || e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return
      if (e.key === 'Escape') {
        if (narrow.matches && sidebar) setSidebar(false)
        else if (feedback && compact.matches) setFeedback(false)
      }
      if (e.key === '/') {
        e.preventDefault()
        if (compact.matches) setFeedback(false)
        setSidebar(true)
        requestAnimationFrame(() => search.current?.focus())
      }
      if (e.key === 'ArrowLeft' || e.key === 'k') go(previous)
      if (e.key === 'ArrowRight' || e.key === 'j') go(next)
    }
    window.addEventListener('keydown', key)
    return () => window.removeEventListener('keydown', key)
  })

  if (!item) return <p>No checklist entries found in docs/changes.md.</p>
  if (!data) return <div className="loading">{error
    ? <>{error} Start the local review server and <button className="outline" onClick={() => location.reload()}>Retry</button></>
    : 'Opening review…'}</div>

  const entry = data[item.id] || {}
  const status = decision(item, entry)
  const comments = entry.comments || []
  const pending = status === 'Pending'
  const reset = () => update(item.id, { status: 'Pending', revision: null })
  function decide(status) {
    update(item.id, { status, revision: item.revision })
    if (status === 'Changes requested' && !hasFeedback(entry) && !draft) {
      setFeedback(true)
      requestAnimationFrame(() => document.getElementById('note')?.focus())
    }
  }
  function select(selection) {
    if (draft?.text.trim() && !window.confirm('Replace your unfinished comment?')) return
    setActive(null)
    setDraft({ ...selection, revision: item.revision, text: '' })
    setFeedback(true)
  }
  function locate(comment) {
    if (mode === 'Preview') setMode('Unified')
    setJump({ ...comment })
    setActive(comment.id)
    if (compact.matches) setFeedback(false)
  }

  return <div className="app changes">
    {sidebar && <>
      <button className="backdrop nav-backdrop" aria-label="Dismiss sidebar" onClick={() => setSidebar(false)} />
      <Queue {...{ item, matches, data, go, query, filter, setFilter, setQuery, search }} close={() => setSidebar(false)} />
    </>}
    <main>
      <header>
        {!sidebar && <button className="icon" title="Show sidebar" onClick={() => setSidebar(true)}><PanelLeft size={18} /></button>}
        <div className="change-crumbs">
          <span><FileDiff />Changes</span><ChevronRight size={14} /><span>{item.group}</span>
          <ChevronRight size={14} /><strong>{item.id}</strong>
        </div>
        <button className="icon feedback-toggle" title="Toggle feedback" aria-pressed={feedback} aria-label="Toggle feedback"
          onClick={() => setFeedback(!feedback)}><MessageSquare size={17} />{comments.length > 0 && comments.length}
          {!feedback && draft && <span className="draft-dot" aria-label="Draft comment" />}</button>
        <span className="toolbar-divider" />
        {pending ? <>
          <button className="outline request" disabled={!!item.error} onClick={() => decide('Changes requested')}
            title="Record a request for changes locally"><MessageSquareReply />Request changes</button>
          <button className="primary approve" disabled={!!item.error} title="Record approval without applying the patch"
            onClick={() => decide('Approved')}><Check />Approve</button>
        </> : <>
          <span className="decision"><Status value={status} />{status}</span>
          <button className="outline reset" onClick={reset}><Undo2 />Undo</button>
        </>}
      </header>
      {error && <div role="alert">Unsaved feedback. {error} <button onClick={save}>Retry</button></div>}
      <div className="change-workspace">
        <div className="change-scroll" key={item.id}>
          <div className="change-document">
            <h1>{item.title}</h1>
            <Description text={item.description} />
            {item.error ? <div role="alert">{item.error}. Update proposals/{item.id}.json before review.</div> : <>
              {entry.revision && entry.revision !== item.revision &&
                <div role="alert">The proposal changed. Review it again before exporting an approved patch.</div>}
              <div className="diff-tools">
                <h2>{item.files.length} {item.files.length === 1 ? 'file' : 'files'} changed
                  {!feedback && mode !== 'Preview' && <small>Select text to comment</small>}
                </h2>
                <div className="diff-modes" role="group" aria-label="Diff layout">
                  {Object.entries(modes).map(([name, Icon]) =>
                    <button key={name} title={name} aria-label={name} aria-pressed={mode === name}
                      onClick={() => setMode(name)}><Icon size={15} /><span>{name}</span></button>)}
                </div>
              </div>
              {item.files.map(file => <DiffFile key={file.path} {...{ file, mode, jump }}
                comments={comments.filter(c => c.path === file.path && c.revision === item.revision && (!c.resolved || active === c.id))
                  .map(c => ({ ...c, active: c.id === active }))}
                onSelect={select} onComment={id => { setActive(id); setFeedback(true) }} />)}
            </>}
          </div>
        </div>
        {feedback && <>
          <button className="feedback-shade" aria-label="Dismiss feedback" onClick={() => setFeedback(false)} />
          <Feedback key={item.id} {...{ item, entry, draft, setDraft, active }} jump={locate}
            update={patch => update(item.id, patch)} close={() => setFeedback(false)} />
        </>}
      </div>
      <footer>
        <span className="saved" role="status" title="Feedback is stored in .speca-review/feedback.json">
          {saving || error ? <HardDrive /> : <CircleCheck />}{error ? 'Unsaved' : saving ? 'Saving…' : 'Saved locally'}
        </span>
        <button disabled={!previous} title="Previous change (K)" onClick={() => go(previous)}><ArrowLeft />Previous</button>
        {matches.includes(item) ? <span>{matches.indexOf(item) + 1} of {matches.length}</span> :
          <button className="clear" title="Clear filters" onClick={() => { setQuery(''); setFilter('All changes') }}>
            {matches.length} matches <X size={12} />
          </button>}
        <button disabled={!next} title="Next change (J)" onClick={() => go(next)}>Next change<ArrowRight /></button>
      </footer>
    </main>
  </div>
}
