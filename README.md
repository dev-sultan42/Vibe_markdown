# Vibe Markdown

> 🇰🇷 한국어 README: [README.ko.md](README.ko.md)

A tiny native macOS viewer for **Markdown / plain-text / PDF** files. ~1.3 MB
binary, no Electron, no runtime dependencies, no telemetry.

Built on `tao` + `wry` (WKWebView) + `pulldown-cmark`. Reuses the parchment
"Kami" typography from
[Vibe Browser](https://github.com/junghoahn/Vibe-Browser)'s Vibe Note viewer.

![Vibe Markdown](assets/screenshot-readme.png)

## Features

- **Markdown** (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mkd`)
  - GFM tables, strikethrough, task lists, footnotes, smart punctuation
  - YAML frontmatter title extraction
  - Unicode box-drawing tables (`┌─┬─┐ │ ├─┼─┤ │ └─┴─┘`) auto-converted to
    GFM tables — handy for AI-generated notes that prefer pretty-printed ASCII
  - Kami parchment styling, Newsreader / Inter / JetBrains Mono fonts
- **Plain text** (`.txt`, `.log`, anything else readable as UTF-8)
  - Monospace, whitespace preserved (logs, ASCII art, code dumps)
- **PDF** — native macOS PDFKit rendering with built-in zoom + page navigation
- **Open paths**:
  - Finder double-click (default app for `.md`)
  - macOS *Open With* menu (`.txt` / `.pdf` listed as alternates)
  - Drag-and-drop files onto the open window
  - `File → Open…` (⌘O) → native NSOpenPanel
  - CLI: `vibe-markdown path/to/note.md`
- **Layout**: rounded viewer card with parchment background, file path on a
  bottom status bar — matches the Vibe Note viewer feel
- **Dark window chrome**, light reading surface (warm charcoal + parchment)
- **Self-contained `.app` bundle** — fonts and CSS baked into the binary, no
  network access, no `~/Library` writes beyond standard WebKit caches

## Install (prebuilt)

1. Download `Vibe-Markdown.zip` from
   [Releases](https://github.com/YOUR_USER/Vibe_markdown/releases) and unzip
   it.
2. Drag `Vibe Markdown.app` into `/Applications`.
3. First launch: macOS Gatekeeper will block unsigned apps. Right-click the
   `.app` → **Open** → **Open** in the dialog. (You only do this once.)
   Or, from Terminal:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Vibe Markdown.app"
   ```
4. (Optional) Make it the default for `.md`:
   ```bash
   xcrun swift - <<'SWIFT'
   import Foundation; import CoreServices
   let id = "dev.junghoahn.vibe-markdown" as CFString
   for u in ["net.daringfireball.markdown", "public.markdown"] {
     LSSetDefaultRoleHandlerForContentType(u as CFString, .all, id)
   }
   SWIFT
   ```
   Or right-click any `.md` → **Get Info** → **Open with** → **Vibe
   Markdown** → **Change All…**.

## Build from source

Requires Rust stable (`rustup`) and Xcode Command Line Tools.

```bash
git clone https://github.com/YOUR_USER/Vibe_markdown.git
cd Vibe_markdown

# Plain release binary at target/release/vibe-markdown
cargo build --release

# macOS .app bundle at dist/Vibe Markdown.app
./macos/build_app.sh release
```

The build script also re-registers the bundle with Launch Services so the
document-type declaration in `Info.plist` takes effect immediately.

## Usage

```bash
# CLI
target/release/vibe-markdown path/to/note.md
target/release/vibe-markdown "/path/with spaces/한글.md"
target/release/vibe-markdown ~/Downloads/whatever.pdf
target/release/vibe-markdown ~/server.log
```

If launched with no argument, the app shows an empty-state hint. Drop a file
on the window or use **File → Open…** (⌘O) to load one.

### Viewer — Multi-Window

The viewer binary (`vibe-markdown`) supports multiple windows in a single process.

- `Cmd+N` opens a new empty viewer window.
- "Open…" (`Cmd+O`) and drag-and-drop target the currently focused window.
- Finder "Open With" or selecting multiple files at once launches each file in its own window.
- Opening a file that is already shown in another window simply focuses that window instead of creating a duplicate.
- The app exits only after the last window is closed.

### Editor — Multi-Window

The editor binary (`vibe-markdown-editor`, built with `--features editor`) supports multiple windows in a single process.

- `Cmd+N` opens a new empty editor window.
- "Open…" (`Cmd+O`) and drag-and-drop target the currently focused window.
- Finder "Open With" launches each file in its own window.
- Opening a file that is already loaded in another window simply focuses that window instead of creating a duplicate.
- The app exits only after the last window is closed.

## Project layout

| Path | Purpose |
| --- | --- |
| `src/main.rs` | Window + WebView lifecycle, file dispatch, menu, drag-drop, file picker |
| `src/markdown.rs` | YAML frontmatter strip, ASCII-table normalize, pulldown-cmark → HTML |
| `src/ascii_tables.rs` | Unicode box-drawing → GFM table converter |
| `src/template.rs` | Embedded HTML shell, base64-inlined fonts |
| `assets/kami.scoped.css`, `kami.markdown.css` | Kami parchment typography (verbatim from Vibe-Browser) |
| `assets/app.css` | Status bar + rounded viewer frame + plain-text overrides |
| `assets/fonts/*.woff2` | Inter / Newsreader / JetBrains Mono — baked in |
| `assets/icon.icns` | App icon (10-resolution iconset) |
| `macos/Info.plist` | Bundle metadata + document-type declarations |
| `macos/build_app.sh` | Cargo build → `.app` bundle wrap → `lsregister -f` |

The heavy Tsanger CJK fonts are intentionally **not** shipped — macOS ships
Apple SD Gothic Neo and Hiragino, and the Kami font stack falls through to
them automatically.

## File-type association

Declared in `Info.plist` → `CFBundleDocumentTypes`:

| Extension | UTI | Rank | Default after install? |
|---|---|---|---|
| `.md`, `.markdown` | `net.daringfireball.markdown`, `public.markdown` | **Default** | Yes (set by Swift one-liner above) |
| `.txt`, `.log` | `public.plain-text`, `public.text` | Alternate | No (TextEdit stays default) |
| `.pdf` | `com.adobe.pdf` | Alternate | No (Preview stays default) |

`.txt` and `.pdf` show up in the *Open With* submenu but don't override the
system defaults — this app is a viewer, not a replacement for editors.

## Tech notes

- **HTML loading**: `WKWebView.loadHTMLString:baseURL:nil` (via wry's
  `with_html` / `load_html`). Avoids the `file://` + Korean-filename →
  CP949-detection mojibake trap that the temp-file approach used to hit.
- **PDF loading**: `webview.load_url("file://…")` with percent-encoded path,
  letting WKWebView's built-in PDFKit plugin take over.
- **Drag-drop**: `WebViewBuilder::with_drag_drop_handler` returns `true` on
  `Enter`/`Over`/`Drop` to suppress WKWebView's default file-navigate
  behaviour, then dispatches the file through the app's `UserEvent::OpenFile`
  pipeline so md / txt / pdf all share one code path.
- **Menu**: `muda` integrates with tao via `init_for_nsapp()`. `Open…` is
  wired through `MenuEvent::set_event_handler` → `EventLoopProxy`.
- **File picker**: `rfd` (native NSOpenPanel) with multi-extension filters.

## License

MIT. See [LICENSE](LICENSE).

The bundled web fonts (Inter, Newsreader, JetBrains Mono) and the Kami
parchment design system retain their upstream licenses — see the
[Vibe Browser](https://github.com/junghoahn/Vibe-Browser) repository.
