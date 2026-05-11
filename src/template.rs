//! Build the full HTML page that the WebView renders. CSS and fonts are
//! embedded into the binary at compile time so the .app bundle is fully
//! self-contained — there's no runtime file lookup.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;

const KAMI_SCOPED_CSS: &str = include_str!("../assets/kami.scoped.css");
const KAMI_MARKDOWN_CSS: &str = include_str!("../assets/kami.markdown.css");
const APP_CSS: &str = include_str!("../assets/app.css");

const ZOOM_JS: &str = r#"
(function () {
  var STORAGE_KEY = 'vibe-md.zoom';
  var MIN = 0.5, MAX = 3.0, STEP = 0.1;
  var zoom = parseFloat(localStorage.getItem(STORAGE_KEY)) || 1;
  if (!(zoom >= MIN && zoom <= MAX)) zoom = 1;

  function apply() {
    var z = String(zoom);
    document.documentElement.style.zoom = z;
    if (document.body) document.body.style.zoom = z;
    try { localStorage.setItem(STORAGE_KEY, z); } catch (_) {}
  }
  function clamp(v) { return Math.min(MAX, Math.max(MIN, Math.round(v * 100) / 100)); }
  function zoomIn()    { zoom = clamp(zoom + STEP); apply(); }
  function zoomOut()   { zoom = clamp(zoom - STEP); apply(); }
  function zoomReset() { zoom = 1; apply(); }

  apply();
  document.addEventListener('DOMContentLoaded', apply);

  function onKey(e) {
    if (!(e.metaKey || e.ctrlKey)) return;
    var k = e.key;
    var c = e.code;
    if (k === '=' || k === '+' || c === 'Equal' || c === 'NumpadAdd') {
      e.preventDefault(); e.stopPropagation(); zoomIn();
    } else if (k === '-' || k === '_' || c === 'Minus' || c === 'NumpadSubtract') {
      e.preventDefault(); e.stopPropagation(); zoomOut();
    } else if (k === '0' || c === 'Digit0' || c === 'Numpad0') {
      e.preventDefault(); e.stopPropagation(); zoomReset();
    }
  }
  document.addEventListener('keydown', onKey, true);
  window.addEventListener('keydown', onKey, true);

  function onWheel(e) {
    if (!(e.metaKey || e.ctrlKey)) return;
    e.preventDefault();
    if (e.deltaY < 0) zoomIn(); else if (e.deltaY > 0) zoomOut();
  }
  document.addEventListener('wheel', onWheel, { passive: false, capture: true });
})();
"#;

const FONT_INTER_400: &[u8] = include_bytes!("../assets/fonts/Inter.woff2");
const FONT_INTER_500: &[u8] = include_bytes!("../assets/fonts/Inter-500.woff2");
const FONT_INTER_600: &[u8] = include_bytes!("../assets/fonts/Inter-600.woff2");
const FONT_NEWSREADER: &[u8] = include_bytes!("../assets/fonts/Newsreader.woff2");
const FONT_JETBRAINS: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono.woff2");

fn data_uri_woff2(bytes: &[u8]) -> String {
    let encoded = B64.encode(bytes);
    format!("data:font/woff2;base64,{encoded}")
}

