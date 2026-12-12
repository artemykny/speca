'use strict';

const designs = [
  {
    id: 'zaragoza', name: 'Zaragoza', feature: 'File titles and a blue selection dot',
    idea: 'The file name heads the editor. On wider screens, tabs sit below the code.',
    sources: [['Javi’s portfolio', 'https://www.javii.es/']]
  },
  {
    id: 'overprint', name: 'Overprint', feature: 'Fluorescent reference marks',
    idea: 'Fluorescent blocks identify the open tab, active entity and file references. Hover or focus a dependency to locate the matching name in code.',
    sources: [['Kinetic typography', 'https://cdn.bestdesignsonx.com/amplify_video/2120894576604987392/vid/avc1/1900x2160/u-Vlsj3Ptp2Ykcas.mp4']]
  },
  {
    id: 'ember', name: 'Ember', feature: 'Lower status bar',
    idea: 'Green highlights strings and orange marks names. The path and selection count sit below the editor.'
  },
  {
    id: 'original', name: 'Original', feature: 'Rounded tabs and a framed editor',
    idea: 'The active file, tree row and sidebar tab share a neutral highlight.'
  }
];

const gallery = $('#gallery');
const guide = $('#design-guide');
const results = $('#results');
const storageKey = 'shiftbook.favoriteDesigns';
const favorites = new Set();
try {
  const saved = JSON.parse(localStorage.getItem(storageKey) || '[]');
  for (const {id} of designs) if (saved.includes(id)) favorites.add(id);
} catch { /* Local previews can have storage disabled. */ }

let active;
let savedOnly = false;
const picker = $('[data-do=styles]');

// The workspace keeps its editor buffers, panels and light/dark setting.
function selectDesign() {
  active = designs.find(item => item.id === location.hash.slice(1)) || designs.find(item => item.id === 'original');
  if (location.hash && location.hash !== '#' + active.id) history.replaceState(null, '', '#' + active.id);
  document.documentElement.dataset.design = active.id;
  for (const sheet of document.querySelectorAll('link[data-styles]')) {
    sheet.media = sheet.dataset.styles.split(' ').includes(active.id) ? 'all' : 'not all';
  }
  picker.title = `Choose workspace style · ${active.name}`;
  $('#guide').title = `${active.name} design guide`;
  renderStatus(state.active);
  fitTabs();
  if (gallery.open) renderGallery();
  if (guide.open) showGuide();
}

function renderGallery() {
  $('#saved').setAttribute('aria-pressed', savedOnly);
  const suffix = document.documentElement.classList.contains('dark') ? '-dark' : '';
  const choices = designs.filter(item => !savedOnly || favorites.has(item.id));
  results.innerHTML = choices.map(item => `
    <div class="choice">
      <button class="card" data-style="${item.id}" aria-current="${item === active}">
        <img src="previews/${item.id}${suffix}.jpg" width="544" height="340" alt="">
        <span class="caption">${item.name}${item === active ? icon('check') : ''}</span>
        <small>${item.feature}</small>
      </button>
      <button class="pin" data-pin="${item.id}" aria-label="Favorite ${item.name}" aria-pressed="${favorites.has(item.id)}"
        title="${favorites.has(item.id) ? 'Remove from favorites' : 'Add to favorites'}">${icon('star')}</button>
    </div>`).join('');
  if (!choices.length) results.innerHTML = '<p>Star a style to save it here.</p>';
}

function browseStyles() {
  savedOnly = false;
  renderGallery();
  gallery.showModal();
  results.querySelector('[aria-current=true]').focus({preventScroll: true});
}

