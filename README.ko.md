# Vibe Markdown

> 🇺🇸 English README: [README.md](README.md)

**Markdown / 일반 텍스트 / PDF** 파일을 위한 가벼운 네이티브 macOS 뷰어.
약 1.3 MB 바이너리, Electron 없음, 런타임 의존성 없음, 텔레메트리 없음.

`tao` + `wry` (WKWebView) + `pulldown-cmark` 기반.
[Vibe Browser](https://github.com/junghoahn/Vibe-Browser)의 Vibe Note 뷰어에서
사용된 양피지 톤 "Kami" 타이포그래피를 그대로 가져왔습니다.

![Vibe Markdown](assets/screenshot-readme.png)

## 주요 기능

- **Markdown** (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mkd`)
  - GFM 표, 취소선, 체크리스트, 각주, 스마트 문장부호 지원
  - YAML 프런트매터에서 제목 추출
  - 유니코드 박스 드로잉 표 (`┌─┬─┐ │ ├─┼─┤ │ └─┴─┘`) 를 자동으로
    GFM 표로 변환 — AI가 만든 ASCII 표 노트에 유용합니다
  - Kami 양피지 스타일, Newsreader / Inter / JetBrains Mono 폰트
- **일반 텍스트** (`.txt`, `.log`, UTF-8로 읽히는 모든 파일)
  - 고정폭 글꼴, 공백 보존 (로그, ASCII 아트, 코드 덤프에 적합)
- **PDF** — macOS PDFKit 네이티브 렌더링, 줌·페이지 이동 내장
- **파일 열기 방법**:
  - Finder 더블클릭 (`.md` 기본 앱)
  - macOS *다음으로 열기* 메뉴 (`.txt` / `.pdf` 는 보조 항목으로 등장)
  - 열린 창에 파일 드래그 앤 드롭
  - `File → Open…` (⌘O) → 네이티브 NSOpenPanel
  - CLI: `vibe-markdown path/to/note.md`
- **레이아웃**: 양피지 배경의 둥근 뷰어 카드, 하단 상태바에 파일 경로 —
  Vibe Note 뷰어와 동일한 느낌
- **다크 윈도우 크롬**, 밝은 본문 영역 (따뜻한 차콜 + 양피지)
- **단축키**:
  - `⌘+` / `⌘=` — 확대 (10% 단위, 최대 300%)
  - `⌘-` — 축소 (최소 50%)
  - `⌘0` — 100%로 리셋
  - `⌘ + 마우스 휠` — 휠로 확대/축소
  - 배율은 자동 저장되어 다시 실행해도 유지됩니다
- **자체 완결형 `.app` 번들** — 폰트와 CSS가 바이너리에 임베드되어
  네트워크 접근 없음, 표준 WebKit 캐시 외에 `~/Library` 쓰기 없음

## 설치 (빌드된 버전)

1. [Releases](https://github.com/YOUR_USER/Vibe_markdown/releases) 에서
   `Vibe-Markdown.zip` 을 받아 압축을 풉니다.
2. `Vibe Markdown.app` 을 `/Applications` 으로 끌어 놓습니다.
3. 처음 실행 시: macOS Gatekeeper 가 서명되지 않은 앱을 차단합니다.
   `.app` 을 우클릭 → **열기** → 다이얼로그에서 **열기** 를 누르면 됩니다
   (한 번만 하면 됩니다). 또는 터미널에서:
   ```bash
   xattr -dr com.apple.quarantine "/Applications/Vibe Markdown.app"
   ```
4. (선택) `.md` 의 기본 앱으로 지정:
   ```bash
   xcrun swift - <<'SWIFT'
   import Foundation; import CoreServices
   let id = "dev.junghoahn.vibe-markdown" as CFString
   for u in ["net.daringfireball.markdown", "public.markdown"] {
     LSSetDefaultRoleHandlerForContentType(u as CFString, .all, id)
   }
   SWIFT
   ```
   또는 임의의 `.md` 파일 우클릭 → **정보 가져오기** → **다음으로 열기**
   → **Vibe Markdown** → **모두 변경…**.

## 소스에서 빌드

Rust stable (`rustup`) 과 Xcode Command Line Tools 가 필요합니다.

```bash
git clone https://github.com/YOUR_USER/Vibe_markdown.git
cd Vibe_markdown

# 일반 릴리즈 바이너리는 target/release/vibe-markdown 에 생성
cargo build --release

# macOS .app 번들은 dist/Vibe Markdown.app 에 생성
./macos/build_app.sh release
```

빌드 스크립트는 Launch Services 에 번들을 다시 등록하여
`Info.plist` 의 문서 타입 선언이 즉시 반영되도록 합니다.

## 사용법

```bash
# CLI
target/release/vibe-markdown path/to/note.md
target/release/vibe-markdown "/path/with spaces/한글.md"
target/release/vibe-markdown ~/Downloads/whatever.pdf
target/release/vibe-markdown ~/server.log
```

인자 없이 실행하면 빈 상태 힌트가 표시됩니다.
창에 파일을 드롭하거나 **File → Open…** (⌘O) 로 파일을 열어주세요.

### 뷰어 — 다중 윈도우

뷰어 바이너리(`vibe-markdown`)는 한 프로세스 안에서 여러 윈도우를 동시에 띄울 수 있습니다.

- `Cmd+N`으로 빈 뷰어 윈도우를 새로 띄울 수 있습니다.
- "열기…"(`Cmd+O`)와 드래그앤드롭은 현재 포커스된 윈도우에 파일을 로드합니다.
- Finder의 "다음으로 열기"나 여러 파일을 한꺼번에 선택하면 각 파일이 개별 윈도우로 뜹니다.
- 이미 다른 윈도우에 띄워진 파일을 다시 열면 새 윈도우 대신 기존 윈도우가 앞으로 올라옵니다.
- 마지막 윈도우를 닫아야 앱이 종료됩니다.

### 에디터 — 다중 윈도우

에디터 바이너리(`vibe-markdown-editor`, `--features editor`로 빌드)는 한 프로세스 안에서 여러 윈도우를 동시에 띄울 수 있습니다.

- `Cmd+N`으로 빈 에디터 윈도우를 새로 띄울 수 있습니다.
- "열기…"(`Cmd+O`)와 드래그앤드롭은 현재 포커스된 윈도우에 파일을 로드합니다.
- Finder의 "다음으로 열기"는 각 파일을 개별 윈도우로 띄웁니다.
- 이미 열려 있는 파일을 다시 열면 새 윈도우 대신 기존 윈도우가 앞으로 올라옵니다.
- 마지막 윈도우를 닫아야 앱이 종료됩니다.

## 프로젝트 구조

| 경로 | 역할 |
| --- | --- |
| `src/main.rs` | 창 + WebView 라이프사이클, 파일 디스패치, 메뉴, 드래그 드롭, 파일 선택기 |
| `src/markdown.rs` | YAML 프런트매터 제거, ASCII 표 정규화, pulldown-cmark → HTML |
| `src/ascii_tables.rs` | 유니코드 박스 드로잉 → GFM 표 변환기 |
| `src/template.rs` | 임베드된 HTML 셸, base64 인라인 폰트, 줌 스크립트 |
| `assets/kami.scoped.css`, `kami.markdown.css` | Kami 양피지 타이포그래피 (Vibe-Browser 원본) |
| `assets/app.css` | 상태바 + 둥근 뷰어 프레임 + 일반 텍스트 오버라이드 |
| `assets/fonts/*.woff2` | Inter / Newsreader / JetBrains Mono — 임베드 |
| `assets/icon.icns` | 앱 아이콘 (10가지 해상도 아이콘셋) |
| `macos/Info.plist` | 번들 메타데이터 + 문서 타입 선언 |
| `macos/build_app.sh` | Cargo 빌드 → `.app` 번들 래핑 → `lsregister -f` |

용량이 큰 Tsanger CJK 폰트는 의도적으로 **포함하지 않았습니다** —
macOS 에 기본 탑재된 Apple SD Gothic Neo, Hiragino 가 Kami 폰트 스택의
폴백으로 자연스럽게 동작합니다.

## 파일 타입 연결

`Info.plist` → `CFBundleDocumentTypes` 에 선언:

| 확장자 | UTI | 우선순위 | 설치 후 기본 앱? |
|---|---|---|---|
| `.md`, `.markdown` | `net.daringfireball.markdown`, `public.markdown` | **기본** | 예 (위의 Swift 한 줄로 설정) |
| `.txt`, `.log` | `public.plain-text`, `public.text` | 보조 | 아니오 (TextEdit 가 기본 유지) |
| `.pdf` | `com.adobe.pdf` | 보조 | 아니오 (Preview 가 기본 유지) |

`.txt` 와 `.pdf` 는 *다음으로 열기* 하위 메뉴에 노출되지만 시스템 기본 앱을
대체하지는 않습니다 — 이 앱은 뷰어이지 에디터의 대체품이 아닙니다.

## 기술 메모

- **HTML 로딩**: `WKWebView.loadHTMLString:baseURL:nil` (wry 의 `with_html` /
  `load_html`). `file://` + 한글 파일명 → CP949 자동 인식으로 인한
  깨짐 현상을 회피합니다.
- **PDF 로딩**: 퍼센트 인코딩한 경로로 `webview.load_url("file://…")` 를
  호출하여 WKWebView 내장 PDFKit 플러그인이 처리합니다.
- **드래그 드롭**: `WebViewBuilder::with_drag_drop_handler` 가
  `Enter`/`Over`/`Drop` 에서 `true` 를 반환하여 WKWebView 기본 파일 이동
  동작을 막고, `UserEvent::OpenFile` 파이프라인으로 파일을 디스패치합니다.
  md / txt / pdf 가 동일한 코드 경로를 공유합니다.
- **메뉴**: `muda` 가 `init_for_nsapp()` 으로 tao 와 통합. `Open…` 은
  `MenuEvent::set_event_handler` → `EventLoopProxy` 로 연결됩니다.
- **파일 선택기**: `rfd` (네이티브 NSOpenPanel) 다중 확장자 필터.
- **줌**: WebView 내부 JavaScript 가 `document.body.style.zoom` 을
  조절하고 `localStorage` 에 배율을 저장합니다.

## 라이선스

MIT. [LICENSE](LICENSE) 참조.

번들에 포함된 웹 폰트 (Inter, Newsreader, JetBrains Mono) 와 Kami 양피지
디자인 시스템은 각 원본 라이선스를 따릅니다 —
[Vibe Browser](https://github.com/junghoahn/Vibe-Browser) 저장소를 확인하세요.
