'use strict';

const $ = selector => document.querySelector(selector);
const overlay = { left: matchMedia('(max-width: 770px)'), right: matchMedia('(max-width: 995px)') };
const escapeHtml = text => String(text).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');

const glyphs = {
  sidebar: 'M5 4H19Q22 4 22 7V17Q22 20 19 20H5Q2 20 2 17V7Q2 4 5 4ZM9 4V20',
  back: 'M15 5L8 12L15 19', forward: 'M9 5L16 12L9 19',
  down: 'M5 9L12 16L19 9', up: 'M5 15L12 8L19 15',
  arrow: 'M4 12H20M14 6L20 12L14 18', send: 'M12 20V4M5 11L12 4L19 11',
  jump: 'M5 19L19 5M6 5H19V18',
  close: 'M6 6L18 18M6 18L18 6', plus: 'M12 4V20M4 12H20', minus: 'M4 12H20',
  search: 'M17.5 10.5A7 7 0 1 1 3.5 10.5A7 7 0 1 1 17.5 10.5M16 16L21 21',
  keys: 'M2 5H22V19H2ZM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
  styles: 'M12 3a9 9 0 1 0 0 18c2 0 2.4-1.6 1.5-2.9S13.4 15 15 15h2a4 4 0 0 0 4-4c0-4.4-4.1-8-9-8ZM7 11h.5M10 7.5h.5M15 7.5h.5M17.5 11h.5',
  star: 'M12 2l3 6.3 7 1-5 5 .99 7-6-3.3-6 3.3 1-7-5-5 7-1Z',
  moon: 'M20.7 14.5A9 9 0 0 1 9.5 3.3A9 9 0 1 0 20.7 14.5Z',
  sun: 'M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12M12 2V4M12 20V22M2 12H4M20 12H22M5 5L6 6M18 18L19 19M5 19L6 18M18 6L19 5',
  agent: 'M12 2V22M2 12H22M7 3.34L17 20.66M3.34 7L20.66 17M3.34 17L20.66 7M7 20.66L17 3.34',
  history: 'M3 4V10H9M3.4 10A9 9 0 1 1 4.5 17M12 7V12L16 14',
  fold: 'M6 4L12 10L18 4M6 20L12 14L18 20',
  tree: 'M3 5H13M6 5V18H11M6 11H11M14 11H21M14 18H21',
  expand: 'M9 5L16 12L9 19', collapse: 'M5 9L12 16L19 9',
  types: 'M4 13H11V20H4ZM12 3L17 10H7ZM21 17A3.5 3.5 0 1 1 14 17A3.5 3.5 0 1 1 21 17',
  branch: 'M6 3V16.5M8.5 19A2.5 2.5 0 1 1 3.5 19A2.5 2.5 0 1 1 8.5 19M20.5 5A2.5 2.5 0 1 1 15.5 5A2.5 2.5 0 1 1 20.5 5M18 7.5Q18 14 12 14Q6 14 6 16.5',
  right: 'M5 4H19Q22 4 22 7V17Q22 20 19 20H5Q2 20 2 17V7Q2 4 5 4ZM15 4V20',
  files: 'M8 3H16L21 8V17H8ZM16 3V8H21M4 7H3V21H16V20',
  details: 'M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M12 11V16M12 7.5V8',
  commit: 'M2 12H7M17 12H22M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12',
  focus: 'M9 4H4V9M15 4H20V9M4 15V20H9M20 15V20H15',
  restore: 'M4 9H9V4M20 9H15V4M9 20V15H4M15 20V15H20',
  check: 'M5 12L10 17L19 7',
  ready: 'M21 12A9 9 0 1 1 3 12A9 9 0 1 1 21 12M8 12L11 15L16 9',
  cube: 'M12 2L21 7V17L12 22L3 17V7ZM3 7L12 12L21 7M12 12V22',
  layers: 'M12 3L22 8L12 13L2 8ZM2 12L12 17L22 12M2 16L12 21L22 16',
  feature: 'M2.5 12L12 2.5L21.5 12L12 21.5Z',
  file: 'M5 2.5H14L19 7.5V21.5H5ZM14 2.5V8H19M9 12H15M9 16H14',
  fileCode: 'M8 6L2 12L8 18M16 6L22 12L16 18M14 4L10 20',
  folder: 'M4 5H9L12 8H20Q22 8 22 10V18Q22 20 20 20H4Q2 20 2 18V7Q2 5 4 5Z',
  frontend: 'M5 4H19Q22 4 22 7V14Q22 17 19 17H5Q2 17 2 14V7Q2 4 5 4ZM12 17V20M8 20H16',
  backend: 'M3 4H21V10H3ZM3 14H21V20H3ZM6.5 7H7M6.5 17H7',
  design: 'M4 20L5 14L16.5 2.5L21.5 7.5L10 19ZM14 5L19 10M5 14L10 19M3 21H21',
  product: 'M12 6Q8 3 2 5V19Q8 17 12 20Q16 17 22 19V5Q16 3 12 6ZM12 6V20',
  tests: 'M9 3H15M10 3V9L4 19Q3 21 6 21H18Q21 21 20 19L14 9V3M8 14H16',
  config: 'M3 7H7M11 7H21M9 5A2 2 0 1 0 9 9A2 2 0 1 0 9 5M3 17H13M17 17H21M15 15A2 2 0 1 0 15 19A2 2 0 1 0 15 15',
  plan: 'M9 5H4V21H20V5H15M9 3H15V7H9ZM8 12H16M8 16H14'
};
const classicTreeGlyphs = {
  expand: 'M3 3H21V21H3ZM7 12H17M12 7V17', collapse: 'M3 3H21V21H3ZM7 12H17',
  fileCode: 'M5 2.5H14L19 7.5V21.5H5ZM14 2.5V8H19M10 12L8 14.5L10 17M14 12L16 14.5L14 17',
  folder: 'M2.5 5H10L12.5 8H21.5V20H2.5ZM3 10H21',
  frontend: 'M3 4H21V17H3ZM12 17V20M8 20H16',
  config: 'M3 7H7M11 7H21M7 5H11V9H7ZM3 17H13M17 17H21M13 15H17V19H13Z'
};
function icon(name, paths = glyphs) {
  return `<svg class="icon" data-glyph="${name}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${paths[name] ?? glyphs[name]}"/></svg>`;
}
function button(action, label, content, cls = 'tool', id = '') {
  return `<button class="${cls}" data-do="${action}" data-id="${id}" title="${escapeHtml(label)}" aria-label="${escapeHtml(label)}">${content}</button>`;
}
for (const el of document.querySelectorAll('button[data-do]')) {
  const action = el.dataset.do;
  if (!el.title) el.title = el.getAttribute('aria-label') || '';
  if (el.classList.contains('tool') || el.matches('.search, [role=tab]')) {
    el.insertAdjacentHTML('afterbegin', icon(el.dataset.icon || el.dataset.id || action));
  }
}
$('#entry').insertAdjacentHTML('afterbegin', icon('search'));
$('#send').innerHTML = icon('send');

