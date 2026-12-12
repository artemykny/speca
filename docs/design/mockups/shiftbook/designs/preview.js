// The comparison page changes styles on the same live workspace.
if (window.parent !== window && location.search === '?preview') {
  const concepts = {
    cove: ['Cove', 'A mint line traces the open file’s parent folders. The selected row flows into the editor.'],
    relay: ['Relay', 'Raised controls surround a recessed code editor. A dark background marks the selected file and active tabs.'],
    plain: ['Plain', 'Compact tabs and muted file names give the document more space. The open file and its parent folders keep their full contrast.'],
    ember: ['Ember', 'Mint highlights strings and apricot marks names. The path and selection count sit below the editor.'],
    dock: ['Dock', 'A smoky sidebar frames a solid writing surface. On desktop, collapse the entity tree to keep the six section icons in reach.'],
    original: ['Paper and ink', 'Warm surfaces frame the editor. Dark ink marks the active tab and primary actions.']
  };
  const sheet = document.createElement('link');
  sheet.rel = 'stylesheet';
  document.head.append(sheet);
  const guide = document.createElement('dialog');
  guide.id = 'design-guide';
  guide.setAttribute('aria-label', 'Design system');
  document.body.append(guide);
  const css = document.createElement('link');
  css.rel = 'stylesheet';
  css.href = 'designs/guide.css';
  document.head.append(css);
  let design = 'original';

  function showGuide() {
    const [name, idea] = concepts[design];
    const tokens = getComputedStyle(document.documentElement);
    const colors = {
      paper: 'Shell', page: 'Page', ink: 'Text', dim: 'Muted',
      action: 'Action', focus: 'Focus', ok: 'Fresh', warn: 'Outdated'
    };
    if (design === 'cove') colors.trail = 'Path';
    if (design === 'relay') colors.selection = 'Selection';
    if (design === 'dock') colors.rail = 'Sidebar';
    if (design === 'ember') {
      colors.mint = 'Strings';
      colors.apricot = 'Names';
    }
    const swatches = Object.entries(colors).map(([key, label]) => {
      const color = tokens.getPropertyValue('--' + key).trim();
      return `<div><div style="background:${color}"></div>${label}<small>${color}</small></div>`;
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
      <small class="measurements"></small>`;
    if (!guide.open) guide.showModal();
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
  sheet.onload = () => {
    fitTabs();
    if (guide.open) showGuide();
  };
  guide.onclick = event => {
    if (event.target === guide && !guide.matches(':hover')) guide.close();
  };
  guide.onkeydown = event => event.stopPropagation();
  window.addEventListener('message', event => {
    if (event.source !== parent || (location.protocol !== 'file:' && event.origin !== self.origin)) return;
    const {action, value} = event.data || {};
    if (action === 'style' && Object.hasOwn(concepts, value)) {
      design = value;
      if (design === 'original') {
        sheet.removeAttribute('href');
        fitTabs();
        if (guide.open) showGuide();
      } else sheet.href = 'designs/' + design + '.css';
    }
    if (action === 'guide') guide.open ? guide.close() : showGuide();
    if (action === 'mode') {
      handle('theme');
      if (guide.open) showGuide();
    }
    if (action === 'screen' && ['schedule-route','setup-spec','plan','agent'].includes(value)) jumpTo(value);
  });
}