/// Rewrite the Kami stylesheet so font URLs resolve inside the standalone
/// app: small woff2s become base64 data: URIs, and the heavy Tsanger ttfs
/// (which we don't ship) become harmless empty rules so the cascade falls
/// through to system Korean fonts.
fn rewrite_kami_css() -> String {
    let mut css = KAMI_SCOPED_CSS.to_string();
    let pairs: &[(&str, &[u8])] = &[
        ("../assets/kami/fonts/Inter.woff2", FONT_INTER_400),
        ("../assets/kami/fonts/Inter-500.woff2", FONT_INTER_500),
        ("../assets/kami/fonts/Inter-600.woff2", FONT_INTER_600),
        ("../assets/kami/fonts/Newsreader.woff2", FONT_NEWSREADER),
        ("../assets/kami/fonts/JetBrainsMono.woff2", FONT_JETBRAINS),
    ];
    for (orig, bytes) in pairs {
        css = css.replace(orig, &data_uri_woff2(bytes));
    }
    // Strip Tsanger TTF references — we don't ship them; system CJK fonts
    // (Apple SD Gothic Neo, Hiragino) take over via the font-stack fallback.
    css = css.replace(
        "../assets/kami/fonts/TsangerJinKai02-W04.ttf",
        "data:font/ttf;base64,",
    );
    css = css.replace(
        "../assets/kami/fonts/TsangerJinKai02-W05.ttf",
        "data:font/ttf;base64,",
    );
    css
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn build_page(title: &str, body_html: &str, source_label: &str) -> String {
    let kami_css = rewrite_kami_css();
    format!(
        r#"<!doctype html>
<html lang="ko">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title_html}</title>
<style>{kami_css}</style>
<style>{kami_markdown}</style>
<style>{app_css}</style>
</head>
<body>
<div id="app">
  <div class="scroll" data-ctx-allow>
    <div class="kami-prose kami-prose--wide" data-lang="ko">
      {body_html}
    </div>
  </div>
  <div class="statusbar">
    <div class="title">{label_html}</div>
  </div>
</div>
<script>{zoom_js}</script>
</body>
</html>"#,
        title_html = html_escape(title),
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
        label_html = html_escape(source_label),
        body_html = body_html,
        zoom_js = ZOOM_JS,
    )
}

pub fn build_empty_page() -> String {
    let kami_css = rewrite_kami_css();
    format!(
        r#"<!doctype html>
<html lang="ko">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Vibe Markdown</title>
<style>{kami_css}</style>
<style>{kami_markdown}</style>
<style>{app_css}</style>
</head>
<body>
<div id="app">
  <div class="scroll">
    <div class="empty">
      <p>열린 파일이 없습니다.</p>
      <p>Finder 에서 <kbd>.md</kbd> 파일을 더블클릭하거나, 터미널에서</p>
      <p><kbd>vibe-markdown path/to/note.md</kbd></p>
      <p>로 실행해 주세요.</p>
    </div>
  </div>
  <div class="statusbar"><div class="title">Vibe Markdown</div></div>
</div>
<script>{zoom_js}</script>
</body>
</html>"#,
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
        zoom_js = ZOOM_JS,
    )
}

// ---------------------------------------------------------------------------
// Editor template
// ---------------------------------------------------------------------------

const EDITOR_CSS: &str = r#"
#app.editor-shell { gap: 8px; padding: 8px 8px 0; }
.toolbar {
  display: flex; align-items: center; gap: 4px; flex-wrap: wrap;
  padding: 6px 10px; background: var(--bg-soft);
  border-radius: 10px; box-shadow: inset 0 0 0 1px var(--border);
  flex-shrink: 0; user-select: none;
}
.toolbar button {
  appearance: none; background: rgba(255,255,255,0.06);
  color: var(--fg); border: 1px solid var(--border);
  border-radius: 6px; padding: 4px 9px; font-size: 12px;
  font-family: inherit; cursor: pointer; min-width: 28px;
}
.toolbar button:hover { background: rgba(255,255,255,0.10); }
.toolbar button:active { background: rgba(255,255,255,0.14); }
.toolbar button[disabled] { opacity: 0.4; cursor: default; }
.toolbar button.primary {
  background: rgba(216, 166, 87, 0.18);
  border-color: rgba(216, 166, 87, 0.4);
}
.toolbar .sep {
  width: 1px; height: 18px; background: var(--border); margin: 0 4px;
}
.toolbar .spacer { flex: 1; }
.toolbar .label {
  font-size: 12px; color: var(--muted);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 60ch;
}
.toolbar .dirty {
  display: none; font-size: 11px; color: #d8a657;
  padding: 2px 8px; border-radius: 999px;
  background: rgba(216, 166, 87, 0.12);
}
#app.is-dirty .toolbar .dirty { display: inline-block; }