function renderThemeButton() {
  const control = $('[data-do=theme]');
  const dark = document.documentElement.classList.contains('dark');
  control.innerHTML = icon(dark ? 'sun' : 'moon');
  control.title = dark ? 'Switch to light theme' : 'Switch to dark theme';
  control.setAttribute('aria-label', control.title);
}
renderThemeButton();

const byId = Object.fromEntries(shiftbook.map(item => [item.id, item]));
const children = id => shiftbook.filter(item => item.parent === id);
const dependencies = item => [item.parent, ...item.refs || []].filter(Boolean);
const users = id => shiftbook.filter(item => dependencies(item).includes(id));
const descendants = id => children(id).flatMap(item => [item, ...descendants(item.id)]);
const parents = id => byId[id]?.parent ? [...parents(byId[id].parent), byId[id].parent] : [];
const commitFor = id => gitHistory[branch].find(commit => commit.hash === id);
const titleOf = id => byId[id]?.name || (id === 'plan' ? 'Onboarding plan' : commitFor(id)?.subject);
const plural = n => `${n} ${n === 1 ? 'entity' : 'entities'}`;
function symbol(id) {
  const item = byId[id];
  if (!item) return id === 'plan' ? id : 'commit';
  if (!item.parent) return id;
  return {Feature: 'feature', Specification: 'file', Screen: 'frontend', Component: 'cube', File: 'fileCode'}[item.type] || 'folder';
}

const replacements = {
  'setup-spec': 'Only new team members must complete setup. Returning members go straight to their weekly schedule.',
  'welcome-screen': 'Show the checklist only to new members. Send returning members directly to their weekly schedule.'
};
const planName = 'Skip setup for returning members';
function createBranch() {
  const entities = structuredClone(byId);
  for (const entity of Object.values(entities)) {
    entity.recorded = Object.fromEntries(dependencies(entity).map(id => [id, byId[id].version]));
  }
  entities['setup-spec'].recorded.onboarding--;
  entities['welcome-screen'].recorded['setup-spec']--;
  return {
    active: 'schedule-route', tabs: ['schedule-route', 'week-ui', 'setup-spec'],
    past: [], future: [], entities, expanded: new Set(['frontend', 'routes', 'ui', 'product', 'onboarding']),
    edits: {}, buffers: new Map(), approved: false, messages: ['plan'], message: 'plan', mode: 'Explorer', attachment: null, prompt: ''
  };
}
const branches = {main: createBranch(), 'shift-swaps': createBranch()};
Object.assign(branches['shift-swaps'], {tabs: ['swaps', 'swap-spec'], active: 'swaps', expanded: new Set(['product','swaps']), message: null});
let branch = 'main';
let state = branches[branch];
const sidebarViews = {explorer: 'Entities', git: 'Git history', types: 'Entity types'};
let panel = 'explorer';
let beforeSearch = panel;
const get = id => state.entities[id];
const stale = id => Object.entries(get(id).recorded).some(([ref, version]) => get(ref).version !== version);
const outdated = () => shiftbook.filter(item => stale(item.id));
const flag = '<span class="dot warning" title="Outdated" aria-label="Outdated"></span>';

const tree = $('#tree');
const treePicker = $('[data-do=tree-styles]');
const treeStyles = {old: 'Old style', new: 'New style'};
const treeStyleKey = 'shiftbook.treeStyle';
tree.dataset.style = 'old';
try {
  if (localStorage.getItem(treeStyleKey) === 'new') tree.dataset.style = 'new';
} catch { /* Storage is optional. */ }

function renderTree() {
  const paths = tree.dataset.style === 'old' ? classicTreeGlyphs : glyphs;
  treePicker.title = `Tree style · ${treeStyles[tree.dataset.style]}`;
  function rows(parent) {
    return children(parent).map(({id, name}) => {
      const group = children(id).length > 0;
      const expanded = state.expanded.has(id);
      const selected = id === state.active;
      const toggle = group ? `<button class="tool" aria-expanded="${expanded}" data-do="toggle" data-id="${id}" aria-label="${expanded ? 'Collapse' : 'Expand'} ${name}">${icon(expanded ? 'collapse' : 'expand', paths)}</button>` : '';
      const dot = stale(id) || (!expanded && descendants(id).some(item => stale(item.id)));
      return `<li><div class="tree-row ${group ? '' : 'leaf'} ${selected ? 'current' : ''}">
        ${toggle}${button('open', name, `${icon(symbol(id), paths)}<span class="clip">${name}</span>${dot ? flag : ''}`, 'tree-name', id)}
        </div>${expanded ? `<ul>${rows(id)}</ul>` : ''}</li>`;
    }).join('');
  }
  tree.innerHTML = `<ul>${rows(null)}</ul>`;
  $('#tree .current .tree-name')?.setAttribute('aria-current', 'page');
  const count = outdated().length;
  $('#fresh').innerHTML = count ? `${flag}${count} outdated` : `${icon('ready')}All fresh`;
  $('#fresh').disabled = count === 0;
  $('#branch').innerHTML = `${icon('branch')}<span class="clip">${branch}</span>${icon('down')}`;
}
const dirty = id => id in state.edits && state.edits[id] !== get(id).body;
function fitTabs() {
  const tabs = $('#tabs');
  const more = $('[data-do=tab-list]');
  const compact = $('main').clientWidth <= 475;
  const available = tabs.clientWidth + (more.hidden ? 0 : more.offsetWidth + 5);
  more.hidden = compact ? state.tabs.length < 2 : tabs.scrollWidth <= available;
  tabs.querySelector('.active')?.scrollIntoView({block: 'nearest', inline: 'nearest'});
  $('.path').scrollLeft = $('.path').scrollWidth;
}
new ResizeObserver(fitTabs).observe($('#tabbar'));
function renderTabs() {
  $('#tabs').innerHTML = state.tabs.map(id => {
    const title = titleOf(id);
    const active = state.active === id;
    return `<div class="tab ${active ? 'active' : ''}">
      <button data-do="open" data-id="${id}" title="${title}" ${active ? 'aria-current="page"' : ''}>
        ${icon(symbol(id))}<span class="clip">${title}</span>${dirty(id) ? '<span class="dot" role="img" aria-label="Unsaved changes"></span>' : ''}
      </button>
      ${button('close', `Close ${title}`, icon('close'), 'tool', id)}
    </div>`;
  }).join('');
  fitTabs();
  $('[data-do=back]').disabled = !state.past.length;
  $('[data-do=forward]').disabled = !state.future.length;
}

