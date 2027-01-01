# AGENTS.md

## Contributing contract

Before changing this repository or opening a pull request, read [`CONTRIBUTING.md`](CONTRIBUTING.md) and follow it in full. It is the authoritative specification for the fork-and-branch workflow, branch naming, commit messages, validation commands, and the required pull request title and description format. This applies to every requested change, including small fixes, documentation edits, and agent-authored work.

The user's own AI agent must follow `CONTRIBUTING.md` when asked to contribute to Nyx. If the push or PR cannot be completed because credentials, network access, or permissions are unavailable, preserve the local branch and report the exact commands the user needs to finish it.

## Scope

Work confined to this repository. Reads, writes, and commands all stay inside the project root; anything above it is off-limits, and reaching outside it is something to ask about first.

Scratch lives in `.tmp/` at the project root — one directory, already gitignored. Every temporary artifact (drafts, generated output, debug logs, probe scripts) goes there, so the worktree ends up exactly as the user left it. Files that are part of the change itself go to their real home in the tree, not to `.tmp/`.

## Git

`main` is the protected trunk: every change reaches it through a pull request, never through a direct commit or push. Creating a branch, committing on it, pushing it, and opening the PR is the whole of your git write access — the merge belongs to the reviewer.

**Look before you write.** `git --no-pager log`, `diff`, `status`, `show`, and `branch -a` are free. Before anything that changes history, run `git --no-optional-locks status --short --branch` and `git branch --show-current`, and know which branch you are on and what is already staged.

**Never write to the trunk.** No `git commit` while on `main`/`master`, no `git push origin main`, no `--force` against a protected branch, no local `git merge` into it, no pushing tags from it, no deleting it. This holds for a one-line fix, a revert, or "just this once" — if the only way forward is a direct trunk commit, stop and say so. Treat `release/*`, `hotfix/*`, and any branch CI deploys from as protected too.

**Start from a branch.** If the work would land on a protected branch, switch first: fetch, then create a branch off an up-to-date `upstream/main` using the `<type>/<slug>` convention in [`CONTRIBUTING.md`](CONTRIBUTING.md) — for example `feat/global-session-search`, `fix/session-title-chip`, `docs/contributing-guide`, or `chore/update-vitepress`. One logical change per branch; unrelated cleanup gets its own. Don't branch off another agent's unmerged work unless asked.

**Commit deliberately.** Stage explicit paths — `git add src/a.ts docs/b.md` — never `git add -A`, `git add .`, or `git commit -a`, which sweep in the user's in-progress edits, untracked files, and anything else lying around. Commit after validation, not before. Message in conventional form, `type(scope): imperative summary`, with a body that explains why the change is needed and which commands you ran (`npm test`, `cargo test`, `tsc --noEmit`) with their outcome. Never commit `.env`, credentials, tokens, keys, large binaries, or generated output; never pass `--no-verify` or otherwise skip hooks — fix what the hook reports, or report it. `.tmp/` stays out of every commit; if it turns out not to be ignored, that is a config change to ask about, not something to commit.

**Published history is append-only.** Once a branch is pushed, don't `amend`, `rebase`, `reset`, or `filter-branch` it; add follow-up commits instead. If a rewrite is genuinely required, ask first and use `--force-with-lease`, never bare `--force`.

**Push, then open the PR.** `git push -u origin <branch>`, then open it against the upstream `main` — `gh pr create --repo Vincent-the-gamer/Nyx --base main --head <your-username>:<branch> --title ... --body ...`, or hand over the compare URL when `gh` is missing or unauthenticated. Draft for incomplete work, ready for review otherwise. Use the conventional title and the exact PR description template in [`CONTRIBUTING.md`](CONTRIBUTING.md), keeping it short enough to review in one sitting — split it rather than bundling. Reference the issue when one exists.

**You don't merge.** Never self-approve, never enable auto-merge, never run `gh pr merge` on your own PR, and never mark a draft ready on a reviewer's behalf. Keep the branch up to date when asked; after that the reviewer decides.

