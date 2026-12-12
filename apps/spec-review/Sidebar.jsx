import React, { useEffect, useRef, useState } from 'react'
import {
  Box, ChevronDown, ChevronRight, ChevronsDownUp, ChevronsUpDown, CircleCheck, FileDiff,
  Download, FileText, GitBranch, Layers, ListFilter, MessageSquare, PanelLeft,
  PanelsTopLeft, Search, Shapes, X,
} from 'lucide-react'
import { specs } from './specs'
import mark from './mark.svg'

const icons = {
  Workspace: PanelsTopLeft, 'Version control': GitBranch, Entities: Box,
  'Entity types': Shapes, Changes: Layers,
}

export default function Sidebar({ spec, review, matches, query, filter, setQuery, setFilter, clearFilters, search, close, go }) {
  const [expanded, setExpanded] = useState([spec.group])
  const selected = useRef(null)
  const groups = Object.groupBy(matches, item => item.group)
  const names = Object.keys(groups)
  const allOpen = names.every(name => expanded.includes(name))
  const total = specs.filter(review.reviewed).length

  useEffect(() => {
    setExpanded(list => list.includes(spec.group) ? list : [...list, spec.group])
  }, [spec])
  useEffect(() => {
    selected.current?.scrollIntoView({ block: 'nearest' })
  }, [spec, expanded.includes(spec.group), query, filter])

  function toggle(name) {
    setExpanded(expanded.includes(name) ? expanded.filter(n => n !== name) : [...expanded, name])
  }

  return <aside className="sidebar">
    <div className="brand">
      <img src={mark} alt="" width="27" height="27" />Speca
      <button className="icon" title="Hide sidebar" onClick={close}><PanelLeft /></button>
    </div>
    <label className="search">
      <Search />
      <input ref={search} value={query} aria-label="Search specs" placeholder="Search specs"
        onChange={event => setQuery(event.target.value)}
        onKeyDown={event => {
          if (event.key === 'Enter' && matches.length) {
            go(matches[0])
            search.current.blur()
          }
          if (event.key === 'Escape') {
            event.stopPropagation()
            setQuery('')
            search.current.blur()
          }
        }} />
      {query ? <button className="icon" title="Clear search" onClick={() => setQuery('')}><X /></button> : <kbd>/</kbd>}
    </label>
    <div className="tools">
      <label className="filter">
        <ListFilter /> {filter} <ChevronDown size={14} />
        <select aria-label="Filter specs" value={filter} onChange={event => setFilter(event.target.value)}>
          {['All specs', 'Unreviewed', 'Reviewed', 'With notes'].map(name => <option key={name}>{name}</option>)}
        </select>
      </label>
      {!query && names.length > 0 && <button className="icon"
        title={allOpen ? 'Collapse groups' : 'Expand groups'} onClick={() => setExpanded(allOpen ? [] : names)}>
        {allOpen ? <ChevronsDownUp /> : <ChevronsUpDown />}
      </button>}
    </div>
    <nav aria-label="Specifications">
      {names.map(name => {
        const Icon = icons[name] || Layers
        const open = !!query || expanded.includes(name)
        return <section key={name}>
          <button className="group" aria-expanded={open} onClick={() => toggle(name)} disabled={!!query}>
            {open ? <ChevronDown size={15} /> : <ChevronRight size={15} />} <Icon size={17} />
            {name} <span>{groups[name].length}</span>
          </button>
          {open && <div className="files">
            {groups[name].map(item => <button key={item.id} title={item.path.slice(1)}
              ref={item === spec ? selected : null} aria-current={item === spec ? 'page' : undefined}
              onClick={() => go(item)}>
              {review.reviewed(item) ? <CircleCheck className="checked" /> : <FileText />}
              <span>{item.label}</span>
              {review.count(item) > 0 && <MessageSquare className="has-notes" size={13} aria-label="Has notes" />}
            </button>)}
          </div>}
        </section>
      })}
      {!matches.length && <div className="empty">
        No matching specs
        <button onClick={clearFilters}>Show all specs</button>
      </div>}
    </nav>
    <div className="progress">
      <div>Review progress <span>{total} / {specs.length}</span></div>
      <progress aria-label="Specs reviewed" max={specs.length} value={total} />
      <button className="outline" onClick={review.download}><Download /> Export review</button>
      <a href="/changes"><FileDiff />Review changes</a>
    </div>
  </aside>
}