function openTab(id, record = true) {
  if (record && state.active && state.active !== id) {
    state.past.push(state.active);
    state.future = [];
  }
  state.active = id;
  if (id && !state.tabs.includes(id)) state.tabs.push(id);
  if (byId[id]) parents(id).forEach(key => state.expanded.add(key));
  closeDrawers();
  render();
  $('#tree .current')?.scrollIntoView({block:'nearest'});
}
function travel(from, to) {
  if (!from.length) return;
  if (state.active) to.push(state.active);
  openTab(from.pop(), false);
}
function closeTab(id) {
  const index = state.tabs.indexOf(id);
  if (index < 0) return;
  if (dirty(id)) {
    showMenu('Unsaved changes in '+titleOf(id), button('open', 'Continue editing', 'Continue editing', '', id)
      +button('save-close', 'Save changes and close', 'Save and close','',id)
      +button('discard-close','Discard changes and close','Discard and close','negative',id));
    return;
  }
  delete state.edits[id];
  state.buffers.get(id)?.node.remove();
  state.buffers.delete(id);
  state.tabs.splice(index, 1);
  if (state.active === id) openTab(state.tabs[index] || state.tabs.at(-1) || null, false);
  else renderTabs();
}

function renderStatus(id) {
  const item = get(id);
  const trail = parents(id).map(key => button('open', titleOf(key), titleOf(key), '', key));
  if (item?.type === 'File' && document.documentElement.dataset.design === 'original') {
    const name = escapeHtml(item.name);
    trail.push(`<span class="clip" aria-current="page" title="${name}">${name}</span>`);
  }
  $('.path').innerHTML = trail.join('<span aria-hidden="true">/</span>') || button('home', 'Show workspace', 'Shiftbook', '');
  $('.path').scrollLeft = $('.path').scrollWidth;
  $('#save-code').hidden = item?.type !== 'File' || !dirty(id);
  const ask = $('.statusline [data-do=ask]');
  ask.hidden = !item;
  ask.dataset.id = id;
  ask.title = item ? 'Ask about ' + item.name : '';
  const masthead = $('#masthead');
  masthead.hidden = item?.type !== 'File';
  masthead.textContent = masthead.hidden ? '' : item.name;
}

function renderLeft() {
  renderTree();
  $('#commits').innerHTML = gitHistory[branch].map(({hash, subject, author, when}) =>
    button('open', subject, `<span>${subject}</span><small class="row"><span class="hash">${hash}</span>${author}<span class="spacer"></span>${when}</small>`,
      'result' + (state.active === hash ? ' selected' : ''), hash)
  ).join('');
  const types = [...new Set(shiftbook.map(item => item.type))].sort();
  $('#type-list').innerHTML = types.map(type => {
    const n = shiftbook.filter(item => item.type === type).length;
    return button('type', type, `${icon('types')}${type}<span class="spacer"></span><small>${n}</small>`, '', type);
  }).join('');
  filterEntities();
}

function searchText(input) {
  const term = input.value.trim();
  const pattern = new RegExp('(' + term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + ')', 'i');
  const matches = text => pattern.test(text);
  function highlight(text) {
    if (!term) return escapeHtml(text);
    return text.split(pattern).map((part, i) => i % 2 ? `<mark>${escapeHtml(part)}</mark>` : escapeHtml(part)).join('');
  }
  function excerpt(text) {
    const index = text.search(pattern);
    let start = Math.max(0, index - 20);
    let end = index + term.length + 36;
    if (start) {
      const gap = text.slice(start, index).search(/\s/);
      if (gap >= 0) start += gap;
    }
    if (end < text.length) end = Math.max(index + term.length, text.lastIndexOf(' ', end));
    return (start ? '…' : '') + highlight(text.slice(start, end).trim()) + (end < text.length ? '…' : '');
  }
  return {matches, highlight, excerpt};
}

