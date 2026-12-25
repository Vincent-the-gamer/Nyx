# Nyx

### A nocturne for omp.

**English** | [简体中文](README.zh-CN.md)

**A native, cross-platform GUI client for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`).** One process, one window, one real `omp --mode rpc-ui` worker — no local HTTP server, no WebView, no browser.

> [!WARNING]
> **Nyx is under active development.** This is an initial usable release: the UI, configuration format, and build artifacts may change before 1.0. Features without a dedicated GUI surface are documented in the [feature audit](#feature-audit); interactive TUI-only flows are not yet emulated.

![Nyx — Night Iris](assets/logo-preview.png)

Black ground, white type, violet light. The Night Iris mark is a supersampled violet gradient seal with a midnight-eclipse pupil and a four-point pulse at its centre. Typography is bundled with the app and follows omp's own web pairing: **Geist Bold** for display, **Geist Medium** for interface text, **Noto Sans SC Bold / Medium** for Chinese, and **JetBrains Mono Medium** for code. Chinese fallbacks are present in every family, so mixed Chinese/English content stays full and deliberate even when the interface is set to English.

## Screenshots

| Home | omp settings |
| --- | --- |
| ![Home](shots/home.png) | ![omp settings](shots/settings-omp.png) |

| Settings | Mention picker (`@`) |
| --- | --- |
| ![Settings](shots/settings.png) | ![Mention picker](shots/mention.png) |

Chinese interface:

![Chinese home](shots/zh-cn.png)

## Requirements

- Stable Rust (built locally with rustc / cargo 1.100.0)
- `omp` installed (verified against `omp 19.7.0`; found on `PATH`, or set an explicit executable path in Settings → General)
- A desktop environment with Vulkan, DX12, or Metal support (eframe / wgpu native window)

The repository embeds its fonts, so Windows, macOS, and Linux render the same typography without system font dependencies.

## Run

```bash
cargo run --release
```

`nyx --help` and `nyx -V` are available. On first launch Nyx creates `~/.nyx/config.json`; omp keeps its own configuration under `omp config path` (normally `~/.omp/agent`).

## Feature audit

The goal is a GUI that fits omp as it actually exists, not a reduced toy client. This audit records the current coverage honestly.

Legend: **Native** = direct GUI controls; **Slash / config** = reachable by typing the real omp slash command in the composer or by editing the relevant config key; **Planned** = no first-class surface yet.

| Area | Status | Notes |
| --- | --- | --- |
| Streaming conversation, thinking cards, tool cards, usage metadata | Native | Markdown headings, lists, quotes, tables, links, inline code, fenced code with copy; expandable tool input/output and thought blocks |
| Composer controls: model, thinking level, fast mode, plan mode, approval mode | Native | Model picker from omp's own `get_model_picker`; approvals restart and resume the session |
| Images, clipboard images, `@file` mentions | Native | Up to 4 images per message; type `@` or use the file button to insert a workspace-relative `@path` |
| Queued steering / follow-up messages, stop / abort | Native | Remove individual queued messages; choose whether busy sends steer or follow up |
| Goal mode | Native | Show, create, pause, resume, remove; objective is rendered from omp state |
| Extension UI requests | Native | `confirm`, `select`, `input`, `editor`, `ask`, `form` (HTML subset parser), notifications, status, title, editor text, URLs, timeouts |
| Sessions and workspaces | Native | Scan `~/.omp/agent/sessions`, search, open/resume, new, delete, rename, compact, workspace picker + native folder browser |
| Model catalog and model roles | Native | Live `omp models --json` catalog, provider filters, role shortcuts (`smol`, `slow`, `plan`, `default`, `vision`, `commit`, `title`, `memory`, `advisor`, `task`) |
| Provider sign-in / sign-out | Native | RPC login/logout flows; authorization URLs and prompts appear as dialogs |
| Usage and stats | Native | Provider limits from `omp usage --json`; tokens, spend, cache savings and per-model table from `omp stats --json` |
| Nyx preferences | Native | Language (English / 简体中文 / 繁體中文), accent, background, motion, font scale, density, send key, queue mode |
| omp settings | Native | All `omp config list --json` keys (707 locally): grouped, searchable, editable, resettable, "only changed" filter |
| Raw config files | Native | Built-in editor for `config.yml`, `config.yaml`, `models.yml`, `models.yaml`, `AGENTS.md` with line numbers, backup-before-save and errors |
| Command palette and shortcuts | Native | Searchable action palette plus slash-command palette in the composer |
| Side questions (`/btw`) | Slash / config | Type `/btw <question>`; completed answers are inserted into the transcript |
| Advanced slash commands: `/export`, `/share`, `/handoff`, `/tree`, `/fork`, `/branch`, `/retry`, `/todo`, `/jobs`, `/context`, `/mcp`, `/plugins`, `/skills`, `/schedule`, `/loop`, `/advisor`, `/prewalk`, `/collab`, etc. | Slash / config | Commands and their output flow through the composer; interactive TUI pickers are not emulated yet |
| Slow mode, ultrafast, cache warming, auto-compaction, auto-retry, queue/interrupt semantics, provider tuning | Slash / config | Session toggles via the corresponding slash commands or omp RPC; persistent values through omp settings |
| Subagents, background jobs, tree/fork/branch navigation | Planned | The RPC protocol exposes these; Nyx does not yet have dedicated panels. `/btw` is the one side-channel currently rendered |
| MCP / plugins / marketplace / skills management UI | Planned | Configure through omp settings, config files, or slash commands for now |
| Live voice, dictation, screen recording, collab hosting, desktop control | Planned | TUI/CLI-oriented surfaces; no dedicated GUI yet |
| Host tool/URI registration, credential export/import, per-account usage reset UI | Planned | Not exposed as first-class controls |

**Verdict:** Nyx is usable as an initial GUI client for daily omp work — conversation, models, approvals, sessions, authentication, usage, extensions, and full omp configuration are covered. It is not yet a pixel-for-pixel replacement for every interactive TUI surface, and the audit above marks those gaps explicitly.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New session | `Ctrl/⌘ + Shift + O` |
| Command palette | `Ctrl/⌘ + K` |
| Settings | `Ctrl/⌘ + ,` |
| Toggle sidebar | `Ctrl/⌘ + B` |
| Chat / Sessions / Models / Usage | `Alt + 1 / 2 / 3 / 4` |
| Send (send key = Enter) | `Enter` (`Shift+Enter` newline; `Ctrl/⌘+Enter` also sends) |
| Send (send key = Ctrl+Enter) | `Ctrl/⌘ + Enter` |
| Abort active turn | `Ctrl/⌘ + .` |
| Save config file (inside editor) | `Ctrl/⌘ + S` |
| Close overlay / cancel dialog | `Esc` |

## CI and builds

GitHub Actions builds all three desktop targets whenever a commit is pushed to the **`release`** branch (`.github/workflows/build.yml`):

- `windows-latest` → `nyx-windows-x64.exe`
- `macos-latest` → `nyx-macos-universal` (arm64 + x86_64 via `lipo`)
- `ubuntu-22.04` → `nyx-linux-x64`

Each run uploads its binary as a workflow artifact. No code signing or notarization is configured yet.

Local release build:

```bash
cargo build --release --locked
```

## Project layout

```text
nyx/
  .github/workflows/build.yml   release-branch CI for Windows / macOS / Linux
  Cargo.toml                    eframe/egui (wgpu), serde_json, chrono, image, webbrowser
  assets/
    logo.svg                    Night Iris vector source
    icon.png                    Window icon
    logo-preview.png
    fonts/                      Bundled OFL fonts + license texts
  shots/                        In-app framebuffer screenshots
  src/
    main.rs                     Window bootstrap, viewport, icon, CLI
    app.rs                      App state, event loop, omp RPC wiring, shell, chat, composer
    backend.rs                  omp CLI helpers, session scan, catalog, usage, file IO
    omp.rs                      omp --mode rpc-ui worker, chunk reassembly, event ring
    protocol.rs                 Transcript model, history restore, RPC frame reducer
    overlays.rs                 Popovers, modals, extension UI requests, mention picker
    pages.rs                    Sessions / Models / Usage
    settings.rs                 Nyx preferences, omp settings, file editor, shortcuts
    markdown.rs                 Escaped Markdown renderer with selectable layout jobs
    theme.rs                    Palette, bundled fonts, constellation / aurora backgrounds
    widgets.rs                  Hand-drawn vector icons, buttons, chips, switches, cards
    i18n.rs                     English / 简体中文 / 繁體中文
    config.rs                   ~/.nyx/config.json and omp path resolution