$('#saved').insertAdjacentHTML('afterbegin', icon('star'));
$('#close-gallery').innerHTML = icon('close');
$('#close-gallery').onclick = () => gallery.close();
$('#saved').onclick = () => {
  savedOnly = !savedOnly;
  renderGallery();
};
results.onclick = event => {
  const target = event.target.closest('button');
  if (!target) return;
  const {pin, style} = target.dataset;
  if (pin) {
    if (favorites.has(pin)) favorites.delete(pin);
    else favorites.add(pin);
    try { localStorage.setItem(storageKey, JSON.stringify([...favorites])); } catch { /* In-memory only. */ }
    renderGallery();
    ($(`[data-pin="${pin}"]`) || $('#saved')).focus({preventScroll: true});
    return;
  }
  gallery.close();
  location.hash = style;
};
$('#guide').insertAdjacentHTML('afterbegin', icon('product'));
$('#guide').onclick = () => {
  gallery.close();
  showGuide();
};
$('#screen').onchange = event => {
  if (event.target.value) {
    gallery.close();
    jumpTo(event.target.value);
    event.target.value = '';
  }
};
for (const dialog of [gallery, guide]) {
  dialog.onclick = event => {
    if (event.target === dialog && !dialog.matches(':hover')) dialog.close();
  };
}
window.addEventListener('hashchange', selectDesign);
selectDesign();

function showGuide() {
  const {name, idea, sources = []} = active;
  const colors = {
    paper: 'Shell', page: 'Page', ink: 'Text', dim: 'Muted',
    ...(active.id === 'original' ? {line: 'Divider', selected: 'Selection'} : {action: 'Action', focus: 'Focus'}),
    ok: 'Fresh', warn: 'Outdated'
  };
  if (active.id === 'ember') {
    colors.mint = 'Strings';
    colors.apricot = 'Names';
  }
  const swatches = Object.entries(colors).map(([key, label]) => {
    return `<div><div style="background:var(--${key})"></div>${label}<small></small></div>`;
  });
  guide.innerHTML = `
    <header class="row"><h1>${name}</h1><div class="spacer"></div>
      <button class="tool" aria-label="Close design system">${icon('close')}</button>
    </header>
    <p class="brief">${idea}</p>
    <section class="swatches">${swatches.join('')}</section>
    <section class="specimen">
      <h1>Weekly schedule</h1>
      <p class="copy">Show all shifts in the team’s time zone.</p>
      <div class="tree-row current"><button class="tree-name">${icon('fileCode')}<span class="clip">WeeklySchedule.tsx</span></button></div>
    </section>
    <div class="row"><button class="solid">Review plan</button><button class="secondary">View details</button></div>
    <small class="measurements"></small>
    <div class="sources">${sources.map(([label, url]) =>
      `<a href="${url}" target="_blank" rel="noopener noreferrer">${label} ↗</a>`).join('')}</div>`;
  if (!guide.open) guide.showModal();
  for (const label of guide.querySelectorAll('.swatches small')) {
    const color = getComputedStyle(label.previousElementSibling).backgroundColor;
    const rgb = color.match(/^rgb[(](.*)[)]$/);
    label.textContent = rgb ? '#' + rgb[1].split(',').map(n => (+n).toString(16).padStart(2, '0')).join('') : color;
  }
  guide.querySelector('.tool').onclick = () => guide.close();
  for (const sample of guide.querySelectorAll('.specimen > *')) sample.before(document.createElement('small'));
  measureSamples();
  guide.querySelector('.tree-name').onclick = () => jumpTo('schedule-route');
  guide.querySelector('.solid').onclick = () => jumpTo('plan');
  guide.querySelector('.secondary').onclick = () => { guide.close(); setRightTab('details'); };
}
function measureSamples() {
  if (!guide.open) return;
  for (const label of guide.querySelectorAll('.specimen small')) {
    const sample = label.nextElementSibling;
    const typography = getComputedStyle(sample.firstElementChild || sample);
    const font = typography.fontFamily.split(',')[0].replaceAll('"','').replace('-apple-system','System');
    label.textContent = `${font} · ${+parseFloat(typography.fontSize).toFixed(1)} px`;
  }
  const row = guide.querySelector('.tree-row');
  const button = guide.querySelector('.solid');
  const radius = Math.min(parseFloat(getComputedStyle(button).borderTopLeftRadius), button.offsetHeight / 2);
  guide.querySelector('.measurements').textContent =
    `Row height ${row.offsetHeight} px · Button height ${button.offsetHeight} px · Corner radius ${radius} px`;
}
window.addEventListener('resize', measureSamples);
function jumpTo(screen) {
  guide.close();
  if (screen === 'agent') setRightTab('agent');
  else {
    setRightTab('details');
    openTab(screen);
  }
}
