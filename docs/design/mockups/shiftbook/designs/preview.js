// The comparison page changes styles on the same live workspace.
if (window.parent !== window && location.search === '?preview') {
  const root = document.documentElement;
  const modes = new Map();
  let active;
  let cleanup;
  let pending;
  let styles = [];
  function attachControls(id) {
    if (id !== 'modern-generic' && id !== 'zaragoza') return;
    const node = document.createElement(id === 'modern-generic' ? 'nav' : 'div');
    let render;
    const targets = [];
    if (id === 'modern-generic') {
      node.id = 'workspace-shortcuts';
      node.setAttribute('aria-label', 'Workspace shortcuts');
      node.innerHTML = `
        ${button('search', 'Quick open', icon('search') + 'Search<span class="spacer"></span><kbd>⌘ K</kbd>', '')}
        ${button('panel', 'Git history', icon('history') + 'History', '', 'git')}
        ${button('open', 'Onboarding plan', icon('plan') + 'Onboarding plan', '', 'plan')}`;
      $('#activity').before(node);
      targets.push($('#changeView'), $('#tabs'));
      render = () => {
        node.children[1].setAttribute('aria-pressed', panel === 'git');
        node.children[2].setAttribute('aria-current', state.active === 'plan' ? 'page' : 'false');
      };
    } else {
      node.id = 'masthead';
      $('#view').before(node);
      targets.push($('#details'));
      render = () => {
        const item = get(state.active);
        node.hidden = item?.type !== 'File';
        node.innerHTML = node.hidden ? '' :
          `<h1>${escapeHtml(item.name)}</h1>${button('ask', 'Ask about ' + item.name, icon('agent')+'Ask', 'row', item.id)}`;
      };
    }
    const observer = new MutationObserver(render);
    for (const target of targets) observer.observe(target, {childList: true});
    render();
    return () => {
      observer.disconnect();
      node.remove();
    };
  }

  function publishTheme() {
    if (!active) return;
    const dark = root.classList.contains('dark');
    modes.set(active.id, dark);
    parent.postMessage({action: 'theme', dark}, '*');
    if (guide.open) showGuide();
  }
  new MutationObserver(publishTheme).observe(root, {attributes: true, attributeFilter: ['class']});

  async function selectDesign(id) {
    const next = designs.find(item => item.id === id);
    if (!next) return;
    const {group, dark} = next;
    const paths = [];
    if (group !== 'previous') paths.push('foundation');
    if (id !== 'original') paths.push(id);

    // Keep the current view intact until every new stylesheet is available.
    const sheets = pending = paths.map(path => {
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.media = 'not all';
      link.href = 'designs/' + path + '.css';
      return link;
    });
    await Promise.all(sheets.map(link => new Promise(resolve => {
      link.onload = link.onerror = resolve;
      document.head.insertBefore(link, css);
    })));
    if (sheets !== pending) {
      sheets.forEach(link => link.remove());
      return;
    }
    cleanup?.();
    styles.forEach(link => link.remove());
    styles = sheets;
    active = next;
    root.dataset.group = group;
    root.dataset.design = id;
    const changeMode = root.classList.contains('dark') !== (modes.get(id) ?? !!dark);
    if (changeMode) handle('theme');
    for (const link of styles) link.media = 'all';
    cleanup = attachControls(id);
    fitTabs();
    if (!changeMode) publishTheme();
  }

  const guide = document.createElement('dialog');
  guide.id = 'design-guide';
  guide.setAttribute('aria-label', 'Design system');
  document.body.append(guide);
  const css = document.createElement('link');
  css.rel = 'stylesheet';
  css.href = 'designs/guide.css';
  document.head.append(css);

  function showGuide() {
    const {id: design, name, idea, sources = []} = active;
    const colors = {
      paper: 'Shell', page: 'Page', ink: 'Text', dim: 'Muted',
      action: 'Action', focus: 'Focus', ok: 'Fresh', warn: 'Outdated'
    };
    if (design === 'cove') colors.trail = 'Path';
    if (design === 'ember') {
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
        <div class="tree-row current"><button class="tree-name">${icon('fileCode')}WeeklySchedule.tsx</button></div>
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
  guide.onclick = event => {
    if (event.target === guide && !guide.matches(':hover')) guide.close();
  };
  guide.onkeydown = event => event.stopPropagation();
  window.addEventListener('message', event => {
    if (event.source !== parent || (location.protocol !== 'file:' && event.origin !== self.origin)) return;
    const {action, value} = event.data || {};
    if (action === 'style' && typeof designs !== 'undefined') return selectDesign(value);
    if (!active) return;
    if (action === 'guide') guide.open ? guide.close() : showGuide();
    if (action === 'mode') handle('theme');
    if (action === 'screen' && ['schedule-route','setup-spec','plan','agent'].includes(value)) jumpTo(value);
  });
  const script = document.createElement('script');
  script.src = 'designs/catalog.js';
  script.onload = () => parent.postMessage({action: 'ready'}, '*');
  document.head.append(script);
}
