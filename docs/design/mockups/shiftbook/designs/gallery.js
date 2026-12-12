const find = selector => document.querySelector(selector);
const workspace = find('iframe');
const gallery = find('#gallery');
const results = find('#results');
const search = find('input');
const storageKey = 'shiftbook.favoriteDesigns';
const favorites = new Set();
try {
  const saved = JSON.parse(localStorage.getItem(storageKey) || '[]');
  for (const {id} of designs) if (saved.includes(id)) favorites.add(id);
} catch { /* Local previews can have storage disabled. */ }

let selected;
let filter = 'all';
let compareFavorites = false;
function send(action, value) {
  workspace.contentWindow.postMessage({ action, value }, '*');
}
function swatch(design) {
  return `<b class="palette" aria-hidden="true">${design.colors.map(color => `<i style="--color:${color}"></i>`).join('')}</b>`;
}
function mark(button, id) {
  button.setAttribute('aria-pressed', favorites.has(id));
  button.title = favorites.has(id) ? 'Remove from favorites' : 'Add to favorites';
}
function toggleFavorite(id) {
  if (favorites.has(id)) favorites.delete(id);
  else favorites.add(id);
  try { localStorage.setItem(storageKey, JSON.stringify([...favorites])); } catch { /* In-memory only. */ }
  mark(find('#favorite'), selected.id);
  if (!gallery.open) return;
  if (filter === 'saved') renderGallery();
  else {
    mark(find(`[data-pin="${id}"]`), id);
    find('[data-group=saved] small').textContent = favorites.size;
  }
}
function selectDesign() {
  selected = designs.find(item => item.id === location.hash.slice(1)) || designs[0];
  if (location.hash && location.hash !== '#' + selected.id) history.replaceState(null, '', '#' + selected.id);
  const peers = catalog[selected.group];
  find('#current').innerHTML = `${swatch(selected)}<span>${groups[selected.group]} /</span>${selected.name}
    <small>${peers.indexOf(selected) + 1} / ${peers.length}</small>`;
  mark(find('#favorite'), selected.id);
  document.title = selected.name + ' · Shiftbook designs';
  send('style', selected.id);
}
function move(step) {
  const saved = designs.filter(item => favorites.has(item.id));
  const list = compareFavorites && saved.length > 1 && saved.includes(selected) ? saved : designs;
  location.hash = list[(list.indexOf(selected) + step + list.length) % list.length].id;
}
function renderGallery() {
  const labels = { all: 'All', ...groups, saved: 'Favorites' };
  const nav = find('#groups');
  if (!nav.children.length) {
    for (const [id, label] of Object.entries(labels)) {
      const amount = id === 'all' ? designs.length : catalog[id]?.length;
      nav.insertAdjacentHTML('beforeend', `<button data-group="${id}">${label} <small>${amount ?? ''}</small></button>`);
    }
  }
  find('[data-group=saved] small').textContent = favorites.size;
  for (const button of nav.children) button.setAttribute('aria-pressed', button.dataset.group === filter);

  const query = search.value.toLowerCase().trim();
  results.replaceChildren();
  for (const [group, label] of Object.entries(groups)) {
    if (!['all', 'saved', group].includes(filter)) continue;
    const matches = catalog[group].filter(item =>
      (filter !== 'saved' || favorites.has(item.id)) &&
      [label, item.name, item.feature, item.idea, ...(item.sources?.flat() || [])].join(' ').toLowerCase().includes(query)
    );
    if (!matches.length) continue;
    const cards = matches.map(item => `
      <article>
        <button class="card" data-style="${item.id}" aria-current="${item === selected}" title="${item.idea}">
          <img loading="lazy" src="previews/${item.id}.jpg" alt="">
          <span class="caption">${swatch(item)}${item.name}</span>
          <span class="feature">${item.feature}</span>
        </button>
        <button class="pin" data-pin="${item.id}" aria-label="Favorite ${item.name}"><svg><use href="#star"/></svg></button>
      </article>`);
    results.insertAdjacentHTML('beforeend', `<section>${filter === 'all' || filter === 'saved' ? `<h2>${label}</h2>` : ''}<div class="grid">${cards.join('')}</div></section>`);
  }
  for (const button of results.querySelectorAll('.pin')) mark(button, button.dataset.pin);
  if (!results.childElementCount) results.textContent = filter === 'saved' && !favorites.size
    ? 'Select the star on a design to save it here.' : 'No designs match your search.';
}
function browse(group) {
  filter = group;
  search.value = '';
  renderGallery();
  gallery.showModal();
  if (matchMedia('(pointer: coarse)').matches) find('#close').focus();
  find('#groups [aria-pressed=true]').scrollIntoView({block:'nearest', inline:'nearest'});
  results.scrollTop = 0;
  if (group !== 'all') find('.card[aria-current=true]')?.scrollIntoView({block:'nearest'});
}
find('#groups').onclick = event => {
  const group = event.target.closest('button')?.dataset.group;
  if (!group) return;
  filter = group;
  renderGallery();
  results.scrollTop = 0;
};
results.onclick = event => {
  const button = event.target.closest('button');
  if (!button) return;
  if (button.dataset.pin) return toggleFavorite(button.dataset.pin);
  compareFavorites = filter === 'saved';
  gallery.close();
  location.hash = button.dataset.style;
};
search.oninput = () => { renderGallery(); results.scrollTop = 0; };
search.onkeydown = event => {
  if (event.key === 'Enter') results.querySelector('.card')?.click();
};
gallery.onclick = event => {
  if (event.target === gallery && !gallery.matches(':hover')) gallery.close();
};
find('#browse').onclick = () => browse('all');
find('#current').onclick = () => browse(selected.group);
find('#close').onclick = () => gallery.close();
find('#favorite').onclick = () => toggleFavorite(selected.id);
find('#prev').onclick = () => move(-1);
find('#next').onclick = () => move(1);
window.addEventListener('keydown', event => {
  if (gallery.open || event.target.matches('select') || event.metaKey || event.ctrlKey || event.altKey) return;
  if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') move(event.key === 'ArrowRight' ? 1 : -1);
});
window.addEventListener('hashchange', selectDesign);
window.addEventListener('message', event => {
  if (event.source !== workspace.contentWindow) return;
  if (event.data?.action === 'theme') document.documentElement.classList.toggle('light', !event.data.dark);
  if (event.data?.action === 'ready') selectDesign();
});
find('#mode').onclick = () => send('mode');
find('#guide').onclick = () => send('guide');
find('#screen').onchange = event => {
  if (event.target.value) send('screen', event.target.value);
  event.target.value = '';
};
selectDesign();
workspace.src = '../index.html?preview';
