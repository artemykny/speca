import React, { useEffect, useRef, useState } from 'react'
import { ChevronDown, ChevronsUpDown, FileText, MessageSquarePlus, Plus } from 'lucide-react'
import MarkdownIt from 'markdown-it'

const markdown = new MarkdownIt({ html: false })
markdown.renderer.rules.link_open = () => '<span class="preview-link">'
markdown.renderer.rules.link_close = () => '</span>'

function visibleRows(rows, full) {
  const view = []
  let skip = 0
  for (let i = 0; i < rows.length; i++) {
    const row = rows[i]
    if (!full && row.kind === 'same' && rows.slice(Math.max(0, i - 3), i + 4).every(r => r.kind === 'same')) {
      skip++
      continue
    }
    if (skip) view.push({ skip })
    skip = 0
    view.push({ ...row, index: i })
  }
  if (skip) view.push({ skip })
  return view
}

function pairRows(rows) {
  const pairs = []
  let removed = []
  for (const row of rows) {
    if (row.kind === 'del') {
      const pair = [row, null]
      removed.push(pair)
      pairs.push(pair)
    } else if (row.kind === 'add') {
      if (removed.length) removed.shift()[1] = row
      else pairs.push([null, row])
    } else {
      removed = []
      pairs.push([row, row])
    }
  }
  return pairs
}

function highlight({ text, words }, parts) {
  if (!parts.length && !words) return text
  let cursor = 0
  const changed = []
  for (const word of words || []) {
    const from = cursor
    cursor += word.value.length
    if (word.added || word.removed) changed.push({ from, to: cursor })
  }
  const bounds = [...changed, ...parts].flatMap(p => [p.from, p.to])
  const offsets = Array.from(new Set([0, ...bounds, text.length])).sort((a, b) => a - b)
  return offsets.slice(1).map((end, i) => {
    const start = offsets[i]
    const comments = parts.filter(p => p.from <= start && p.to >= end)
    const value = text.slice(start, end)
    if (!comments.length) return changed.some(p => p.from <= start && p.to >= end)
      ? <span className="word-diff" key={start}>{value}</span> : value
    return <mark key={start} data-comment={comments[0].id} className={comments.some(p => p.active) ? 'active' : ''}>
      {value}
    </mark>
  })
}

function Line({ row, column, comments, annotate }) {
  if (!row) return <div className="absent" />
  const { old, next, kind, text, index } = row
  const side = column || (kind === 'del' ? 'old' : 'next')
  const parts = comments.flatMap(comment =>
    comment.parts.filter(p => p.index === index && (!column || column === p.side))
      .map(p => ({ ...p, id: comment.id, active: comment.active })))
  return <div className={'diff-line ' + kind} data-column={column}>
    <button className={'line-num' + (parts.length ? ' annotated' : '')} title="Comment on this line"
      aria-label={'Comment on ' + (side === 'old' ? 'original' : 'proposed') + ' line ' + row[side]}
      disabled={!text.trim()} onClick={() => annotate([{ index, side, from: 0, to: text.length }])}>
      <Plus size={14} />
      {column ? <span>{row[side]}</span> : <><span>{old}</span><span>{next}</span></>}
    </button>
    <span className="line-sign" aria-hidden="true">{kind === 'add' ? '+' : kind === 'del' ? '−' : ''}</span>
    <span className="line-text" data-row={index} data-side={side}>{highlight(row, parts)}</span>
  </div>
}

function offset(line, node, n) {
  const range = document.createRange()
  range.selectNodeContents(line)
  range.setEnd(node, n)
  return range.toString().length
}

// Only the text cells contribute to a quote. Exclude line numbers, the other
// column of a split diff, and the controls for revealing unchanged context.
function getSelectionParts(root) {
  const selection = window.getSelection()
  if (!selection?.rangeCount || selection.isCollapsed) return
  const range = selection.getRangeAt(0)
  if (!root.contains(range.startContainer) || !root.contains(range.endContainer)) return
  const anchor = selection.anchorNode
  const column = (anchor.nodeType === 1 ? anchor : anchor.parentElement).closest('[data-column]')?.dataset.column
  const parts = []
  for (const cell of root.querySelectorAll('.line-text')) {
    if (column && cell.dataset.side !== column || !range.intersectsNode(cell)) continue
    const from = cell.contains(range.startContainer) ? offset(cell, range.startContainer, range.startOffset) : 0
    const to = cell.contains(range.endContainer) ? offset(cell, range.endContainer, range.endOffset) : cell.textContent.length
    if (to > from || !cell.textContent) parts.push({ index: +cell.dataset.row, side: cell.dataset.side, from, to })
  }
  if (!parts.length || parts.every(part => part.to === part.from)) return
  const rect = range.getBoundingClientRect()
  return { parts, left: Math.max(12, Math.min(innerWidth - 135, rect.left + rect.width / 2 - 60)),
    top: rect.top > 55 ? rect.top - 44 : Math.min(innerHeight - 46, rect.bottom + 5) }
}