function navigateResults(event, list) {
  if (event.isComposing || !['ArrowUp', 'ArrowDown', 'Enter'].includes(event.key)) return;
  const picked = list.querySelector('.picked');
  if (!picked) return;
  event.preventDefault();
  if (event.key === 'Enter') return picked.click();
  const rows = [...list.querySelectorAll(':scope > button')];
  const next = rows[(rows.indexOf(picked) + (event.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length];
  picked.classList.remove('picked');
  next.classList.add('picked');
  next.scrollIntoView({block: 'nearest'});
}

const noResults = '<small role="status">No matches. Try a shorter search.</small>';
const filter = $('#filter');
const resultsList = $('#matches');
function filterEntities(reset = false) {
  const {matches, highlight, excerpt} = searchText(filter);
  const rows = [];
  for (const {id, name, type} of shiftbook) {
    const {brief, body = ''} = get(id);
    const byName = matches(name);
    const detail = byName ? parents(id).map(titleOf).join(' / ') || type : [brief, state.edits[id] ?? body].find(matches);
    if (detail === undefined) continue;
    rows.push({id, name, byName, detail});
  }
  rows.sort((a,b) => b.byName - a.byName);
  const picked = (!reset && rows.find(row => row.id === state.active)) || rows[0];
  resultsList.innerHTML = rows.map(({id, name, byName, detail}) => button('open', name,
    `<span class="row">${icon(symbol(id))}<span class="clip">${highlight(name)}</span></span>` +
    (byName ? `<small class="clip">${escapeHtml(detail)}</small>` : `<small class="excerpt">${excerpt(detail)}</small>`),
    id === picked.id ? 'result picked' : 'result', id)
  ).join('') || noResults;
  if (reset) resultsList.scrollTop = 0;
  else resultsList.querySelector('.picked')?.scrollIntoView({block: 'nearest'});
}
filter.oninput = () => filterEntities(true);
filter.onkeydown = event => navigateResults(event, resultsList);

function renderCommit({subject, author, when, hash, changes}) {
  $('#document').innerHTML = `<div class="scroll"><article>
    <div class="meta">${icon('branch')}${branch} / <span class="hash">${hash}</span></div>
    <h1>${subject}</h1>
    <p class="brief">${author} committed ${when.toLowerCase()}</p>
    ${changes.map(({id, before, after}) => `<section class="change">
      ${button('open', titleOf(id),icon(symbol(id))+titleOf(id)+icon('jump'),'',id)}
      <div class="diff code">
        <div><strong class="negative">− Before</strong>${escapeHtml(before)}</div>
        <div><strong class="positive">+ After</strong>${escapeHtml(after)}</div>
      </div>
    </section>`).join('')}
  </article></div>`;
}
function renderAgent() {
  const {mode, attachment, message, approved} = state;
  $('#prompt').value = state.prompt;
  $('#prompt').placeholder = mode === 'Planner' ? 'Describe a change…' : `Ask about ${attachment ? titleOf(attachment) : 'Shiftbook'}…`;
  $('#send').disabled = !state.prompt.trim();
  $('#mode').innerHTML = `${mode}${icon('down')}`;
  $('#context').innerHTML = attachment ? button('detach', 'Remove '+titleOf(attachment), `${icon(symbol(attachment))}<span class="clip">${titleOf(attachment)}</span>${icon('close')}`, '') : '';
  if (message === 'plan') {
    const label = approved ? 'View plan' : 'Review plan';
    $('#answer').innerHTML = `
      <p class="request">Let returning members skip setup and go straight to their weekly schedule.</p>
      <h2 class="row">${icon('ready')}${approved ? 'Plan applied' : 'Plan ready'}<span class="spacer"></span><small>${approved ? 'Just now' : '2m ago'}</small></h2>
      <p>${approved ? 'I updated the setup requirements and welcome checklist.' : 'I’ve prepared two changes. New members will still see the checklist when they sign in.'}</p>
      <div class="files">${Object.keys(replacements).map(id => button('open', titleOf(id),
        `${icon(symbol(id))}<span class="clip">${titleOf(id)}</span><span class="spacer"></span><span class="positive">+1</span><span class="negative">−1</span>`, '', id)).join('')}</div>
      <div class="row">${button('open', label, label + icon('arrow'), 'solid','plan')}</div>`;
  } else {
    $('#answer').innerHTML = message ? `<p class="request">${escapeHtml(message.text)}</p><h2 class="row">${icon('agent')}${message.role}</h2><p>${message.answer}</p>` :
      `<p class="empty">${icon('agent')}Ask about Shiftbook or plan a change.</p>`;
  }
}
function render() {
  renderTabs();
  renderLeft();
  renderAgent();
  const id = state.active;
  const item = get(id);
  renderStatus(id);
  $('#document').hidden = item?.type === 'File';
  if ($('#document').hidden) $('#document').replaceChildren();
  for (const editor of document.querySelectorAll('.source-editor')) {
    editor.hidden = editor !== state.buffers.get(id)?.node;
  }
  document.title = id ? `${titleOf(id)} · Shiftbook · Speca` : 'Shiftbook · Speca';
  if (!id) {
    $('#document').innerHTML = `<div class="doc-empty">${icon('files')}${button('search', 'Open an entity', 'Open an entity  ⌘ K', 'secondary')}</div>`;
  } else if (id === 'plan') renderPlan();
  else if (commitFor(id)) renderCommit(commitFor(id));
  else renderEntity(item);
  if (!item) {
    const ids = id === 'plan' ? Object.keys(replacements) : commitFor(id)?.changes.map(change => change.id) || [];
    $('#details').innerHTML = ids.length ? `<h2>Changed files</h2>${ids.map(key => button('open',titleOf(key),icon(symbol(key))+titleOf(key),'',key)).join('')}` : '<p class="muted">Open an entity to see its details.</p>';
  }
}
function relations(title, items, from) {
  return `<section class="relations"><h2>${title}</h2>${items.map(({id, name}) => {
    const target = from ? id : state.active;
    const entity = get(target);
    const recorded = get(from || id).recorded[target];
    const changed = recorded !== entity.version;
    const version = changed ? `v${recorded} → v${entity.version}` : 'v'+get(id).version;
    const desc = changed ? `${get(from || id).name} uses ${entity.name} v${recorded}, now v${entity.version}` : name;
    return button('open', desc, `${icon(symbol(id))}<span class="clip">${name}</span><span class="spacer"></span><span class="version ${changed ? 'warning' : 'muted'}">${version}</span>`, '', id);
  }).join('')}</section>`;
}

// Link a symbol under the caret to its entry in Details. Hovering a dependency takes precedence.
function previewReference() {
  const buffer = state.buffers.get(state.active);
  if (!buffer) return;
  const link = $('#details .relations button:is(:hover, :focus-visible)');
  const id = link?.dataset.id || buffer.reference;
  let matched = false;
  for (const token of buffer.node.querySelectorAll('[data-ref]')) {
    if (token.classList.toggle('reference-match', token.dataset.ref === id)) matched = true;
  }
  for (const row of document.querySelectorAll('#details .relations button')) {
    row.classList.toggle('reference-match', matched && row.dataset.id === id);
  }
}

function renderInspector(item) {
  const {name, type, brief, id, version} = item;
  const refs = dependencies(item).map(get);
  const usedBy = users(id).filter(other => other.parent !== id);
  const review = id in replacements && !state.approved;
  const status = stale(id) ? `<span class="warning row">${flag}Outdated</span>` :
    `<span class="positive row">${icon('ready')}Fresh</span>`;
  $('#details').innerHTML = `
    <div class="detail-title">
      ${type === 'File' ? '' : `<h2 class="item-name">${name}</h2>`}
      <p>${brief}</p>
    </div>
    <dl class="facts">
      <div><dt>Type</dt><dd>${type}</dd></div>
      <div><dt>Version</dt><dd>v${version}</dd></div>
      <div><dt>Status</dt><dd>${status}</dd></div>
      <div><dt>Agent autonomy</dt><dd><button data-do="autonomy">${item.autonomy || 'Ask first'}${icon('down')}</button></dd></div>
    </dl>
    ${refs.length ? relations('Depends on', refs, id) : ''}
    ${usedBy.length ? relations('Used by', usedBy) : ''}
    ${review ? `<section class="relations"><h2>Pending plan</h2>${button('open', planName, icon('plan')+'<span class="clip">'+planName+'</span>','','plan')}</section>` : ''}`;
  $('#details').scrollTop = 0;
  if (type !== 'File') return;
  for (const link of document.querySelectorAll('#details .relations button')) {
    link.onpointerenter = link.onpointerleave = link.onfocus = link.onblur = previewReference;
  }
  previewReference();
}

// Keep each open file's native editing session intact across tab switches.
function renderSource({id, name, body}) {
  const session = state;
  if (session.buffers.has(id)) return;
  const buffer = {node: document.createElement('div')};
  session.buffers.set(id, buffer);
  $('#view').append(buffer.node);
  const files = dependencies(get(id)).map(get).filter(item => item.type === 'File');
  const references = new Map(files.map(file => [file.name.replace(/\.[^.]+$/, ''), file.id]));
  mountSourceEditor(buffer.node, {
    name, text: body, references,
    onReference(reference) {
      buffer.reference = reference;
      if (session === state && id === state.active) previewReference();
    },
    onChange(value) {
      const wasDirty = dirty(id);
      if (value === session.entities[id].body) delete session.edits[id];
      else session.edits[id] = value;
      if (dirty(id) !== wasDirty) {
        $('#save-code').hidden = !dirty(id);
        renderTabs();
      }
    }
  });
}
function renderEntity(item) {
  renderInspector(item);
  if (item.type === 'File') return renderSource(item);
  const {name, body, id} = item;
  const editing = id in state.edits;
  const links = children(id).map(child => button('open', child.name,
    `${icon(symbol(child.id))}<span class="clip">${child.name}</span>${stale(child.id) ? flag : ''}<span class="spacer"></span>${icon('forward')}`, '', child.id)).join('');
  const sections = id === 'setup-spec' ? ['Audience', 'Required information', 'Saved progress'] : [];
  const content = sections.length && body.split('\n\n').length === sections.length ?
    body.split('\n\n').map((p,i) => `<h2>${sections[i]}</h2><p>${escapeHtml(p)}</p>`).join('') : escapeHtml(body || '');
  $('#document').innerHTML = `<div class="scroll"><article class="document">
    <header class="row"><h1>${name}</h1><span class="spacer"></span>
      ${body !== undefined && !editing ? button('edit','Edit content',icon('design')+'Edit', 'edit') : ''}
    </header>
    ${editing ? `<textarea aria-label="Edit content" class="content-input">${escapeHtml(state.edits[id])}</textarea>
      <div class="row">${button('save','Save in prototype','Save changes','solid')}${button('cancel-edit','Cancel edit','Cancel','secondary')}</div>`
      : body ? `<div class="copy">${content}</div>` : ''}
    ${links ? `<section class="relations">${links}</section>` : ''}
  </article></div>`;
  if (editing) $('.content-input').oninput = event => {
    const previous = dirty(id);
    state.edits[id] = event.target.value;
    if (previous !== dirty(id)) renderTabs();
  };
}
function renderPlan() {
  const changed = Object.keys(replacements);
  const relevant = [...changed, ...changed.flatMap(id => dependencies(get(id)))];
  const conflict = relevant.find(id => get(id).version !== byId[id].version || dirty(id));
  const compare = changed.map(id => `<section class="change">
    ${button('open', titleOf(id),icon(symbol(id))+titleOf(id)+icon('jump'),'',id)}
    <div class="diff">
      <div><strong class="negative">− Original</strong>${byId[id].body.split('\n')[0]}</div>
      <div><strong class="positive">+ ${state.approved ? 'Applied' : 'Proposed'}</strong>${replacements[id]}</div>
    </div>
  </section>`).join('');
  $('#document').innerHTML = `<div class="scroll"><article>
    <div class="meta">${icon('plan')}Planner<span>/</span>${state.approved ? 'Applied' : 'Review'}<span>/</span>2 files</div>
    <h1>${planName}</h1>
    <p class="brief">Keep the setup checklist for new members. Send everyone who already has a profile straight to their week.</p>
    ${compare}
    ${state.approved ? `<div class="plan-actions row positive">${icon('ready')}Applied to the sample workspace</div>` :
      conflict ? `<p class="plan-actions warning">This plan uses an earlier version of ${titleOf(conflict)}.</p>${button('open','Inspect changes','Inspect changes','secondary',conflict)}` :
      `<div class="row plan-actions">${button('approve','Apply to sample workspace','Approve plan','solid')}
        ${button('revise','Request changes','Request changes','secondary')}</div>`}
    <section class="relations"><h2>Outside this plan</h2>
      <p>Check how the sign-in policy identifies returning members.</p>
      ${button('open','onboarding-policy.ts',icon('fileCode')+'onboarding-policy.ts'+icon('jump'),'','setup-policy')}
    </section>
  </article></div>`;
}
function approve() {
  for (const [id, text] of Object.entries(replacements)) {
    const entity = get(id);
    delete state.edits[id];
    entity.body = entity.body.replace(/^[^\n]+/, text);
    entity.version++;
    for (const ref of dependencies(entity)) entity.recorded[ref] = get(ref).version;
  }
  state.approved = true;
  render();
  notify('Plan applied in the prototype');
}

let noticeTimeout;
function notify(text) {
  clearTimeout(noticeTimeout);
  $('#notice').textContent = text;
  $('#notice').hidden = false;
  noticeTimeout = setTimeout(() => $('#notice').hidden = true, 3100);
}

function focusAgent() {
  setRightTab('agent');
  renderAgent();
  $('#prompt').focus();
}
function replyLink(id) {
  return button('open', titleOf(id), titleOf(id), 'reply-link', id);
}
// The Explorer uses the fixture only. Planner requests stay local as drafts.
function answerQuestion(text) {
  const q = text.toLowerCase();
  const match = shiftbook.find(item => q.includes(item.name.toLowerCase()));
  const entity = get(state.attachment || match?.id || state.active);
  if (/outdated|stale|fresh/.test(q)) {
    const items = outdated();
    return items.length ? 'Outdated entities include '+items.map(item => replyLink(item.id)).join(', ')+'.' : 'Every entity is fresh.';
  }
  if (entity) {
    if (/used by|relies|impact|affected|depends on (it|this)/.test(q)) {
      const linked = users(entity.id);
      return linked.length ? linked.map(item => replyLink(item.id)).join(', ')+' use this entity.' : 'No other entity uses this yet.';
    }
    if (/version|revision/.test(q)) return `${replyLink(entity.id)} is at v${entity.version}.`;
    const refs = dependencies(entity);
    return `${replyLink(entity.id)}<br>${entity.brief}${refs.length ? '<br>Depends on '+refs.map(replyLink).join(', ')+'.' : ''}`;
  }
  const keywords = q.match(/[a-z]{4,}/g) || [];
  const matches = shiftbook.filter(item => keywords.some(word => item.name.toLowerCase().includes(word))).slice(0, 3);
  return matches.length ? 'Related entities include '+matches.map(item => replyLink(item.id)).join(', ')+'.' :
    'This prototype can find entities and show their dependencies. Try “What’s outdated?” or attach an entity with +.';
}
$('#prompt').oninput = event => {
  state.prompt = event.target.value;
  $('#send').disabled = !state.prompt.trim();
};
$('#prompt').onkeydown = event => {
  if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
    event.preventDefault();
    $('#composer').requestSubmit();
  }
};
$('#composer').onsubmit = event => {
  event.preventDefault();
  const text = state.prompt.trim();
  if (!text) return;
  const planner = state.mode === 'Planner';
  const answer = planner ? `Draft saved in this prototype. ${replyLink('plan')} is the sample plan available for review.` : answerQuestion(text);
  state.message = {role: state.mode, text, answer, attachment: state.attachment};
  state.messages.unshift(state.message);
  state.prompt = '';
  renderAgent();
  $('#answer').scrollTop = 0;
};

const palette = $('#palette');
const query = $('#query');
const options = $('#options');
function showMenu(title, html, search = false) {
  $('#entry').hidden = !search;
  palette.setAttribute('aria-label', title);
  options.innerHTML = title ? `<h2 class="row">${title}<span class="spacer"></span>${button('dismiss','Close',icon('close'))}</h2>${html}` : html;
  if (!palette.open) palette.showModal();
  options.scrollTop = 0;
  if (search) query.focus();
  else (options.querySelector('[data-do]:not([data-do=dismiss])') || options.querySelector('button')).focus();
}

function choose(title, items, selected, action, labels = {}, icons = {}) {
  const selector = {role: '#mode', switch: '#branch', permission: '[data-do=autonomy]', panel: '#changeView', 'tree-style': '[data-do=tree-styles]'}[action];
  const anchor = (document.activeElement.matches(selector) ? document.activeElement : $(selector)).getBoundingClientRect();
  palette.classList.add('switcher');
  showMenu('', items.map(id => {
    const label = labels[id] ?? id;
    return button(action, label, `${icons[id] || ''}${label}<span class="spacer"></span>${id === selected ? icon('check') : ''}`, '', id);
  }).join(''));
  palette.setAttribute('aria-label', title);
  const x = Math.min(innerWidth - palette.offsetWidth - 10, anchor.left);
  const y = anchor.bottom + palette.offsetHeight + 10 < innerHeight ? anchor.bottom + 5 : anchor.top - palette.offsetHeight - 5;
  palette.style.left = `${Math.max(10, x)}px`;
  palette.style.top = `${Math.max(10, y)}px`;
  const current = options.querySelector(`[data-id="${selected}"]`);
  current?.setAttribute('aria-current', 'true');
  current?.focus();
}
palette.onclose = () => {
  $('#changeView').setAttribute('aria-expanded', 'false');
  treePicker.setAttribute('aria-expanded', 'false');
  palette.classList.remove('switcher');
  palette.removeAttribute('style');
};
palette.onkeydown = event => {
  if (event.key === 'Escape' && event.target === query && !event.isComposing) {
    event.preventDefault();
    event.stopPropagation();
    palette.close();
    return;
  }
  if (event.target === query || !['ArrowUp','ArrowDown'].includes(event.key)) return;
  event.preventDefault();
  const buttons = [...options.querySelectorAll('button')];
  const next = buttons.indexOf(event.target) + (event.key === 'ArrowUp' ? -1 : 1);
  buttons[(next + buttons.length) % buttons.length]?.focus();
};

function searchEntities(action = 'open', items = shiftbook, title = '') {
  query.value = '';
  query.placeholder = action === 'context' ? 'Attach an entity…' : 'Find an entity…';
  function paint() {
    const {matches, highlight} = searchText(query);
    const rows = items.filter(({name, type}) => matches(name) || matches(type));
    showMenu(title, rows.map(({id, name, type}, i) => {
      const detail = matches(name) ? parents(id).map(titleOf).join(' / ') : type;
      return button(action, name,
        `${icon(symbol(id))}<span class="clip">${highlight(name)}</span><div class="spacer"></div><small class="clip">${highlight(detail)}</small>${stale(id) ? flag : ''}`,
        i ? '' : 'picked', id);
    }).join('') || noResults, true);
    palette.setAttribute('aria-label', title || query.placeholder);
  }
  query.oninput = paint;
  query.onkeydown = event => navigateResults(event, options);
  paint();
}
palette.onclick = event => {
  if (event.target === palette) palette.close();
};

const keyList = [
  ['Navigate tree and tabs','↑ ↓ ← →'],['Search workspace','⌘ K'],['Focus agent','⌘ L'],
  ['Toggle left sidebar','⌘ B'], ['Toggle right sidebar','⌘ ⌥ B'],
  ['Back / forward','⌘ [  /  ⌘ ]'],['Switch tabs','⌥ 1–9'],['Save edit','⌘ S'],['Keyboard shortcuts','?']
];
const visible = side => !document.body.classList.contains(side+'-hidden');
function syncPanels() {
  const left = visible('left'), right = visible('right');
  const leftDrawer = left && overlay.left.matches;
  const rightDrawer = right && overlay.right.matches;
  $('main').inert = leftDrawer || rightDrawer;
  $('#side').inert = rightDrawer;
  $('#right').inert = leftDrawer;
  for (const pane of document.querySelectorAll('#side .pane')) pane.hidden = pane.id !== panel;
  $('#changeView').innerHTML = (sidebarViews[panel] ?? 'Search') + icon('down');
  $('#activity [data-id=find]').setAttribute('aria-pressed', panel === 'find');
  $('#activity [data-do=fold]').hidden = panel !== 'explorer';
  treePicker.hidden = panel !== 'explorer';
  $('[data-do=sidebar]').setAttribute('aria-expanded', left);
  $('#tabbar [data-do=right]').setAttribute('aria-expanded', right);
  const focus = $('[data-do=focus]');
  focus.innerHTML = icon(!left && !right ? 'restore' : 'focus');
  focus.title = !left && !right ? 'Restore sidebars' : 'Focus editor';
  focus.setAttribute('aria-label', focus.title);
}
function setPanel(side, open, moveFocus = true) {
  const other = side === 'left' ? 'right' : 'left';
  const drawer = overlay[side].matches && open !== visible(side);
  if (open && overlay[other].matches) document.body.classList.add(other+'-hidden');
  document.body.classList.toggle(side+'-hidden', !open);
  syncPanels();
  if (drawer && moveFocus) {
    const control = side === 'left' ? '#tabbar [data-do=sidebar]' : '#tabbar [data-do=right]';
    const close = side === 'left' ? '.side-title .tool' : '.side-tabs [data-do=right]';
    $(open ? close : control).focus({preventScroll: true});
  }
}
function closeDrawers() {
  for (const side of ['left','right']) if (overlay[side].matches) setPanel(side, false);
}
function setRightTab(id) {
  setPanel('right', true);
  for (const tab of document.querySelectorAll('.side-tabs [role=tab]')) {
    const selected = id === tab.dataset.id;
    tab.setAttribute('aria-selected', selected);
    tab.tabIndex = selected ? 0 : -1;
    $('#'+tab.dataset.id).hidden = !selected;
  }
  for (const control of document.querySelectorAll('.side-tabs [data-do=history], .side-tabs [data-do=new]')) control.hidden = id !== 'agent';
}
for (const [side, media] of Object.entries(overlay)) {
  document.body.classList.toggle(side+'-hidden', media.matches);
  media.onchange = () => setPanel(side, !media.matches, false);
}
syncPanels();
let restorePanels = ['left','right'];
function toggleFocus() {
  const shown = ['left','right'].filter(visible);
  if (shown.length) {
    restorePanels = shown;
    shown.forEach(side => setPanel(side, false));
    $('.source-editor:not([hidden]) .source-input, .content-input')?.focus({preventScroll: true});
  } else {
    restorePanels.filter(side => !overlay[side].matches).forEach(side => setPanel(side,true));
  }
}
for (const handle of document.querySelectorAll('.resize')) {
  const side = handle.parentElement;
  const left = side.id === 'side';
  const variable = left ? '--side' : '--right';
  const setWidth = width => {
    const size = Math.round(Math.max(left ? 220 : 265, Math.min(innerWidth * (left ? .25 : .29), width)));
    document.documentElement.style.setProperty(variable, size+'px');
    handle.setAttribute('aria-valuenow', size);
  };
  handle.onpointerdown = event => {
    handle.setPointerCapture(event.pointerId);
    document.body.classList.add('resizing');
    handle.onpointermove = move => setWidth(left ? move.clientX : innerWidth - move.clientX);
    handle.onlostpointercapture = () => {
      document.body.classList.remove('resizing');
      handle.onpointermove = null;
    };
  };
  handle.onkeydown = event => {
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') setWidth(side.offsetWidth + ((event.key === 'ArrowRight') === left ? 16 : -16));
  };
  handle.ondblclick = () => document.documentElement.style.removeProperty(variable);
}
function handle(action, id) {
  switch (action) {
    case 'dismiss': break;
    case 'sidebar': setPanel('left', !visible('left')); break;
    case 'right': setPanel('right', !visible('right')); break;
    case 'tab': setRightTab(id); break;
    case 'tab-list':
      showMenu('Open tabs', state.tabs.map(key => button('open', titleOf(key),
        icon(symbol(key)) + '<span class="clip">' + titleOf(key) + '</span><span class="spacer"></span>' +
        (key === state.active ? icon('check') : ''), '', key)).join(''));
      break;
    case 'dismiss-panel': closeDrawers(); break;
    case 'focus': toggleFocus(); break;
    case 'views':
      $('#changeView').setAttribute('aria-expanded', 'true');
      choose('Sidebar view', Object.keys(sidebarViews), panel, 'panel', sidebarViews);
      break;
    case 'panel': {
      if (panel !== 'find') beforeSearch = panel;
      panel = id === 'find' && panel === 'find' ? beforeSearch : id;
      setPanel('left', true);
      if (panel === 'find') $('#filter').select();
      break;
    }
    case 'styles': browseStyles(); break;
    case 'tree-styles':
      treePicker.setAttribute('aria-expanded', 'true');
      choose('Tree style', Object.keys(treeStyles), tree.dataset.style, 'tree-style', treeStyles,
        {old: icon('expand', classicTreeGlyphs), new: icon('expand')});
      break;
    case 'tree-style':
      tree.dataset.style = id;
      try { localStorage.setItem(treeStyleKey, id); } catch { /* In-memory only. */ }
      renderTree();
      break;
    case 'theme': {
      const dark = document.documentElement.classList.toggle('dark');
      renderThemeButton();
      try { localStorage.setItem(themeKey, dark ? 'dark' : 'light'); } catch { /* In-memory only. */ }
      break;
    }
    case 'search': case 'find': searchEntities(); break;
    case 'keys':
      showMenu('Keyboard shortcuts', keyList.map(([label, key]) => `<div class="key-row row">${label}<div class="spacer"></div><kbd>${key}</kbd></div>`).join(''));
      break;
    case 'back': travel(state.past, state.future); break;
    case 'forward': travel(state.future, state.past); break;
    case 'fold':
      state.expanded.clear();
      renderTree();
      break;
    case 'toggle':
      if (state.expanded.has(id)) state.expanded.delete(id);
      else state.expanded.add(id);
      renderTree();
      $(`[data-do=toggle][data-id="${id}"]`).focus({preventScroll:true});
      break;
    case 'history':
      showMenu('Agent history', state.messages.map((message, i) => {
        const name = message === 'plan' ? planName : message.text;
        return button('message', name, `${icon(message === 'plan' ? 'plan' : 'agent')}<span class="clip">${escapeHtml(name)}</span>`, '', i);
      }).join(''));
      break;
    case 'message':
      state.message = state.messages[id];
      state.mode = state.message.role || 'Explorer';
      state.attachment = state.message.attachment || null;
      focusAgent();
      break;
    case 'new':
      Object.assign(state, {message: null, attachment: null, prompt: '', mode: 'Explorer'});
      focusAgent();
      break;
    case 'mode': choose('Agent role', ['Explorer', 'Planner'], state.mode, 'role'); break;
    case 'role': state.mode = id; focusAgent(); break;
    case 'ask': state.mode = 'Explorer'; state.attachment = id; focusAgent(); break;
    case 'attach': searchEntities('context'); break;
    case 'context': state.attachment = id; focusAgent(); break;
    case 'detach': state.attachment = null; focusAgent(); break;
    case 'outdated': searchEntities('open', outdated(), 'Outdated entities'); break;
    case 'branch': choose('Switch branch', Object.keys(branches), branch, 'switch'); break;
    case 'switch': branch = id; state = branches[branch]; render(); break;
    case 'type': searchEntities('open', shiftbook.filter(item => item.type === id), id); break;
    case 'open': openTab(id); break;
    case 'close': closeTab(id); break;
    case 'home': panel = 'explorer'; setPanel('left',true); break;
    case 'autonomy': choose('Agent autonomy', ['Ask first', 'Act independently'], get(state.active).autonomy || 'Ask first', 'permission'); break;
    case 'permission': get(state.active).autonomy = id; renderInspector(get(state.active)); break;
    case 'edit':
      state.edits[state.active] = get(state.active).body;
      render();
      $('.content-input').focus();
      break;
    case 'discard-close': delete state.edits[id]; closeTab(id); break;
    case 'save-close':
    case 'save': {
      const item = get(action === 'save' ? state.active : id);
      if (!(item.id in state.edits)) break;
      if (item.body !== state.edits[item.id]) {
        item.body = state.edits[item.id];
        item.version++;
        notify('Saved in the prototype');
      }
      delete state.edits[item.id];
      if (action === 'save-close') closeTab(item.id);
      render();
      if (action === 'save') $('.source-editor:not([hidden]) .source-input')?.focus({preventScroll:true});
      break;
    }
    case 'cancel-edit': delete state.edits[state.active]; render(); break;
    case 'approve': approve(); break;
    case 'revise':
      state.mode = 'Planner';
      state.prompt = state.prompt || 'Revise the onboarding plan to ';
      focusAgent();
      $('#prompt').setSelectionRange(state.prompt.length, state.prompt.length);
      break;
  }
}

document.addEventListener('click', event => {
  const target = event.target.closest('button[data-do]');
  if (!target) return;
  const {do: action, id} = target.dataset;
  if (palette.open) palette.close();
  const keyboard = !event.detail;
  const editorTab = target.closest('#tabs');
  handle(action, id);
  if (editorTab && !palette.open) $('#tabs .active button')?.focus({preventScroll:true});
  if (keyboard && !target.isConnected && !palette.open && document.activeElement === document.body) {
    const next = $(`[data-do="${action}"][data-id="${CSS.escape(id || '')}"]`);
    (next || $('#tabs .active button'))?.focus({preventScroll:true});
  }
});

tree.addEventListener('keydown', event => {
  const button = event.target.closest('button');
  if (!button || !event.key.startsWith('Arrow')) return;
  event.preventDefault();
  const id = button.dataset.id;
  const rows = [...document.querySelectorAll('#tree .tree-name')];
  const row = rows.findIndex(el => el.dataset.id === id);
  const expanded = state.expanded.has(id);
  if (event.key === 'ArrowUp') rows[row - 1]?.focus();
  if (event.key === 'ArrowDown') rows[row + 1]?.focus();
  const toggle = button.closest('.tree-row').querySelector('[data-do=toggle]');
  if (event.key === 'ArrowLeft' && !expanded) rows.find(el => el.dataset.id === get(id).parent)?.focus();
  if (event.key === 'ArrowRight' && expanded) rows[row + 1]?.focus();
  if (toggle && (event.key === 'ArrowLeft' && expanded || event.key === 'ArrowRight' && !expanded)) {
    handle('toggle', id);
    $(`.tree-name[data-id="${id}"]`).focus();
  }
});

$('#changeView').onkeydown = event => {
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    event.preventDefault();
    handle('views');
  }
};

