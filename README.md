# Nyx

### A nocturne for omp.

**English** | [简体中文](README.zh-CN.md)

**A native, cross-platform GUI client for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`).** One window orchestrating real `omp --mode rpc-ui` workers — one workspace-bound process per worker, many sessions inside each — no local HTTP server, no WebView, no browser.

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
- `curl` on `PATH` for update checks and downloads (ships with Windows 10+, macOS, and most Linux desktops)

The repository embeds its fonts, so Windows, macOS, and Linux render the same typography without system font dependencies.

## Run

```bash
cargo run --release
```

`nyx --help` and `nyx -V` are available. On first launch Nyx creates `~/.nyx/config.json`; omp keeps its own configuration under `omp config path` (normally `~/.omp/agent`).

For visual QA and issue reports, `nyx --screenshot out.png --view settings --settings-tab omp --size 1440x900` reads back the egui/wgpu framebuffer directly and exits, so it works even when OS window captures come back blank. `--view` accepts `chat|sessions|models|usage|agents|workers|integrations|settings`, and `--lang` overrides the UI language for the capture.

## Feature audit

The goal is a GUI that fits omp as it actually exists, not a reduced toy client. This audit records the current coverage honestly.

Legend: **Native** = direct GUI controls; **Slash / config** = reachable by typing the real omp slash command in the composer or by editing the relevant config key; **Planned** = no first-class surface yet.

| Area | Status | Notes |
| --- | --- | --- |
| Streaming conversation, thinking cards, tool cards, usage metadata | Native | Markdown headings, lists, quotes, tables, links, inline code, fenced code with copy; expandable tool input/output and thought blocks; message timestamps follow omp's `display.usage.enabled` and `display.usage.items` (`request.stamp`), with no separate Nyx timestamp toggle |
| Composer controls: model, thinking level, fast mode, approval mode | Native | Compact single-row chips; provider-specific model glyph; context-window meter along the model chip with a hover card for used %, token totals, last-reply cache hit, cost and tool calls; model picker from omp's own `get_model_picker`; approvals restart and resume the session. The Plan chip reflects omp state but explains the RPC limitation when clicked |
| Images, clipboard images, `@file` mentions | Native | Up to 4 images per message; type `@` or use the file button to insert a workspace-relative `@path`; historical images render as cached, bounded thumbnails |
| Queued steering / follow-up messages, stop / abort | Native | Remove queued messages with a click or promote one to the front with right-click; stop normally or `Stop and deliver queued` / `Stop and restore queue`; choose whether busy sends steer or follow up |
| Shell commands | Native | Prefix a message with `!` to run it through omp's `bash` RPC; output is appended to the transcript and the stop button can abort a running command |
| Goal mode | Native | Show, create, pause, resume, remove; objective is rendered from omp state |
| Composer predictions | Native | Follows omp's `composer.predictions`; idle prose asks `predict_word` for a ghost suffix after the caret, Tab accepts it, typing past reports `predict_word_feedback`, and `.` / `c` send `resume` while idle to mirror omp's continue shortcuts |
| Extension UI requests | Native | `confirm`, `select`, `input`, `editor`, `ask`, `form` (HTML subset parser: wrapping/external labels, textarea, select, range/color/hidden inputs, radio/checkbox groups, required/disabled/readonly, placeholders), notifications, status, title, editor text, URLs, timeouts; `ask` is opted in with `set_ask_dialog`, and `setWidget` lines render above/below the composer. Single-choice `select` requests (including tool approvals) submit on one click, and single-question `ask` choices do too |
| Sessions and workspaces | Native | Scan `~/.omp/agent/sessions`, search, open/resume (re-opening the active session returns to chat without respawning; sessions in the same worker switch via `switch_session`), new (new conversation inside the same worker via `new_session`), delete (including the active session, which starts a fresh conversation; recent-session rows in the sidebar also have a hover/visible trash button), rename, compact, clear context, copy last reply, workspace picker + native folder browser |
| Multi-worker manager | Native | Workers page, workspace switcher and palette create one `omp --mode rpc-ui` process per workspace folder; switch between workers without killing background turns, run `New session` inside each, inspect its sessions, branch, approval mode and status, and close a worker independently. The workspace list survives restart and each restored worker starts lazily when selected |
| Single instance | Native | One Nyx instance per profile; launching Nyx again activates the existing window instead of opening a second instance. Additional workspaces are managed as workers inside that window |
| System tray | Native | Tray icon with Show Nyx, New session, New worker, Check for updates and Quit; click restores the window; closing hides to tray (toggle in Settings → General). macOS uses a templated menu-bar glyph plus title and creates the item after the event loop is live |
| Updates | Native | GitHub Releases check, release notes, platform asset download, detached install-and-restart helper; Stable channel accepts stable releases only while Testing also installs alpha/beta pre-releases (Settings → Updates); optional automatic check/download/install-on-exit on the selected channel. Settings → General also checks and installs omp updates through `omp update` |
| Model catalog and model roles | Native | Live `omp models --json` catalog with provider glyphs, provider filters, role shortcuts (`smol`, `slow`, `plan`, `default`, `vision`, `commit`, `title`, `memory`, `advisor`, `task`) |
| Provider sign-in / sign-out | Native | RPC login/logout flows; authorization URLs and prompts appear as dialogs |
| Usage and stats | Native | Full-width provider limit cards from `omp usage --json` (nested `amount.usedFraction`/`remainingFraction`, percent and token windows, reset countdowns, status badges), tokens/spend/cache savings and per-model table from `omp stats --json`, and a full-width expandable raw JSON viewer |
| Nyx preferences | Native | Language (English / 简体中文 / 繁體中文), accent, background, motion, font scale, density, send key, queue mode |
| omp settings | Native | All `omp config list --json` keys (707 locally): grouped, searchable, editable, resettable, "only changed" filter; descriptions localized in English / 简体中文 / 繁體中文; enum settings use choice dropdowns populated from omp's own allowed values; array/record values open in an inline syntax-highlighted JSON editor with validation. Terminal/TUI-only omp settings stay fully editable for omp itself while Nyx keeps its own appearance under Settings → General |
| Raw config files | Native | Built-in editor for `config.yml`, `config.yaml`, `models.yml`, `models.yaml`, `AGENTS.md` with YAML/Markdown syntax highlighting, line numbers, backup-before-save and errors |
| Window chrome and layout | Native | Frameless rounded window (Windows 11 DWM corners / macOS content-layer mask) with a draggable custom title bar and platform-native controls (Windows caption buttons, macOS traffic lights, Linux Adwaita circles), edge resize grips, compact one-row composer chips, centered placeholders, pinned sidebar footer, responsive narrow-window layouts and wrapping toolbars |
| Command palette and shortcuts | Native | Searchable action palette plus slash-command palette in the composer |
| Side questions (`/btw`) | Native | Native RPC `btw`: `/btw <question>` starts a side question, `/btw cancel` cancels it, empty `/btw` loads history; completed answers are inserted into the transcript |
| Advanced slash commands: `/export`, `/share`, `/handoff`, `/retry`, `/todo`, `/jobs`, `/context`, `/mcp`, `/plugins`, `/skills`, `/advisor`, `/prewalk`, etc. | Native + Slash / config | The composer slash palette lists every command reported by omp over RPC (`get_available_commands`, scrollable) and sends arguments verbatim; session tree, fork/branch pickers, handoff, HTML export, `/share`, clear context and extended-context toggle are exposed from the Session menu; `/goal` and `/btw` use their RPC commands directly |
| TUI-only slash commands (`/plan`, `/loop`, `/schedule`, `/collab` host start/stop, `/join`, `/vibe`, `/precise`, `/guided-goal`) | Known boundary | omp's RPC mode does not report or handle these commands. Nyx explains the limit for `/plan`/`/join`, opens existing collab hosts and links for `/collab`, and keeps them available in the omp terminal |
| Slow mode, cache warming, auto-compaction, auto-retry, queue/interrupt semantics, provider tuning | Native | Session menu toggles slow mode, auto-compaction, auto-retry, cycles cache warming (`off → streaming → idle`), and switches steering delivery, follow-up delivery and interrupt mode over RPC; persistent values live in omp settings |
| Subagents, background jobs, stream host, tree/fork/branch navigation | Native | Agents page lists live subagents (transcript viewer, steer, cancel), daemon-supervised background jobs (logs, stop, restart, kill), collab hosts, and an `omp stream --no-tui` console (title, live URL, log, chat input, copy/open link); the session tree modal navigates, forks and branches |
| MCP / plugins / marketplace / skills management UI | Native | Integrations page: MCP servers from user/project `mcp.json` (list, add, remove), plugin install/uninstall, marketplace list/add/update/discover/install, Skillshare list/search/install/uninstall, a desktop-control toggle, and named `omp secrets` (list, add with stdin, remove) |
| Live voice, dictation, screen recording/clip, collab host listing, desktop control | Native | Live voice and dictation buttons in the composer (RPC `live_*` / `dictation_*` with live phase, level meters, mute and transcript strip); clicking the microphone when `stt.enabled` is off enables it through omp config, restarts the worker with the same conversation, then starts dictation (omp downloads its speech model on first use); collab hosts and links in Agents; desktop control via `computer.enabled`; native screen recording from the Session menu or `/record` captures egui frames into `~/.nyx/recordings/*.nyxcast` and plays them in an in-app player with pause, scrub, restart and 0.5×/1×/2× speed. `omp clip` compatibility is native: a `.nyxcast` converts on demand to a real `.ompcast` (truecolor `.ompcast` viewport/patch frames), uploads through `omp clip` with title, description and optional `--server`, and reports the returned URL with copy/open actions. Nyx also lists and natively plays `.ompcast` files from `~/.nyx/recordings` and the omp `/record` temp directory, including `omp play`-compatible casts |
| omp CLI bridge | Native | Settings → General → omp command line runs any non-interactive `omp` subcommand (for example `worktree list --json`, `gc --json`, `browser-relay install`, `agents unpack`, `setup speech --check`) with quoted arguments and shows stdout/stderr; state-backed features also have the native surfaces above |
| Host tool/URI registration, credential export/import, per-account usage reset UI | Native | Nyx registers host tools (`nyx_open_url`, `nyx_notify`) and the read-only `nyx://config.json|session.json|state.json` scheme; credentials export/import live in Integrations; saved resets are listed and spendable from Usage |

**Verdict:** Nyx covers daily omp work end to end — conversation, models, approvals, sessions, authentication, usage, extensions, full omp configuration, subagents/jobs, session-tree branching, integrations, voice/dictation and client-host bridging. The remaining boundaries are documented below.

## Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New session | `Ctrl/⌘ + Shift + O` |
| Command palette | `Ctrl/⌘ + K` |
| Settings | `Ctrl/⌘ + ,` |
| Toggle sidebar | `Ctrl/⌘ + B` |
| Chat / Sessions / Models / Usage | `Alt + 1 / 2 / 3 / 4` |
| Agents / Workers / Integrations | `Alt + 5 / 6 / 7` |
| Send (send key = Enter) | `Enter` (`Shift+Enter` newline; `Ctrl/⌘+Enter` also sends) |
| Send (send key = Ctrl+Enter) | `Ctrl/⌘ + Enter` |
| Abort active turn | `Ctrl/⌘ + .` |
| Accept ghost-text prediction | `Tab` |
| Continue last turn (`.` or `c`, idle) | Send `.` or `c` |
| Save config file (inside editor) | `Ctrl/⌘ + S` |
| Close overlay / cancel dialog | `Esc` |

## CI and builds

GitHub Actions builds all three desktop targets whenever a commit is pushed to the **`release`** branch (`.github/workflows/build.yml`):

- `windows-latest` → `nyx-windows-x64.exe`
- `macos-latest` → `nyx-macos-universal` (arm64 + x86_64 via `lipo`)
- `ubuntu-22.04` → `nyx-linux-x64`

Each run uploads its binary as a workflow artifact. No code signing or notarization is configured yet.

Pushing a tag matching `*-alpha*` or `*-beta*` runs `.github/workflows/prerelease.yml`: it verifies the tag against `Cargo.toml`, builds the three targets and publishes a GitHub pre-release. Nyx only offers those pre-releases when the Testing update channel is selected; Stable receives stable releases only.

Local release build:

```bash
cargo build --release --locked
```

## Project layout

```text
nyx/
  .github/workflows/build.yml   release-branch CI for Windows / macOS / Linux
  .github/workflows/prerelease.yml  alpha/beta tag validation, build and GitHub pre-release
  Cargo.toml                    eframe/egui (wgpu), serde_json, chrono, image, webbrowser
  assets/
    logo.svg                    Night Iris vector source
    icon.png                    Window icon
    logo-preview.png
    fonts/                      Bundled OFL fonts + license texts
    i18n/omp-descriptions.tsv   Localized descriptions for omp config keys
  shots/                        In-app framebuffer screenshots
  src/
    window_chrome.rs            frameless title bar + platform-native window controls + resize grips
    tray.rs                     system tray icon, menu and event routing
    update.rs                   GitHub release check, download and install-on-exit helper
    syntax.rs                   YAML / Markdown / JSON syntax highlighting for the editors
    extras.rs                   session tree, subagents/jobs/collab/stream, live voice, dictation, host bridge
    integrations.rs             MCP / plugins / marketplace / skills / credentials / named secrets surfaces
    recording.rs                .nyxcast capture/player, .ompcast player, clip upload modal
    ompcast.rs                  ompcast v1 encoder/parser, ANSI SGR parser, screenshot-to-cell exporter
    omp_i18n.rs                 localized omp setting descriptions (assets/i18n/*.tsv)
    main.rs                     Window bootstrap, viewport, icon, CLI
    app.rs                      App state, event loop, omp RPC wiring, shell, chat, composer
    backend.rs                  omp CLI helpers, session scan, catalog, usage, file IO
    omp.rs                      omp --mode rpc-ui worker, chunk reassembly, event ring
    protocol.rs                 Transcript model, history restore, RPC frame reducer
    overlays.rs                 Popovers, modals, extension UI requests, mention picker
    pages.rs                    Sessions / Models / Usage pages (incl. saved usage resets)
    settings.rs                 Nyx preferences, omp settings, file editor, shortcuts
    markdown.rs                 Escaped Markdown renderer with selectable layout jobs
    theme.rs                    Palette, bundled fonts, constellation / aurora backgrounds
    widgets.rs                  Hand-drawn vector icons, buttons, chips, switches, cards
    i18n.rs                     English / 简体中文 / 繁體中文
    single_instance.rs          process-wide lock and activation of the existing window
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

- Each worker is one `omp --mode rpc-ui` process bound to a workspace folder; a window can host several workers concurrently and each worker can host several sessions (`new_session` / `switch_session`). The worker list and active folder are restored on restart; restored workers start on first selection. Only one Nyx instance runs per profile.
- omp's `--mode rpc-ui` protocol has no command for plan mode, collab host start/stop or join, loop, schedule, vibe, precise or guided-goal; those remain terminal-UI features. Nyx handles every command omp reports through `get_available_commands`, plus the session tree/fork/branch RPCs, goal, btw, live voice, dictation and extension APIs.
- Self-updates come from GitHub Releases: the Stable channel accepts only stable releases, while the Testing channel also receives alpha/beta pre-releases. Update downloads and installation require `curl`; installing over a running executable is deferred to a detached helper after Nyx exits. Packaged/system installs may need write permission to the executable path. The omp update buttons run the installed omp's own `omp update` command and inherit its channels and permissions.
- Dictation uses omp's microphone capture and speech model. The first capture may download omp's speech dependencies (on this build, the `fluid-speech-pro` model); microphone permission and model download failures surface as toasts.
- `.nyxcast` keeps full screenshot fidelity for Nyx's player. For `omp clip` / live.omp.sh compatibility, exports are converted to real `.ompcast` frames rendered as truecolor terminal half-block cells, so shared clips are limited to the terminal grid resolution (120×38 cells) and ~4 fps.
- The Agents → Stream tab runs omp's own `omp stream --no-tui` console in the current workspace; it broadcasts that console and chat, not a pixel relay of the Nyx window.
- Extension HTML forms use a lightweight parser (inputs including range/color/hidden, textarea, select, radio/checkbox groups, wrapping and `label for` labels, legend, required/disabled/readonly/placeholder attributes). Scripts and Web Components are not executed; complex forms degrade to a usable subset. Extension widgets are plain text lines, not interactive components.
- `omp git`, `omp shell`, `omp acp`, and other full-screen/interactive TUI subcommands still need a terminal. Non-interactive CLI subcommands are available through Settings → General → omp command line.
- No code signing or notarization yet.

## License

MIT. omp and its documentation belong to their respective authors. Bundled fonts are licensed under SIL OFL 1.1.
