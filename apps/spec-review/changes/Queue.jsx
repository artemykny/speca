import React, { useEffect, useRef, useState } from 'react'
import {
  ArrowUpRight, BookOpen, CheckCircle2, ChevronDown, ChevronRight, ChevronsDownUp,
  ChevronsUpDown, CircleDashed, CircleDot, ClipboardCopy, Download, FileDiff, FileText,
  ListFilter, MessageSquare, PanelLeft, Search, X,
} from 'lucide-react'
import mark from '../mark.svg'
import { items, sources } from './data'
import { decision, patchFor, report } from './model'

const statuses = { Pending: CircleDashed, Approved: CheckCircle2, 'Changes requested': CircleDot }

export function Status({ value }) {
  const Icon = statuses[value]
  return <Icon size={15} aria-label={value} className={'status ' + value.split(' ')[0]} />
}

function download(name, body) {
  const url = URL.createObjectURL(new Blob([body], { type: 'text/plain;charset=utf-8' }))
  const link = document.createElement('a')
  link.download = name
  link.href = url
  link.click()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

function Export({ item, data }) {
  const [open, setOpen] = useState(false)
  const [message, setMessage] = useState('')
  const parent = useRef(null)
  const approved = items.filter(i => decision(i, data[i.id]) === 'Approved')
  useEffect(() => {
    function outside(e) {
      if (!parent.current.contains(e.target)) setOpen(false)
    }
    function escape(e) { if (e.key === 'Escape') setOpen(false) }
    document.addEventListener('pointerdown', outside)
    document.addEventListener('keydown', escape)
    return () => {
      document.removeEventListener('pointerdown', outside)
      document.removeEventListener('keydown', escape)
    }
  }, [])
  async function run(action, success) {
    try {
      await action()
      setMessage(success)
      setOpen(false)
      setTimeout(() => setMessage(''), 2400)
    } catch (error) {
      setMessage(error.message)
    }
  }
  return <div className="export" ref={parent}>
    <button className="outline" aria-expanded={open} onClick={() => { setOpen(!open); setMessage('') }}>
      <Download />Export review<ChevronDown size={14} />
    </button>
    {open && <div className="export-options">
      <button onClick={() => run(() => navigator.clipboard.writeText(report(items, data)), 'Review copied')}>
        <ClipboardCopy />Copy feedback for agent
      </button>
      <button onClick={() => run(() => download('speca-change-review.md', report(items, data)), 'Review downloaded')}>
        <FileText />Download feedback (.md)
      </button>
      <button disabled={!!item.error} onClick={() => run(() => download(item.id + '.patch', patchFor([item], sources)), 'Patch downloaded')}>
        <FileDiff />Download {item.id} patch
      </button>
      <button disabled={!approved.length} onClick={() => run(() => download('approved.patch', patchFor(approved, sources)), 'Patch downloaded')}>
        <CheckCircle2 />Approved patch ({approved.length})
      </button>
    </div>}
    {message && <span role="status">{message}</span>}
  </div>
}

export function hasFeedback(entry) { return !!(entry?.comments?.length || entry?.note?.trim()) }

export function Queue({ item, matches, data, go, query, filter, setFilter, setQuery, close, search }) {
  const groups = Object.groupBy(matches, i => i.group)
  const [hidden, setHidden] = useState([])
  const selected = useRef(null)
  const reviewed = items.filter(i => decision(i, data[i.id]) !== 'Pending').length
  const names = Object.keys(groups)
  const open = names.every(name => !hidden.includes(name))
  useEffect(() => { setHidden(h => h.filter(group => group !== item.group)) }, [item])
  useEffect(() => {
    selected.current?.scrollIntoView({ block: 'nearest' })
  }, [item, filter, query, hidden.includes(item.group)])
  return <aside className="sidebar queue">
    <div className="brand">
      <img src={mark} width={26} height={26} alt=""/>Speca
      <button className="icon" title="Hide sidebar" onClick={close}><PanelLeft /></button>
    </div>
    <label className="search"><Search />
      <input aria-label="Search changes" ref={search} placeholder="Search changes" value={query} onChange={e => setQuery(e.target.value)}
        onKeyDown={e => {
          if (e.key === 'Escape') { e.stopPropagation(); setQuery(''); search.current.blur() }
          if (e.key === 'Enter' && matches.length) { go(matches[0]); search.current.blur() }
        }} />
      {query ? <button className="icon" title="Clear search" onClick={() => setQuery('')}><X /></button> : <kbd>/</kbd>}
    </label>
    <div className="tools">
      <label className="filter"><ListFilter />{filter} <span>{matches.length}</span><ChevronDown size={14} />
        <select value={filter} aria-label="Filter changes" onChange={e => setFilter(e.target.value)}>
          {['All changes', ...Object.keys(statuses), 'With feedback'].map(name => <option key={name}>{name}</option>)}
        </select>
      </label>
      {!query && !!names.length && <button className="icon" title={open ? 'Collapse groups' : 'Expand groups'}
        onClick={() => setHidden(open ? names : [])}>{open ? <ChevronsDownUp /> : <ChevronsUpDown />}</button>}
    </div>
    <nav aria-label="Documentation changes">
      {names.map(group => {
        const expanded = !!query || !hidden.includes(group)
        return <section key={group}>
          <button className="group" aria-expanded={expanded} disabled={!!query}
            onClick={() => setHidden(expanded ? [...hidden, group] : hidden.filter(h => h !== group))}>
            {expanded ? <ChevronDown size={15} /> : <ChevronRight size={15} />}{group}<span>{groups[group].length}</span>
          </button>
          {expanded && groups[group].map(i => <button className="queue-item" ref={i === item ? selected : null} key={i.id}
            aria-current={i === item ? 'page' : undefined} onClick={() => go(i)}>
            <span className="item-id">{i.id}</span><span>{i.title}</span>
            {hasFeedback(data[i.id]) && <MessageSquare size={13} className="has-notes" aria-label="Has feedback" />}
            <Status value={decision(i, data[i.id])} />
          </button>)}
        </section>
      })}
      {!matches.length && <div className="empty">No matching changes
        <button onClick={() => { setQuery(''); setFilter('All changes') }}>Clear filters</button>
      </div>}
    </nav>
    <div className="progress">
      <div>Review progress<span>{reviewed} / {items.length}</span></div>
      <progress value={reviewed} max={items.length} aria-label="Changes reviewed" />
      <Export {...{ item, data }} />
      <a href="/"><BookOpen />Specifications<ArrowUpRight size={14} /></a>
    </div>
  </aside>
}