.panes { flex: 1; min-height: 0; display: flex; }
.panes > .scroll, .panes > .edit-pane { flex: 1; min-height: 0; }

#app.mode-source .preview-pane { display: none; }
#app.mode-wysiwyg .edit-pane { display: none; }

/* Hide WYSIWYG-only buttons in source mode and vice versa. */
#app.mode-source .wysiwyg-only { display: none; }

#preview[contenteditable="true"] {
  outline: none;
  caret-color: #d8a657;
}
#preview[contenteditable="true"]:focus { outline: none; }
#preview[contenteditable="true"] *::selection {
  background: rgba(216, 166, 87, 0.35);
}

.edit-pane {
  appearance: none; resize: none;
  background: var(--bg-soft); color: var(--fg);
  border: none; border-radius: 14px;
  padding: 24px clamp(20px, 4vw, 56px);
  box-shadow: inset 0 0 0 1px var(--border);
  font-family: "JetBrains Mono", "SF Mono", "Menlo", Consolas, monospace;
  font-size: 13px; line-height: 1.65;
  outline: none; tab-size: 2;
}
.edit-pane::selection { background: rgba(216, 166, 87, 0.35); }

.toast {
  position: fixed; bottom: 16px; left: 50%; transform: translateX(-50%);
  background: rgba(0,0,0,0.85); color: #fff; padding: 8px 14px;
  border-radius: 8px; font-size: 12px; pointer-events: none;
  opacity: 0; transition: opacity 0.15s ease-out;
  max-width: 80%; text-align: center;
}
.toast.show { opacity: 1; }
"#;