```

## Fonts and licenses

All bundled typefaces use the **SIL Open Font License 1.1**; license copies live next to the files in `assets/fonts/`.

| Role | Typeface | Files |
| --- | --- | --- |
| English display / headings | Geist Bold | `Geist-Bold.ttf`, `OFL-Geist.txt` |
| English UI text | Geist Medium | `Geist-Medium.ttf`, `OFL-Geist.txt` |
| Chinese display / headings | Noto Sans SC Bold | `NotoSansSC-Bold.ttf`, `OFL-NotoSansSC.txt` |
| Chinese UI text | Noto Sans SC Medium | `NotoSansSC-Medium.ttf`, `OFL-NotoSansSC.txt` |
| Code / keys / logs | JetBrains Mono Medium | `JetBrainsMono-Medium.ttf`, `OFL-JetBrainsMono.txt` |

Geist and JetBrains Mono are Latin static subsets; Noto Sans SC Medium is a full static weight instance of the official variable font, while the Bold display face is a compact simplified-Chinese subset with fallback to the full Medium face (and then egui's built-in fonts) for uncommon glyphs and emoji.

## Known boundaries

- One Nyx window drives one active `omp --mode rpc-ui` worker; switching sessions or workspaces ends the previous worker.
- Interactive TUI pickers (session tree, fork/branch selectors, marketplace browser, live voice, dictation, recording) are not emulated yet. Non-interactive slash commands still work through the composer.
- Extension HTML forms use a lightweight parser (inputs, textarea, select, radio, checkbox, legend, label). Scripts and Web Components are not executed; complex forms degrade to a usable subset.
- Images are attached/pasted as data; historical images appear as labels rather than thumbnails.
- Terminal/TUI-only omp settings remain searchable and editable, but do not restyle Nyx; Nyx appearance lives in Settings → General.
- No auto-updater, tray icon, code signing, or notarization yet.
- Timestamps use local time; visibility is controlled in Settings.

## License

MIT. omp and its documentation belong to their respective authors. Bundled fonts are licensed under SIL OFL 1.1.
