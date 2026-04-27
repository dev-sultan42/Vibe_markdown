//! Build the full HTML page that the WebView renders. CSS and fonts are
//! embedded into the binary at compile time so the .app bundle is fully
//! self-contained — there's no runtime file lookup.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;

const KAMI_SCOPED_CSS: &str = include_str!("../assets/kami.scoped.css");
const KAMI_MARKDOWN_CSS: &str = include_str!("../assets/kami.markdown.css");
const APP_CSS: &str = include_str!("../assets/app.css");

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
</body>
</html>"#,
        title_html = html_escape(title),
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
        label_html = html_escape(source_label),
        body_html = body_html,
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
</body>
</html>"#,
        kami_css = kami_css,
        kami_markdown = KAMI_MARKDOWN_CSS,
        app_css = APP_CSS,
    )
}