for (const list of document.querySelectorAll('#tabs, .side-tabs [role=tablist]')) {
  list.onkeydown = event => {
    if (!['ArrowLeft','ArrowRight','Home','End'].includes(event.key)) return;
    const items = [...list.querySelectorAll('[data-do=open], [role=tab]')];
    const index = items.indexOf(event.target);
    if (index < 0) return;
    event.preventDefault();
    let next = (index + (event.key === 'ArrowLeft' ? -1 : 1) + items.length) % items.length;
    if (event.key === 'Home') next = 0;
    if (event.key === 'End') next = items.length - 1;
    items[next].click();
    list.querySelector('[aria-selected=true], [aria-current=page]')?.focus();
  };
}
document.addEventListener('keydown', event => {
  if (document.querySelector('dialog[open]') || event.isComposing) return;
  const modifier = event.metaKey || event.ctrlKey;
  const key = event.key.toLowerCase();
  const input = event.target.matches('input, textarea, select');
  let action;
  if (modifier) {
    action = {k: 'search', b:event.altKey ? 'right' : 'sidebar', l:'focus-agent', '[':'back', ']':'forward'}[key];
    if (key === 's' && (state.active in state.edits || get(state.active)?.type === 'File')) action = 'save';
  } else if ((!input || event.target.matches('.source-input')) && event.altKey && /^Digit[1-9]$/.test(event.code)) {
    const tab = state.tabs[Number(event.code.at(-1))-1];
    if (tab) {
      event.preventDefault();
      openTab(tab);
      ($('.source-editor:not([hidden]) .source-input') || $('#tabs .active button'))?.focus({preventScroll:true});
    }
    return;
  } else if (key === 'escape' && event.target.closest('#find')) {
    event.preventDefault();
    handle('panel', beforeSearch);
    $('#activity [data-id=find]').focus();
    return;
  } else if (key === 'escape') action = 'dismiss-panel';
  else if (!input && key === '?') action = 'keys';

  if (!action) return;
  event.preventDefault();
  if (action === 'focus-agent') focusAgent();
  else handle(action);
});
render();