const EDITOR_JS: &str = r#"
(function () {
  var app = document.getElementById('app');
  var btnMode = document.getElementById('btn-mode');
  var btnSave = document.getElementById('btn-save');
  var preview = document.getElementById('preview');
  var editor = document.getElementById('editor');
  var dirty = false;
  var pendingRender = false;

  // ---------------------------------------------------------------------
  // HTML → Markdown serializer (covers the GFM subset Kami renders).
  // ---------------------------------------------------------------------
  function serialize(root) {
    var out = '';
    for (var i = 0; i < root.childNodes.length; i++) {
      out += blockNode(root.childNodes[i], []);
    }
    // Collapse 3+ blank lines and trim trailing whitespace.
    out = out.replace(/\n{3,}/g, '\n\n').replace(/[ \t]+\n/g, '\n');
    return out.replace(/^\n+/, '').replace(/\n+$/, '') + '\n';
  }

  function blockNode(node, listStack) {
    if (node.nodeType === 3) {
      var t = node.textContent;
      if (!t.trim()) return '';
      return escapeText(t).replace(/\n+/g, ' ') + '\n\n';
    }
    if (node.nodeType !== 1) return '';
    var tag = node.tagName.toLowerCase();
    switch (tag) {
      case 'h1': return '# ' + inline(node) + '\n\n';
      case 'h2': return '## ' + inline(node) + '\n\n';
      case 'h3': return '### ' + inline(node) + '\n\n';
      case 'h4': return '#### ' + inline(node) + '\n\n';
      case 'h5': return '##### ' + inline(node) + '\n\n';
      case 'h6': return '###### ' + inline(node) + '\n\n';
      case 'p': {
        var s = inline(node).replace(/\s+$/g, '');
        return s ? s + '\n\n' : '';
      }
      case 'hr': return '---\n\n';
      case 'br': return '  \n';
      case 'blockquote': {
        var inner = '';
        for (var i = 0; i < node.childNodes.length; i++) {
          inner += blockNode(node.childNodes[i], listStack);
        }
        inner = inner.replace(/\n+$/, '');
        var quoted = inner.split('\n').map(function (l) {
          return l.length ? '> ' + l : '>';
        }).join('\n');
        return quoted + '\n\n';
      }
      case 'pre': {
        var code = node.querySelector('code');
        var raw = (code || node).textContent.replace(/\n$/, '');
        var lang = '';
        if (code && code.className) {
          var m = code.className.match(/language-([\w-]+)/);
          if (m) lang = m[1];
        }
        return '```' + lang + '\n' + raw + '\n```\n\n';
      }
      case 'ul': return listToMd(node, false, listStack);
      case 'ol': return listToMd(node, true, listStack);
      case 'table': return tableToMd(node);
      case 'div': case 'section': case 'article': {
        var s2 = '';
        for (var j = 0; j < node.childNodes.length; j++) {
          s2 += blockNode(node.childNodes[j], listStack);
        }
        return s2;
      }
      default:
        // Unknown wrapper — flatten as a paragraph.
        var fl = inline(node).trim();
        return fl ? fl + '\n\n' : '';
    }
  }

  function listToMd(node, ordered, listStack) {
    var indent = '  '.repeat(listStack.length);
    var newStack = listStack.concat([ordered ? 'ol' : 'ul']);
    var n = 1;
    var out = '';
    for (var i = 0; i < node.children.length; i++) {
      var li = node.children[i];
      if (li.tagName.toLowerCase() !== 'li') continue;
      var marker = ordered ? (n + '. ') : '- ';
      n++;
      var content = liContent(li, newStack);
      // Indent continuation lines so nested blocks align under the marker.
      var lines = content.split('\n');
      var first = lines.shift();
      var contIndent = ' '.repeat(marker.length);
      var rest = lines.map(function (l) {
        return l.length ? indent + contIndent + l : '';
      }).join('\n');
      out += indent + marker + first + (rest ? '\n' + rest : '') + '\n';
    }
    return out + (listStack.length === 0 ? '\n' : '');
  }

  function liContent(li, listStack) {
    // Capture inline content first (anything until a block child).
    var inlineBuf = '';
    var blockBuf = '';
    var seenBlock = false;
    for (var i = 0; i < li.childNodes.length; i++) {
      var c = li.childNodes[i];
      var isElem = c.nodeType === 1;
      var tag = isElem ? c.tagName.toLowerCase() : '';
      var isBlock = isElem && (tag === 'ul' || tag === 'ol' ||
                               tag === 'p' || tag === 'blockquote' ||
                               tag === 'pre');
      // Task list checkbox: <input type="checkbox">
      if (isElem && tag === 'input' && c.type === 'checkbox') {
        inlineBuf += c.checked ? '[x] ' : '[ ] ';
        continue;
      }
      if (isBlock) {
        seenBlock = true;
        if (tag === 'p') {
          blockBuf += inline(c).replace(/\s+$/, '') + '\n\n';
        } else {
          blockBuf += blockNode(c, listStack);
        }
      } else {
        inlineBuf += inlineNode(c);
      }
    }
    inlineBuf = inlineBuf.replace(/\s+$/, '');
    blockBuf = blockBuf.replace(/\n+$/, '');
    if (!seenBlock) return inlineBuf;
    return inlineBuf + (inlineBuf ? '\n\n' : '') + blockBuf;
  }

  function tableToMd(table) {
    var rows = [];
    var trs = table.querySelectorAll('tr');
    for (var i = 0; i < trs.length; i++) {
      var cells = trs[i].children;
      var row = [];
      for (var j = 0; j < cells.length; j++) {
        row.push(inline(cells[j]).replace(/\|/g, '\\|').replace(/\n/g, ' ').trim());
      }
      rows.push(row);
    }
    if (!rows.length) return '';
    var cols = 0;
    for (var k = 0; k < rows.length; k++) cols = Math.max(cols, rows[k].length);
    for (var k2 = 0; k2 < rows.length; k2++) {
      while (rows[k2].length < cols) rows[k2].push('');
    }
    var s = '| ' + rows[0].join(' | ') + ' |\n';
    s += '|' + ' --- |'.repeat(cols) + '\n';
    for (var r = 1; r < rows.length; r++) {
      s += '| ' + rows[r].join(' | ') + ' |\n';
    }
    return s + '\n';
  }

  function inline(node) {
    var s = '';
    for (var i = 0; i < node.childNodes.length; i++) {
      s += inlineNode(node.childNodes[i]);
    }
    return s;
  }

  function inlineNode(node) {
    if (node.nodeType === 3) return escapeText(node.textContent);
    if (node.nodeType !== 1) return '';
    var tag = node.tagName.toLowerCase();
    switch (tag) {
      case 'strong': case 'b': {
        var t = inline(node);
        return t ? '**' + t + '**' : '';
      }
      case 'em': case 'i': {
        var t2 = inline(node);
        return t2 ? '*' + t2 + '*' : '';
      }
      case 'del': case 's': case 'strike': {
        var t3 = inline(node);
        return t3 ? '~~' + t3 + '~~' : '';
      }
      case 'code': {
        var raw = node.textContent;
        // Use enough backticks to escape any inner backticks.
        var ticks = '`';
        while (raw.indexOf(ticks) !== -1) ticks += '`';
        var pad = (raw.charAt(0) === '`' || raw.charAt(raw.length - 1) === '`') ? ' ' : '';
        return ticks + pad + raw + pad + ticks;
      }
      case 'a': {
        var href = node.getAttribute('href') || '';
        var text = inline(node);
        return '[' + text + '](' + href + ')';
      }
      case 'img': {
        var alt = node.getAttribute('alt') || '';
        var src = node.getAttribute('src') || '';
        var title = node.getAttribute('title');
        return '![' + alt + '](' + src + (title ? ' "' + title + '"' : '') + ')';
      }
      case 'br': return '  \n';
      case 'span': case 'sub': case 'sup':
        return inline(node);
      default:
        return inline(node);
    }
  }

  function escapeText(t) {
    return t.replace(/([\\*_`~\[\]])/g, '\\$1');
  }

  // ---------------------------------------------------------------------
  // Mode handling
  // ---------------------------------------------------------------------
  function currentMarkdown() {
    if (app.classList.contains('mode-source')) {
      return editor.value;
    }
    return serialize(preview);
  }

  function setMode(m) {
    if (m === 'source') {
      // Going to Source: serialize current WYSIWYG state into the textarea.
      editor.value = serialize(preview);
      app.classList.remove('mode-wysiwyg');
      app.classList.add('mode-source');
      btnMode.textContent = 'WYSIWYG (⌘E)';
      setTimeout(function () { editor.focus(); }, 0);
    } else {
      // Going to WYSIWYG: ask Rust to render the textarea content.
      requestRender(editor.value, function () {
        app.classList.remove('mode-source');
        app.classList.add('mode-wysiwyg');
        btnMode.textContent = 'Source (⌘E)';
        preview.setAttribute('contenteditable', 'true');
        setTimeout(function () { preview.focus(); }, 0);
      });
    }
  }

  function setDirty(v) {
    dirty = v;
    if (v) app.classList.add('is-dirty');
    else app.classList.remove('is-dirty');
  }

  // ---------------------------------------------------------------------
  // IPC
  // ---------------------------------------------------------------------
  function ipcSend(action, payload) {
    if (!window.ipc || !window.ipc.postMessage) return;
    window.ipc.postMessage(action + '\n' + (payload || ''));
  }

  function requestSave() {
    ipcSend('save', currentMarkdown());
  }

  function requestRender(content, after) {
    if (pendingRender) return;
    pendingRender = true;
    window.__vibe._afterRender = function (b64Html) {
      pendingRender = false;
      try {
        var html = decodeURIComponent(escape(atob(b64Html)));
        preview.innerHTML = html;
      } catch (_) { preview.innerHTML = ''; }
      if (typeof after === 'function') after();
    };
    ipcSend('render', content);
  }

  // ---------------------------------------------------------------------
  // Toolbar
  // ---------------------------------------------------------------------
  // Cache the last selection range inside the preview so toolbar clicks
  // can restore it before running an editing command.
  var savedRange = null;

  function rememberSelection() {
    var sel = document.getSelection();
    if (!sel || sel.rangeCount === 0) return;
    var r = sel.getRangeAt(0);
    if (preview.contains(r.commonAncestorContainer)) {
      savedRange = r.cloneRange();
    }
  }

  function restoreSelection() {
    preview.focus();
    if (!savedRange) return false;
    var sel = document.getSelection();
    sel.removeAllRanges();
    sel.addRange(savedRange);
    return true;
  }

  // Track the selection on every interaction inside the preview.
  preview.addEventListener('keyup', rememberSelection);
  preview.addEventListener('mouseup', rememberSelection);
  document.addEventListener('selectionchange', function () {
    if (document.activeElement === preview) rememberSelection();
  });

  function exec(cmd, value) {
    restoreSelection();
    document.execCommand(cmd, false, value || null);
    rememberSelection();
    setDirty(true);
  }

  function wrapBlock(tag) {
    restoreSelection();
    var sel = document.getSelection();
    if (!sel || sel.rangeCount === 0) return;
    var range = sel.getRangeAt(0);
    var block = range.startContainer;
    while (block && block !== preview && block.nodeType !== 1) block = block.parentNode;
    while (block && block !== preview && !isBlockElem(block)) block = block.parentNode;
    if (!block || block === preview) return;
    var newEl = document.createElement(tag);
    newEl.innerHTML = block.innerHTML;
    block.parentNode.replaceChild(newEl, block);
    setDirty(true);
    var r = document.createRange();
    r.selectNodeContents(newEl);
    r.collapse(false);
    sel.removeAllRanges();
    sel.addRange(r);
    savedRange = r.cloneRange();
  }

  function isBlockElem(el) {
    var t = el.tagName ? el.tagName.toLowerCase() : '';
    return t === 'p' || t === 'h1' || t === 'h2' || t === 'h3' ||
           t === 'h4' || t === 'h5' || t === 'h6' ||
           t === 'blockquote' || t === 'pre' || t === 'li';
  }

  function insertHr() {
    restoreSelection();
    document.execCommand('insertHTML', false, '<hr><p><br></p>');
    setDirty(true);
  }

  function insertLink() {
    restoreSelection();
    var sel = document.getSelection();
    var existing = sel ? sel.toString() : '';
    var url = window.prompt('링크 URL', 'https://');
    if (!url) return;
    restoreSelection();
    if (existing) {
      document.execCommand('createLink', false, url);
    } else {
      var html = '<a href="' + url.replace(/"/g, '&quot;') + '">' + url + '</a>';
      document.execCommand('insertHTML', false, html);
    }
    setDirty(true);
  }

  function wrapInlineCode() {
    restoreSelection();
    var sel = document.getSelection();
    if (!sel || sel.rangeCount === 0) return;
    var range = sel.getRangeAt(0);
    if (range.collapsed) return;
    var frag = range.extractContents();
    var code = document.createElement('code');
    code.appendChild(frag);
    range.insertNode(code);
    // Move the caret after the inserted <code>.
    range.setStartAfter(code);
    range.collapse(true);
    sel.removeAllRanges();
    sel.addRange(range);
    savedRange = range.cloneRange();
    setDirty(true);
  }

  // Bind a toolbar button while keeping the contenteditable's selection
  // intact. mousedown.preventDefault() stops the button from stealing
  // focus on click, which would otherwise wipe the active selection.
  function bind(id, fn) {
    var el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('mousedown', function (e) { e.preventDefault(); });
    el.addEventListener('click', function (e) { e.preventDefault(); fn(); });
  }

  bind('btn-bold',   function () { exec('bold'); });
  bind('btn-italic', function () { exec('italic'); });
  bind('btn-strike', function () { exec('strikeThrough'); });
  bind('btn-code',   wrapInlineCode);
  bind('btn-h1', function () { wrapBlock('h1'); });
  bind('btn-h2', function () { wrapBlock('h2'); });
  bind('btn-h3', function () { wrapBlock('h3'); });
  bind('btn-p',  function () { wrapBlock('p'); });
  bind('btn-ul', function () { exec('insertUnorderedList'); });
  bind('btn-ol', function () { exec('insertOrderedList'); });
  bind('btn-quote', function () { wrapBlock('blockquote'); });
  bind('btn-hr',    insertHr);
  bind('btn-link',  insertLink);
  bind('btn-save',  requestSave);
  bind('btn-mode',  function () {
    if (app.classList.contains('mode-source')) setMode('wysiwyg');
    else setMode('source');
  });

  // ---------------------------------------------------------------------
  // Toast / public API
  // ---------------------------------------------------------------------
  function showToast(msg) {
    var t = document.getElementById('toast');
    if (!t) {
      t = document.createElement('div');
      t.id = 'toast';
      t.className = 'toast';
      document.body.appendChild(t);
    }
    t.textContent = msg;
    t.classList.add('show');
    clearTimeout(showToast._timer);
    showToast._timer = setTimeout(function () { t.classList.remove('show'); }, 1800);
  }

  window.__vibe = {
    afterSave: function (ok, msg) {
      if (ok) { setDirty(false); showToast(msg || 'Saved'); }
      else    { showToast(msg || 'Save failed'); }
    },
    serialize: function () { return serialize(preview); },
  };

  // ---------------------------------------------------------------------
  // Dirty tracking + key bindings
  // ---------------------------------------------------------------------
  preview.addEventListener('input', function () { setDirty(true); });
  editor.addEventListener('input', function () { setDirty(true); });

  function onKey(e) {
    if (!(e.metaKey || e.ctrlKey)) return;
    var k = (e.key || '').toLowerCase();
    if (k === 's') { e.preventDefault(); e.stopPropagation(); requestSave(); }
    else if (k === 'e') {
      e.preventDefault(); e.stopPropagation();
      if (app.classList.contains('mode-source')) setMode('wysiwyg');
      else setMode('source');
    } else if (k === 'k') { e.preventDefault(); e.stopPropagation(); insertLink(); }
    // Cmd+B/I are handled by the WebView's default editing actions.
  }
  document.addEventListener('keydown', onKey, true);
  window.addEventListener('keydown', onKey, true);

  // Tab in source-mode textarea inserts two spaces.
  editor.addEventListener('keydown', function (e) {
    if (e.key === 'Tab' && !e.metaKey && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      var start = editor.selectionStart;
      var end = editor.selectionEnd;
      editor.setRangeText('  ', start, end, 'end');
      setDirty(true);
    }
  });

  // Make the preview contenteditable on load (default is WYSIWYG mode).
  preview.setAttribute('contenteditable', 'true');

  window.addEventListener('beforeunload', function (e) {
    if (dirty) { e.preventDefault(); e.returnValue = ''; return ''; }
  });
})();
"#;

/// Build the editor page. The textarea is seeded with `raw_source` (the
/// untouched markdown), and the preview pane is seeded with `body_html` so
/// the user sees the rendered document immediately on open.
pub fn build_editor_page(
    title: &str,
    body_html: &str,
    source_label: &str,
    raw_source: &str,
) -> String {
    let kami_css = rewrite_kami_css();
    // `</textarea>` inside the textarea would close it early — escape `<`.
    let textarea_safe = raw_source
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");

    format!(
        r#"<!doctype html>
<html lang="ko">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title_html}</title>
<style>{kami_css}</style>
<style>{kami_markdown}</style>
<style>{app_css}</style>
<style>{editor_css}</style>
</head>
<body>
<div id="app" class="editor-shell mode-wysiwyg">
  <div class="toolbar">
    <button id="btn-bold"   type="button" class="wysiwyg-only" title="굵게 (⌘B)"><b>B</b></button>
    <button id="btn-italic" type="button" class="wysiwyg-only" title="기울임 (⌘I)"><i>I</i></button>
    <button id="btn-strike" type="button" class="wysiwyg-only" title="취소선">S</button>
    <button id="btn-code"   type="button" class="wysiwyg-only" title="인라인 코드">&lt;/&gt;</button>
    <span class="sep wysiwyg-only"></span>
    <button id="btn-h1" type="button" class="wysiwyg-only" title="제목 1">H1</button>
    <button id="btn-h2" type="button" class="wysiwyg-only" title="제목 2">H2</button>
    <button id="btn-h3" type="button" class="wysiwyg-only" title="제목 3">H3</button>
    <button id="btn-p"  type="button" class="wysiwyg-only" title="문단">P</button>
    <span class="sep wysiwyg-only"></span>
    <button id="btn-ul"    type="button" class="wysiwyg-only" title="글머리 기호">• 목록</button>
    <button id="btn-ol"    type="button" class="wysiwyg-only" title="번호 목록">1. 목록</button>
    <button id="btn-quote" type="button" class="wysiwyg-only" title="인용문">&ldquo; 인용</button>
    <button id="btn-hr"    type="button" class="wysiwyg-only" title="구분선">―</button>
    <button id="btn-link"  type="button" class="wysiwyg-only" title="링크 (⌘K)">🔗</button>
    <span class="sep"></span>
    <button id="btn-mode" type="button" title="원본 ↔ WYSIWYG (⌘E)">Source (⌘E)</button>
    <button id="btn-save" type="button" class="primary" title="저장 (⌘S)">Save (⌘S)</button>
    <span class="dirty">● unsaved</span>
    <span class="spacer"></span>
    <span class="label">{label_html}</span>
  </div>
  <div class="panes">
    <div class="scroll preview-pane" data-ctx-allow>
      <div id="preview" class="kami-prose kami-prose--wide" data-lang="ko" contenteditable="true">
        {body_html}
      </div>
    </div>
    <textarea id="editor" class="edit-pane" spellcheck="false">{textarea_safe}</textarea>
  </div>
</div>
<script>{zoom_js}</script>
<script>{editor_js}</script>
</body>
</html>"#,
        title_html = html_escape(title),
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
        editor_css = EDITOR_CSS,
        label_html = html_escape(source_label),
        body_html = body_html,
        textarea_safe = textarea_safe,
        zoom_js = ZOOM_JS,
        editor_js = EDITOR_JS,
    )
}

pub fn build_empty_editor_page() -> String {
    let kami_css = rewrite_kami_css();
    format!(
        r#"<!doctype html>
<html lang="ko">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Vibe Markdown Editor</title>
<style>{kami_css}</style>
<style>{kami_markdown}</style>
<style>{app_css}</style>
<style>{editor_css}</style>
</head>
<body>
<div id="app" class="editor-shell mode-wysiwyg">
  <div class="toolbar">
    <button id="btn-mode" type="button" disabled>Source (⌘E)</button>
    <button id="btn-save" type="button" class="primary" disabled>Save (⌘S)</button>
    <span class="spacer"></span>
    <span class="label">No file open</span>
  </div>
  <div class="panes">
    <div class="scroll preview-pane">
      <div class="empty">
        <p>열린 파일이 없습니다.</p>
        <p>Finder 에서 <kbd>.md</kbd> 파일을 드래그하거나 <kbd>⌘O</kbd> 로 열어주세요.</p>
      </div>
    </div>
    <textarea id="editor" class="edit-pane" spellcheck="false"></textarea>
  </div>
</div>
<script>{zoom_js}</script>
</body>
</html>"#,
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
        editor_css = EDITOR_CSS,
        zoom_js = ZOOM_JS,
    )
}

/// Helper used by the editor binary to render an arbitrary markdown string
/// (typed into the editor textarea, not loaded from disk) into HTML for
/// preview. Wraps `markdown::render` and returns just the HTML body.
pub fn render_markdown_body(source: &str, fallback_title: &str) -> String {
    crate::markdown::render(source, fallback_title).html
}
