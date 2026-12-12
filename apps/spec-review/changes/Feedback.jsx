import React, { useEffect, useRef, useState } from 'react'
import { Check, CheckCheck, MessageSquareText, Pencil, RotateCcw, StickyNote, Trash2, X } from 'lucide-react'
import { lineLabel } from './model'

function Quote({ comment, jump, stale }) {
  return <button className="quote" disabled={!jump || stale} title={comment.path} onClick={() => jump?.(comment)}>
    <span>{comment.path.split('/').pop()} · {lineLabel(comment)}</span>
    <q>{comment.quote}</q>
    {stale && <small>Earlier revision</small>}
  </button>
}

export function Feedback({ item, entry, update, draft, setDraft, close, active, jump }) {
  const { note = '', comments = [] } = entry
  const [deleting, setDeleting] = useState('')
  const field = useRef(null)
  const panel = useRef(null)
  useEffect(() => {
    if (draft) {
      field.current.focus()
      field.current.scrollIntoView({ block: 'nearest' })
    }
  }, [draft?.id, draft?.parts])
  useEffect(() => {
    if (active) panel.current?.querySelector('[data-id="' + active + '"]')?.scrollIntoView({ block: 'nearest' })
  }, [active])
  function save() {
    const comment = { ...draft, text: draft.text.trim() }
    if (!comment.text) return
    const next = draft.id ? comments.map(c => c.id === draft.id ? comment : c)
      : [...comments, { ...comment, id: crypto.randomUUID() }]
    update({ comments: next })
    setDraft(null)
  }

  return <aside className="feedback" aria-label="Change feedback" ref={panel}>
    <div className="feedback-head"><h2>Feedback</h2>
      <button className="icon" title="Close feedback" onClick={close}><X size={18} /></button>
    </div>
    <div className="feedback-body">
      <label className="note-label" htmlFor="note"><StickyNote />Change note</label>
      <textarea id="note" rows={4} value={note} onChange={event => update({ note: event.target.value })}
        placeholder="Write a note about this change…" />
      <div className="comment-count"><MessageSquareText />Comments <span>{comments.length}</span></div>
      {draft && <div className="composer">
        <Quote comment={draft} stale={draft.revision !== item.revision} />
        <textarea value={draft.text} ref={field} rows={4} placeholder="Write a comment…" aria-label="Comment text"
          onChange={event => setDraft({ ...draft, text: event.target.value })}
          onKeyDown={e => {
            if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) save()
            if (e.key === 'Escape') { e.stopPropagation(); setDraft(null) }
          }} />
        <div className="actions">
          <button onClick={() => setDraft(null)}>Cancel</button>
          <button className="primary" onClick={save} disabled={!draft.text.trim()}>
            {draft.id ? 'Save edit' : 'Add comment'}
          </button>
        </div>
      </div>}
      {!draft && !comments.length && <div className="no-comments">
        <div className="selection-demo" aria-hidden="true"><i /><i /><i /><svg width="20" height="22" viewBox="0 0 20 22">
          <path d="M2 2L17 12L10 13L7 20Z" fill="currentColor" stroke="white" strokeLinejoin="round" />
        </svg></div>
        <p>Select text in the diff or click a line number to add a comment.</p>
      </div>}
      {comments.map(comment => {
        if (draft?.id === comment.id) return null
        const { id, resolved } = comment
        return <div key={id} className={'comment' + (active === id ? ' focused' : '')} data-id={id}>
          <Quote {...{ comment, jump }} stale={comment.revision !== item.revision} />
          <p>{comment.text}</p>
          <div className="actions">
            {deleting === id ? <>
              <button onClick={() => setDeleting('')}>Cancel</button>
              <button className="danger" onClick={() => {
                update({ comments: comments.filter(c => c.id !== id) })
                setDeleting('')
              }}>Delete comment</button>
            </> : <>
              <button className={resolved ? 'resolved' : ''} title={resolved ? 'Reopen comment' : 'Resolve comment'}
                onClick={() => update({ comments: comments.map(c => c.id === id ? { ...c, resolved: !c.resolved } : c) })}>
                {resolved ? <><CheckCheck />Resolved<RotateCcw size={12} /></> : <><Check />Resolve</>}
              </button>
              <button className="icon" title="Edit comment" disabled={!!draft} onClick={() => setDraft(comment)}><Pencil size={14} /></button>
              <button className="icon" title="Delete comment" onClick={() => setDeleting(id)}><Trash2 size={14} /></button>
            </>}
          </div>
        </div>
      })}
    </div>
  </aside>
}