**Sync carefully.** `git fetch upstream origin` to see remote state — not `git pull` into a branch with local commits. Rebase onto `upstream/main` only when asked, or when the branch is clearly stale and the operation is clean. A conflict you did not create is reported, not negotiated.

**Destructive commands are hand-offs.** `reset --hard`, `clean -fd`, `stash`, `restore`, branch deletion, remote or config edits, and hook changes can erase work that isn't yours. Ask before any of them, even when they look harmless.

**When the push is blocked.** No credentials, no network, no write permission (fork-only repo): commit locally on the branch, prepare the PR title and body, and put the exact `git push` and PR-creation commands in your final message. Say plainly which step you could not complete.

**Final message.** Name the branch and its commits, give the PR URL or the prepared description, list what validation ran, and point the reviewer at what matters. If the PR is open, say what it is waiting on.

## Project Map

Nyx is a native, cross-platform desktop GUI client for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`), written in Rust with `eframe`/`egui` (wgpu). One process, one window, one long-lived `omp --mode rpc-ui` worker; no local HTTP server, no WebView. `README.md` is the user-facing feature audit (Native / Slash-config / Planned) and shortcut reference; `README.zh-CN.md` mirrors it.

### Repository layout

```text
Cargo.toml                      package nyx 0.2.0; Rust 2021; eframe/egui, serde_json, image, webbrowser, chrono
Cargo.lock                      committed; CI builds with --locked
.github/workflows/build.yml     release-branch CI for Windows / macOS universal / Linux
assets/
  logo.svg, icon.png            Night Iris mark; icon.png is embedded for the window icon and sidebar logo
  logo-preview.png
  fonts/                        bundled OFL fonts + license texts (included with include_bytes!)
shots/                          README screenshots
src/
  main.rs                       CLI flags (--help/-h, --version/-V), viewport + icon bootstrap, module list
  app.rs                        NyxApp state, eframe App loop, shell, chat, composer, session lifecycle, RPC send/response
  omp.rs                        omp RPC worker: spawn, stdout reader, chunk reassembly, event ring, stderr ring
  protocol.rs                   transcript model + pure RPC frame reducer (ChatState)
  backend.rs                    omp CLI calls, session store, model catalog, usage, file IO, formatting
  overlays.rs                   popovers, modals, extension UI request parsing/rendering, toasts, palettes
  pages.rs                      Sessions / Models / Usage pages and their state
  settings.rs                   Settings tabs: General, omp settings, config-file editor, shortcuts
  markdown.rs                   escaping-safe Markdown renderer (headings, lists, tables, code blocks, copy)
  theme.rs                      Palette, bundled fonts, egui style mapping, constellation/aurora backgrounds
  widgets.rs                    hand-painted vector icons and shared controls
  i18n.rs                       English / 简体中文 / 繁體中文 inline translator + shared labels
  config.rs                     ~/.nyx/config.json, omp binary resolution, git branch detection
