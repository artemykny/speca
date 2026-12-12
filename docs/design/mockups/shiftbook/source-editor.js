'use strict';

function mountSourceEditor(container, {name, text, references, onChange, onSelection}) {
  container.classList.add('source-editor');
  container.innerHTML = `
    <pre class="source-gutter" aria-hidden="true"></pre>
    <pre class="source-code" aria-hidden="true"></pre>
    <textarea class="source-input" wrap="off" spellcheck="false" autocorrect="off" autocapitalize="off" autocomplete="off"></textarea>`;
  const [gutter, code, input] = container.children;
  input.setAttribute('aria-label', name);
  input.setAttribute('aria-description', 'Press Escape then Tab to leave the editor.');
  input.value = text;
  input.setSelectionRange(0, 0);

  // The textarea owns text, selection and undo. Only the read-only mirror gets colored.
  const tokens = /\/\/.*|\/\*[\s\S]*?(?:\*\/|$)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?|`(?:\\.|[^`\\])*`?|\b\d+(?:\.\d+)?\b|[\w$]+/g;
  const keywords = new Set('import export from default function return const let var if else for of in new throw async await try catch class extends interface type as typeof true false null undefined'.split(' '));
  function tokenKind(word, pos, source) {
    if (word[0] === '/') return 'comment';
    const tail = source.slice(pos + word.length);
    if (/^["'`]/.test(word)) return /^\s*:/.test(tail) ? 'property' : 'string';
    if (/^\d/.test(word)) return 'number';
    if (keywords.has(word)) return 'keyword';
    if (/^\s*\(/.test(tail) || /<\/?$/.test(source.slice(Math.max(0, pos - 2), pos))) return 'name';
    if (/^[A-Z]/.test(word)) return 'type';
    if (source[pos - 1] === '.' || /^(?:=\s*[{'"\w]|:)/.test(tail)) return 'property';
  }

  function syncScroll() {
    gutter.scrollTop = code.scrollTop = input.scrollTop;
    code.scrollLeft = input.scrollLeft;
  }

  function syncCursor() {
    const {selectionStart, selectionEnd, selectionDirection} = input;
    const offset = selectionDirection === 'backward' ? selectionStart : selectionEnd;
    const lines = input.value.slice(0, offset).split('\n');
    for (const layer of [gutter, code]) {
      layer.querySelector('.current-line')?.classList.remove('current-line');
      layer.children[lines.length - 1]?.classList.add('current-line');
    }
    onSelection(selectionEnd - selectionStart);
  }

  function paint() {
    const source = input.value;
    const rows = document.createDocumentFragment();
    const numbers = document.createDocumentFragment();
    let row, count = 0;
    function nextLine() {
      row = rows.appendChild(document.createElement('span'));
      numbers.appendChild(document.createElement('span')).textContent = ++count;
    }
    function append(text, kind) {
      text.split('\n').forEach((part, i) => {
        if (i) nextLine();
        if (!part) return;
        const reference = references.get(part);
        if (!kind && !reference) return row.append(part);
        const token = row.appendChild(document.createElement('span'));
        if (kind) token.className = 'tok-' + kind;
        if (reference) token.dataset.ref = reference;
        token.textContent = part;
      });
    }
    nextLine();
    let index = 0;
    for (const match of source.matchAll(tokens)) {
      append(source.slice(index, match.index));
      append(match[0], tokenKind(match[0], match.index, source));
      index = match.index + match[0].length;
    }
    append(source.slice(index));
    code.replaceChildren(rows);
    gutter.replaceChildren(numbers);
    syncCursor();
    syncScroll();
  }

  input.oninput = () => {
    paint();
    onChange(input.value);
  };
  input.onscroll = syncScroll;
  input.onselectionchange = syncCursor;
  let leave = false;
  input.onkeydown = event => {
    const exit = leave;
    leave = event.key === 'Escape';
    if (leave) event.stopPropagation();
    if (exit || event.key !== 'Tab' || event.shiftKey || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;
    event.preventDefault();
    // insertText preserves the browser's undo stack for indentation.
    if (!document.execCommand('insertText', false, '  ')) {
      input.setRangeText('  ', input.selectionStart, input.selectionEnd, 'end');
      input.oninput();
    }
  };
  paint();
}
