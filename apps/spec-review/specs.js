import MarkdownIt from 'markdown-it'

const files = import.meta.glob('../../docs/{specification,product}/**/*.md', {
  eager: true, query: '?raw', import: 'default',
})
const docs = Object.fromEntries(Object.entries(files).map(([path, text]) =>
  [path.replace('../../docs/', '/docs/'), text.replaceAll('\r\n', '\n')]))
const root = '/docs/specification/'
const markdown = new MarkdownIt({ html: false })

// Keep links to individual product sections usable in the source panel.
markdown.renderer.rules.heading_open = (tokens, index, options, env, renderer) => {
  const slug = tokens[index + 1].content.toLowerCase().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s+/g, '-')
  tokens[index].attrSet('id', slug)
  return renderer.renderToken(tokens, index, options)
}

export function renderSource(path) {
  const text = docs[path.endsWith('/') ? path + 'README.md' : path]
  return text === undefined ? null : markdown.render(text)
}

function links(text = '') {
  return [...text.matchAll(/^- \[([^\]]+)\]\(([^)]+)\)/gm)].map(([, label, href]) => ({ label, href }))
}

// Follow the indexes, appending drafts that aren't listed yet.
function ordered(directory, names) {
  const available = new Set(names)
  const entries = links(docs[directory + 'README.md']).filter(({ href }) => available.delete(href))
  return entries.concat([...available].sort().map(href => ({ href })))
}

function scenario(text) {
  const [name, ...lines] = text.split('\n')
  const steps = lines.join('\n').trim().split(/^(?=\*\*(?:Given|When|Then)\*\*)/m).map(block => {
    const tag = block.match(/^\*\*(Given|When|Then)\*\*/)
    return { kind: tag?.[1], html: markdown.render(block.slice(tag?.[0].length).trim()) }
  })
  return { name, steps }
}

async function loadSpec(path, group, label) {
  const text = docs[path]
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text))
  const revision = btoa(String.fromCharCode(...new Uint8Array(digest)))
  const title = text.match(/^# (.+)$/m)?.[1] || label || path.split('/').pop()
  const [intro, ...sections] = text.split(/^### /m)
  const sources = links(intro).map(({ label, href }) => ({
    label, url: new URL(href, location.origin + path),
  }))
  return {
    id: path.slice(root.length), path, group, label: label || title, title, revision, sources,
    search: [group, label, path, text].join(' ').toLowerCase(),
    scenarios: sections.map(scenario),
    fallback: sections.length ? null : markdown.render(text),
  }
}

const paths = Object.keys(docs).filter(path => path.startsWith(root) && !path.endsWith('/README.md'))
const folders = ordered(root, paths.map(path => path.slice(root.length, path.lastIndexOf('/') + 1)))
export const specs = await Promise.all(folders.flatMap(({ href, label }) => {
  const directory = root + href
  const group = label || docs[directory + 'README.md']?.match(/^# (.+)$/m)?.[1] || href.replace(/\/$/, '')
  const names = paths.filter(path => path.slice(0, path.lastIndexOf('/') + 1) === directory)
  return ordered(directory, names.map(path => path.slice(directory.length)))
    .map(entry => loadSpec(directory + entry.href, group, entry.label))
}))