```

### Process, threading, and session lifecycle

- `main.rs` parses args, rejects unknown ones, and runs `eframe::run_native` with a 1440×900 window (min 1024×700, app id `nyx`). `NyxApp::new` is the only constructor.
- There is no async runtime. The UI thread is the immediate-mode `eframe::App::ui` loop; all state lives on `NyxApp` and its nested state structs.
- `NyxApp::new` sequence: load/sanitize `~/.nyx/config.json` (`config::load_nyx_config`); install fonts and style (`theme::setup_fonts`, `theme::apply_style`); resolve `omp` + agent dir + version (`backend::omp_binary_info` → `config::resolve_omp`, `omp::find_agent_dir`); read bootstrap defaults (`tools.approvalMode`, `prewalk.enabled`, `advisor.enabled` from `omp config list --json`); create the `(bg_tx, bg_rx)` `mpsc` channel and state structs; spawn the session scan and initial `start_session`.
- Off-thread work is `std::thread::spawn` → `BgEvent` over the channel → `ctx.request_repaint()` → handled on the UI thread in `NyxApp::handle_bg_event`, drained by `process_bg`. Existing variants: `SessionReady`, `Sessions`, `DeleteSession`, `Models`, `ModelsRefresh`, `Usage`, `OmpConfig`, `OmpSet`, `FileRead`, `FileWritten`, `OmpPath`. Any new CLI/file operation follows this pattern; never block the UI thread on omp.
- `omp::OmpSession` owns the worker:
  - Spawns `omp --mode rpc-ui --cwd <cwd> [--no-session] [--resume <path>] [--model ...] [--thinking ...] [--approval-mode ...] [--prewalk] [--advisor]` with piped stdin/stdout/stderr; Windows sets `CREATE_NO_WINDOW`. `wait_ready` waits up to 30 s for the `ready` frame.
  - stdout reader thread reads one JSON frame per line, reassembles `rpc_chunk` base64 frames (`reassemble_chunk`, ≤ 68 MiB) into a logical frame, and appends `(seq, frame)` to a ring (`EVENT_CAP = 6000`). stderr thread keeps the last 60 lines. `get_state` responses have `systemPrompt` and `dumpTools` stripped before entering the ring. On EOF it emits `nyx_session_closed` with an 8-line stderr tail.
  - UI polls with `session.poll(since)` about every 28 ms (`NyxApp::process_bg`), receiving `{frames, next, reset, ready, closed}`. `reset` means the ring wrapped or `since` is out of range; `NyxApp::since` tracks position.
  - `send` writes one newline-terminated JSON command; `kill`/`Drop` stop the child. One active worker per window: `start_session`/`handle_bg_event` kills the previous worker; `switch_workspace`, `resume_session`, `new_session`, and `restart_with_approval` restart it. Approval mode is a launch flag, so changing it restarts with `--approval-mode` and resumes via `--resume` (`resume_for_restart`/`active_resume`).

### RPC protocol and transcript reducer

- Client→worker commands are JSON objects with `{"type": ...}` plus a generated `"id": "c<seq>"`; responses match `id` and carry `{success, data, error}`. `NyxApp::send_rpc(ctx, cmd, RpcKind, timeout_ms)` records `PendingRpc { kind, deadline }`; `check_timeouts` expires them and toasts; `handle_response` dispatches on `RpcKind` (`Generic`, `State`, `Commands`, `MessagesPage`, `Prompt`, `ModelPicker`, `SetModel`, `SetThinking`, `SetFast`, `Plan`, `Goal`, `SetSessionName`, `LoginProviders`, `LogoutAccounts`, `Login`, `Logout`). Handle both success and failure arms when adding a command.
- Bootstrap after `ready` (`bootstrap_session`): `negotiate_protocol {protocolVersion: 2}`, `get_state`, `get_available_commands`, then `get_messages_page {limit: 200}` following `nextCursor` until empty, then `protocol::build_history`. `ChatState::maybe_initialized` sets `initialized` only when state, commands, and history are loaded.
- Commands currently sent: `negotiate_protocol`, `get_state`, `get_available_commands`, `get_messages_page`, `prompt` (text, optional `images`, optional `streamingBehavior: "steer"|"followUp"` when busy), `abort`, `remove_queued_message`, `get_model_picker {query, limit: 80}`, `set_model {provider, modelId}`, `set_thinking_level {level}`, `set_fast_mode {enabled}`, `goal {op: "pause"|"resume"|"drop"}`, `set_session_name`, `get_login_providers`, `get_logout_accounts`, `login`, `logout`, `extension_ui_response` (answer fields or `{cancelled: true}`). New goals go through `prompt` as `/goal <text>`; `/plan on|off`, `/compact`, `/btw`, and other slash commands are sent as `prompt {message: "/..."}`.
- Incoming non-response frames go to `protocol::ChatState::handle_frame` (pure data + state transitions; no UI imports). Handled `type`s: `ready`, `available_commands_update`, `notice`, `config_update`, `config_warnings_changed`, `session_info_update`, `model_changed`, `thinking_level_changed`, `queue_update`, `goal_updated`, `todo_updated`, `agent_start`, `agent_end`, `turn_start`, `turn_end`, `prompt_result`, `session_settled`, `message_start`, `message_update`, `message_end`, `tool_execution_start`, `tool_execution_update`, `tool_execution_end`, `btw_record`, `command_output`, `auto_compaction_start/end`, `manual_compaction_start/end`, `auto_retry_start`, `retry_fallback_applied`, `ttsr_triggered`, `extension_error`, `rpc_frame_error`, `nyx_parse_error`, `nyx_session_closed`, `extension_ui_request`. Assistant delta events handled: `text_start/delta/end`, `thinking_start/delta/end`, `toolcall_start/delta/end`.
- Transcript model (`protocol.rs`): `Message` (User/Assistant/System) with `Block::{Text, Thinking, Tool, Image}`, `ToolBlock` (id, name, args, status, result/live output, timing), `Usage`, `ModelRef`. `ChatState` holds messages, streaming state, model/thinking/fast/plan/goal, queued steering/follow-up, todo phases, session name/file, notices, pending UI requests, and `btw_done` dedupe keys. Reducer side effects (`notices`, `editor_text`, `ui_requests`, `refresh_state`) are drained by `NyxApp::drain_chat_effects` into toasts/composer/modals/state refresh.
- Extension UI requests: `notify`, `setStatus`, `setWidget`, `setTitle`, `set_editor_text`, `open_url`, `cancel` are handled directly in `NyxApp::handle_ui_request`; modal methods `confirm`, `select`, `input`, `editor`, `ask`, `form` queue in `ui_queue` and render as `Modal::Ui` through `overlays::parse_ui_modal` / `render_ui_modal`. The `form` HTML parser (`parse_form_fields`) is a bounded subset: inputs, textarea, select, radio, checkbox, legend, label; no scripts or Web Components. Submit/cancel/timeout responds with `extension_ui_response`.

### UI shell and state

- Root state `NyxApp` (`app.rs`): palette, `NyxConfig`, `Lang`, home/omp/agent paths, `defaults`, active `session: Option<Arc<OmpSession>>`, `session_cwd`, `branch`, `approval_mode`, `active_resume`, `chat: ChatState`, `pending`, `view: View`, composer + attachments, `picker`, `popover`, `modal`, `ui_queue`, toasts, bg channel, `SessionsState`/`ModelsState`/`UsageState`/`SettingsState`, cached logo texture.
- Each `eframe::App::ui` frame: refresh theme if config changed → global shortcuts → modal tick/key handling → `process_bg` → `check_timeouts` → model-picker debounce (170 ms) → toast expiry → paint background → sidebar (`egui::Panel::left`, 252 px or 66 px collapsed) → top bar (56 px) → bottom composer (Chat view only) → `CentralPanel` for `View::{Chat, Sessions, Models, Usage, Settings}` → popovers → modal → toasts → `request_repaint_after` (33 ms while motion/streaming/loading/pending, else 80 ms).
- Chat view: welcome screen when empty, spinner while bootstrapping, or transcript (`render_message`/`render_blocks`/`render_tool_card`) with collapsible thinking and tool cards, markdown rendering, images, usage/cost metadata, timestamps, errors. Composer (`render_composer`, `render_composer_input`): goal bar, queued steer/follow-up chips (click to remove via `remove_queued_message`), slash palette (from `ChatState.commands`, filtered in `slash_items`), attachment chips, model/thinking/approval/fast/plan/goal chips, custom eased caret, send-key handling, `@` at a word boundary opens the mention picker, clipboard `data:image/*` paste. Images are limited to 4 per message (`read_attachment` rejects > 12 MB or non png/jpg/jpeg/gif/webp).
- Sending (`send_current`): slash-only text goes straight to `prompt`; while busy it adds `streamingBehavior` from `cfg.queue_mode`; idle sends an optimistic user bubble (`local-<ms>`) that is adopted by the authoritative `message_start`. `handle_abort` sends `abort`.
- Navigation: sidebar nav + recent sessions list, top bar (workspace chip with git branch, command palette, session menu, motion toggle, status/todo/connection pills), command palette (`Ctrl/⌘ K`), `Alt+1..4` views, `Ctrl/⌘ Shift O` new session, `Ctrl/⌘ ,` settings, `Ctrl/⌘ B` sidebar, `Ctrl/⌘ .` abort, `Esc` closes overlays; `on_view_enter` lazily loads page data.
- Overlays (`overlays.rs`): popovers `PopoverKind::{Model, Thinking, Approval, Goal, SessionMenu, Workspace, Language}`; modals `Modal::{Confirm, Prompt, Ui, Workspace, Palette, Link}`; workspace/attach/mention browser (`PickerMode`); palette actions (`PaletteAction`, `palette_items`); toasts. `run_confirm_action`, `run_palette_action`, `run_slash` centralize effects; `webbrowser::open` handles approved `open_url` links.
- Immediate-mode discipline: snapshot values before closures and apply actions after the widget closure (existing render functions follow this). Don't hold borrows into `self` across closures that mutate it.

### Pages, settings, and backend services

- `pages.rs`: `SessionsState` (items/loading/query), `ModelsState` (catalog/query/provider filter/login state), `UsageState` (usage/stats/errors/fetched_at). Sessions page: scan, search, open/resume, new, delete (confirmation; active session must be stopped first). Models page: live catalog (`omp models --json`), provider filters, refresh (`omp models refresh`), role shortcuts (`smol`, `slow`, `plan`, `default`, `vision`, `commit`, `title`, `memory`, `advisor`, `task`) and provider sign-in/out via RPC. Usage page: provider limits (`omp usage --json`) plus tokens/spend/cache and per-model stats (`omp stats --json`), loaded in parallel.
- `settings.rs`: `SettingsTab::{General, Omp, Files, Shortcuts}` + `SettingsState`. General: language, accent, background, motion/reduce-motion, type scale, density, send key, busy queue mode, thinking/timestamps/welcome toggles, `omp_path` override + resolved binary/version/agent dir/preferences. Omp: all keys from `omp config list --json`, grouped, searchable, editable with drafts, reset, "only changed" filter (`omp_global` marks overrides); writes via `omp config set`, resets via `omp config reset`. Files: line-numbered editor for `config.yml`, `config.yaml`, `models.yml`, `models.yaml`, `AGENTS.md`; unsaved diff, `Ctrl/⌘ S` save, backup to `<name>.nyx.bak` before overwrite. Shortcuts: reference list.
- `backend.rs`: all non-worker CLI/file services. `omp config path` → agent dir (fallback `~/.omp/agent`); `omp config list --json [--scope global]`, `omp config set <key> <value> --json`, `omp config reset <key> --json`; `omp models --json`, `omp models refresh`; `omp usage --json` + `omp stats --json` (parallel); session scan `sessions/<project>/*.jsonl` (reads first 256 KiB / 140 lines for id/title/cwd/model/preview, newest 300); session delete with canonical-path containment check inside the session store and artifact-dir cleanup; `list_dir` browser; `read_attachment` + `encode_base64`; formatting helpers; `omp_binary_info` (`omp --version`).
- `config.rs`: `NyxConfig` persisted as camelCase JSON in `~/.nyx/config.json` (atomic tmp+rename; `sanitize` enforces allowed values: `lang` en/zh-CN/zh-TW, `accent` violet/orchid/plasma, `background` constellation/aurora/plain, `density`, `send_key`, `queue_mode`, `font_scale` 0.85–1.25). `home_dir` honours `NYX_HOME`, then `HOME`/`USERPROFILE`. `resolve_omp` honours the Settings override, then platform candidates (`~/.local/bin/omp`, `~/.bun/bin/omp`, `/usr/local/bin/omp`, `/opt/homebrew/bin/omp`, Windows `LOCALAPPDATA` + `~/.local/bin/omp.exe`), fallback `omp`. `git_branch` reads `.git/HEAD` walking up (worktrees supported).

### Visual system and text

- `theme.rs`: `Palette` (accent violet/orchid/plasma × background constellation/aurora/plain); `setup_fonts` embeds Geist Medium/Bold, Noto Sans SC Medium/Bold, JetBrains Mono Medium (OFL files in `assets/fonts/`); `apply_style` maps palette, font scale, density to egui visuals/text styles; `paint_background` paints the night-sky/aurora backdrop (motion folded to still when reduced); frame helpers `card`, `subtle_card`, `popup_frame`.
- `widgets.rs`: `Icon` enum + hand-painted `paint_icon`, `icon`, `icon_button`; `button`/`button_icon` (`ButtonKind`), `chip` (`ChipKind`), `switch`, `badge`, `stat_card`, `empty_state`, `spinner`, `progress_bar`, `paragraph`, `eyebrow`, `kbd`, `page_head`, layout helpers, `UiPalette` (`palette()`). Add new icons to `Icon` and `paint_icon`; no bitmap icons exist besides the logo.
- `markdown.rs`: no external Markdown crate. `render` handles headings, lists, block quotes, tables, rules, inline bold/italic/code/links, fenced code blocks with copy button; `plain_preview`/`inline_plain` for compact cases.
- `i18n.rs`: `Lang::{En, ZhCn, ZhTw}`, `tr(lang, en, zh_cn, zh_tw)` inline translator (no dictionary file), plus `thinking_label`, `approval_label`, `approval_desc`. Every UI string supplies English, Simplified Chinese, Traditional Chinese.

### Build, CI, and validation

- Commands: `cargo run --release`; quick compile check `cargo check --locked`; release build `cargo build --release --locked`. No tests exist (`#[test]` absent), no rustfmt/clippy config, and no extra lint/typecheck scripts; Cargo is the whole check surface.
- `.github/workflows/build.yml` runs on pushes to `release` (protected): windows-latest → `nyx-windows-x64.exe`, macos-latest → `nyx-macos-universal` (`lipo` of arm64+x86_64), ubuntu-22.04 → `nyx-linux-x64`; uploads each as an artifact. Linux needs the apt dependencies listed in the workflow (X11/XCB/xkbcommon/wayland/Vulkan/fontconfig/freetype/GL/clang). No signing, notarization, or auto-update.

### Storage and environment

- Nyx preferences: `~/.nyx/config.json` (`NYX_HOME` overrides home). Nyx never edits omp config directly except through `omp config set/reset` or the config-file editor.
- omp agent dir: output of `omp config path` or `~/.omp/agent`; sessions live in `<agent>/sessions/<project>/*.jsonl`; editable files are `<agent>/{config.yml,config.yaml,models.yml,models.yaml,AGENTS.md}`; overwrite backup `<name>.nyx.bak`.
- One Nyx window drives one active `omp --mode rpc-ui` worker in the selected workspace `cwd`; switching sessions/workspaces ends the previous worker. No local HTTP server or WebView.

### Conventions and extension points

- New client command: add an `RpcKind` variant, send via `send_rpc` with a timeout, handle success and failure in `handle_response` (failure usually toasts and rolls back optimistic state).
- New server frame: handle in `ChatState::handle_frame`; if it needs UI, store state/effect on `ChatState` and drain it in `drain_chat_effects`. Keep `protocol.rs` free of egui/UI dependencies.
- New background operation: add a `BgEvent` variant, spawn a thread that calls `backend`/`omp` helpers, sends `bg_tx.send(...)`, and calls `ctx.request_repaint()`; handle the variant in `handle_bg_event`.
- New view/page: add to `View`, implement `render_*_page` in `pages.rs`, branch in `eframe::App::ui`, add sidebar/top-bar and palette entries, wire lazy loading in `on_view_enter`.
- New extension UI modal method: parse in `parse_ui_modal`, render in `render_ui_modal` / `Modal::Ui`, and reply with `send_ui_response` (include `{cancelled: true}` for cancel/timeout).
- UI strings: use `tr(lang, en, zh_cn, zh_tw)` with all three translations. Prefer `pal` colors and `theme` frames over raw `Color32::from_rgb` (some legacy literals remain). All UI is egui; there is no injected page CSS/HTML surface.
- Dependencies: favor std threads, `serde_json`, and hand-painted egui surfaces; there is no tokio, reqwest, or Markdown crate. `README.md`/`README.zh-CN.md` are the user-facing docs; keep the feature audit and shortcuts current when behavior changes.