export function DiffFile({ file, mode, comments, onSelect, onComment, jump }) {
  const { path, rows } = file
  const [expanded, setExpanded] = useState(true)
  const [full, setFull] = useState(false)
  const [selection, setSelection] = useState(null)
  const body = useRef(null)
  const preview = mode === 'Preview'
  const split = mode === 'Split'
  const view = visibleRows(rows, full)
  const filename = path.split('/').pop()

  useEffect(() => {
    function select() { setSelection(body.current && getSelectionParts(body.current)) }
    function clear() { setSelection(null) }
    document.addEventListener('selectionchange', select)
    window.addEventListener('scroll', clear, true)
    window.addEventListener('resize', clear)
    return () => {
      document.removeEventListener('selectionchange', select)
      window.removeEventListener('scroll', clear, true)
      window.removeEventListener('resize', clear)
    }
  }, [])

  useEffect(() => {
    if (jump?.path !== path) return
    setExpanded(true)
    setFull(true)
    const frame = requestAnimationFrame(() => {
      const first = jump.parts[0]
      body.current?.querySelector('[data-row="' + first.index + '"]')?.scrollIntoView({ block: 'center' })
    })
    return () => cancelAnimationFrame(frame)
  }, [jump, path])

  function annotate(parts) {
    const first = parts[0]
    const last = parts.at(-1)
    const quote = parts.map(p => rows[p.index].text.slice(p.from, p.to)).join('\n')
    if (!quote.trim()) return
    setSelection(null)
    window.getSelection()?.removeAllRanges()
    onSelect({ path, side: first.side, endSide: last.side, start: rows[first.index][first.side],
      end: rows[last.index][last.side], parts, quote })
  }

  function gap(row) {
    return <button className="diff-gap" key={'skip' + row.skip} onClick={() => setFull(true)}>
      <ChevronsUpDown size={14} />Show {row.skip} unchanged {row.skip === 1 ? 'line' : 'lines'}
    </button>
  }
  function line(row, column) {
    return <Line key={column || row.index} {...{ row, column, comments, annotate }} />
  }

  return <section className="diff-file" aria-label={path}>
    <div className="diff-bar">
      <button className="file-toggle" title={path} aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
        <ChevronDown /><FileText /><span className="diff-path"><span>{path.slice(0, -filename.length)}</span><strong>{filename}</strong></span>
      </button>
      <span className="diff-count"><span>+{file.added}</span> <span>−{file.removed}</span></span>
    </div>
    {expanded && (preview
      ? <div className="markdown diff-preview" dangerouslySetInnerHTML={{ __html: markdown.render(file.after) }} />
      : <div className={'file-lines' + (split ? ' split-view' : '')} ref={body}
          onClick={e => {
            if (e.target.dataset.comment && window.getSelection().isCollapsed) onComment(e.target.dataset.comment)
          }}>
          {split ? <>
            <div className="split-labels"><span>Original</span><span>Proposed</span></div>
            {pairRows(view).map(([a,b], i) => <React.Fragment key={i}>
              {a?.skip ? gap(a) : <div className="paired">{line(a, 'old')}{line(b, 'next')}</div>}
            </React.Fragment>)}
          </> : view.map((row, i) => row.skip ? <React.Fragment key={'gap' + i}>{gap(row)}</React.Fragment> : line(row))}
          {full && <button className="diff-gap" onClick={() => setFull(false)}>Hide unchanged sections</button>}
          {selection && <button className="selection-action primary" style={{ left: selection.left, top: selection.top }}
            onMouseDown={e => e.preventDefault()} onClick={() => annotate(selection.parts)}>
            <MessageSquarePlus />Comment
          </button>}
        </div>)}
  </section>
}
