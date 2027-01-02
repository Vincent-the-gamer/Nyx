<p align="center">
  <img src="assets/icon.png" width="112" alt="Nyx logo">
</p>

<h1 align="center">Nyx</h1>
<p align="center"><strong>A nocturne for omp.</strong></p>
<p align="center"><a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a></p>

Nyx is a native desktop GUI for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`). One window manages real `omp --mode rpc-ui` workers — one workspace-bound process per worker, many sessions per worker — with no local server, WebView, or browser.

## Download and install

Download the latest build from [GitHub Releases](https://github.com/Vincent-the-gamer/Nyx/releases):

| Platform | Asset |
| --- | --- |
| Windows x64 | `nyx-windows-x64.exe` |
| macOS (Intel + Apple Silicon) | `nyx-macos-universal.zip` (`Nyx.app`) |
| Linux x64 | `nyx-linux-x64` |

Requirements:

- [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`) installed and on `PATH` (verified against omp 19.8.14–19.8.16), or set its executable in **Settings → General**. Nyx adapts its config list and version-gated features to the installed omp build; older omp releases simply hide settings and capabilities they do not expose.
- A desktop with Vulkan, DX12, or Metal support.
- `curl` on `PATH` for self-updates.
- A microphone for voice input.

Builds are not Developer ID signed or notarized yet; the macOS `.app` is ad-hoc signed. On macOS unzip the archive and open `Nyx.app` (keeping it as an `.app` bundle lets macOS expose the menu bar tray item, lets Thaw identify it by bundle ID, and lets macOS remember folder/microphone grants for that build). If you choose Downloads, Desktop, or Documents as a workspace, allow the single folder-access prompt once. On Linux make the downloaded binary executable with `chmod +x` if needed, and allow it in your OS security prompt.

### Updates

**Settings → Updates** checks GitHub Releases, shows download progress, and installs the matching asset. Automatic updates can download, install, and restart Nyx automatically.

- **Stable** (default): stable releases only.
- **Testing**: also receives alpha and beta pre-releases.

The selected channel applies to both manual checks and automatic updates. An optional update proxy (off by default) can use the detected system proxy or a manual host and port. Update downloads and extraction use `~/.nyx/temp` by default; change it under **Settings → Updates → Download temp directory** (stored as `tempDir` in `~/.nyx/config.json`).

The same page also checks and installs `omp` updates through the configured `omp` CLI (`omp update --check` / `omp update`). `omp update` detects how omp was installed and updates through the matching mechanism (binary delta patches, Homebrew, mise, bun, or npm). Restart a running worker after updating `omp` so it uses the new binary.

## Using Nyx

1. Nyx starts no `omp` worker when opened. Pick a saved session from **Sessions** or the sidebar to start/reuse the worker for that session's workspace and resume the conversation; **New session** starts the current workspace worker on demand. Choose a model or sign in to a provider from **Models**. Use **Custom provider** there to add an OpenAI-compatible or Anthropic-compatible endpoint; Nyx writes it into `~/.omp/agent/models.yml` without touching other providers or comments.
2. Add more workspaces as workers from **Workers**. Each worker keeps its own session list, branch, and omp process; switching workers does not stop background turns, so multiple workers can run agent tasks in parallel. Nyx runs as a single instance.
3. Chat, queue messages, abort turns, run shell commands with `!`, and use `/` slash commands. The paperclip button (and typing `@`) opens the OS file picker: images become attachments, while other files are inserted as `@path` mentions (omp 19.8.15+ can read supported audio/video files through mentions and reporting models advertise audio/video input). Custom providers on omp 19.8.15+ can also declare video input alongside image and audio. You can also paste copied images or files into the composer, or drag and drop them from the OS file manager. Use **Agents** for subagents and background jobs.
4. Manage all omp settings and raw config files under **Settings**, and MCP servers, plugins, marketplace, skills, and credentials under **Integrations**.
5. Tool approvals and option dialogs open directly in Nyx. Tool cards show **Input → Approval (only when an approval was required) → Output**; approval content gets an amber audit box and all input/output logs are syntax-highlighted. Non-approval choice prompts are recorded as a dedicated conversation card showing every option and the selected answer. Single-choice approvals submit when clicked; choice dialogs support an optional free-text reply plus **Confirm** and **Stop session** buttons. Set `expandTools` in `~/.nyx/config.json` (or **Settings → General → Expand tool calls by default**) to open tool logs automatically. The composer's bottom line also shows the session's total tokens, cache-hit percentage, cost, tool-call count, and a context-window ring (hover for details).

### Voice input

Click the microphone in the composer. If `stt.enabled` is off, Nyx enables it in omp config and starts dictation on the same worker without restarting the session. Nyx checks the speech model first: the first use downloads it (about 800 MB for the default `local/fluid-speech-pro`) with a percentage progress bar in the composer strip. Models and the speech runtime live under `~/.nyx/models` by default, and the download folder is shown in the strip. Click the microphone again to cancel a download or stop recording; while listening, an animated waveform indicates the microphone is open and the transcript is inserted into the composer. Voice language and model follow omp's `stt.*` and `modelRoles.dictation` settings. On macOS, grant microphone access when prompted.

### Desktop notifications

Nyx sends native system notifications for agent events: approval requests, input prompts, completed turns, errors, and omp extension notifications. Use **Settings → Notifications** to toggle the master switch and each event independently; the preferences are stored as `notificationsEnabled`, `notifyApproval`, `notifyInput`, `notifyComplete`, `notifyError`, and `notifyExtension` in `~/.nyx/config.json`. Notifications use the Nyx app icon on every platform: Windows adds it to the Toast and AppUserModelId, macOS posts through native UserNotifications from `Nyx.app` (falling back to `terminal-notifier` or `osascript` for raw development binaries), and Linux passes it to `notify-send` and the `gdbus` fallback. The tab includes **Send test notification**.

### Screenshots

| Home | omp settings |
| --- | --- |
| ![Home](shots/home.png) | ![omp settings](shots/settings-omp.png) |

| Settings | Updates (Nyx and omp) |
| --- | --- |
| ![Settings](shots/settings.png) | ![Updates](shots/updates.png) |

Chinese interface:

![Chinese home](shots/zh-cn.png)

### Keyboard shortcuts

| Action | Shortcut |
| --- | --- |
| New session | `Ctrl/⌘ + Shift + O` |
| Command palette | `Ctrl/⌘ + K` |
| Settings | `Ctrl/⌘ + ,` |
| Toggle sidebar | `Ctrl/⌘ + B` |
| Chat / Sessions / Models / Usage | `Alt + 1 / 2 / 3 / 4` |
| Search sessions | `Ctrl/⌘ + Shift + F` |
| Find in config file editor | `Ctrl/⌘ + F` |
| Agents / Workers / Integrations | `Alt + 5 / 6 / 7` |
| Send (send key = Enter) | `Enter` (`Shift+Enter` newline) |
| Send (send key = Ctrl+Enter) | `Ctrl/⌘ + Enter` |
| Abort active turn | `Ctrl/⌘ + .` |
| Accept ghost-text prediction | `Tab` |
| Continue last turn (`.` or `c`, idle) | Send `.` or `c` |
| Save config file (in editor) | `Ctrl/⌘ + S` |
| Close overlay / cancel dialog | `Esc` |

Preferences live in `~/.nyx/config.json` (for example `expandTools`, `bgMotion`, `queueMode`, `tempDir`, `rememberWindow`, `windowPlacement`); omp settings stay in omp's own agent directory and are editable from Nyx. Window size, position and maximized state are restored on launch by default; `--size` overrides the restored size and turning off **Settings → General → Remember size and position** clears the saved bounds. Speech model storage is configurable under **Settings → General → Speech models** (default `~/.nyx/models`); changing it moves existing files through omp's cache links without restarting the session. Update temp storage is configurable under **Settings → Updates** (default `~/.nyx/temp`). For Git workspaces, click the branch chip in the top bar to see the current branch, upstream/ahead/behind, working-tree status and recent commits; the **Workers** page also shows each worker's branch/status and latest commits.

### Notes and limitations

- omp's `--mode rpc-ui` does not expose plan mode or the TUI-only slash commands (`/loop`, `/schedule`, `/collab` host start/stop, `/join`, `/vibe`, `/precise`, `/guided-goal`). Those remain available in the omp terminal.
- `omp git`, `omp shell`, `omp acp`, and other full-screen interactive subcommands still need a terminal. Non-interactive subcommands can run from **Settings → General → omp command line**.
- Extension HTML forms support a safe subset (inputs, textarea, select, radio/checkbox, labels, validation attributes); scripts are not executed. Extension widgets are plain text lines.
- `.nyxcast` recordings can be exported to `.ompcast` for `omp clip`; shared clip resolution is limited to the terminal cell grid (120×38) at about 4 fps.
- No code signing or notarization yet. Nyx updates require `curl` and write permission to the installed executable path; omp updates use `omp`'s own channel and permissions.
- Menu bar managers such as Thaw hide newly appearing items in their Hidden section by default. If Nyx's tray icon is not on the bar, move Nyx to Visible and move Thaw's **New Items** badge to Visible in Thaw's Layout settings.

## Contributing

Contributions from people and AI agents are welcome. Nyx uses a fork-and-pull-request workflow:

1. Fork this repository and create a branch from the latest upstream `main` using `<type>/<slug>` (for example `feat/session-search`, `fix/title-chip`, or `docs/contributing-guide`).
2. Keep one logical change per branch and follow Conventional Commits.
3. Run the relevant checks: `cargo build --locked`, `cargo test --locked`, and `cargo clippy --locked --all-targets -- -D warnings`; run `cd docs && bun install --frozen-lockfile && bun run build` when the VitePress docs change.
4. Open the pull request against `main` using the required title and description format.

Read [CONTRIBUTING.md](CONTRIBUTING.md) in full before starting. If you use an AI agent, have it read both [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md) before making changes.

## Development

### Build from source

Requirements: stable Rust toolchain (verified with Rust/Cargo 1.100.0) and `omp` for manual runs. On Ubuntu/Debian install the X11/Wayland/Vulkan/font dependencies listed in `.github/workflows/build.yml`.

```bash
cargo build --locked
cargo test --locked
cargo run --release --locked
```

On macOS, build the `.app` bundle used for releases with:

```bash
scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

The script ad-hoc signs `Nyx.app` by default. To persist macOS privacy grants across updates, sign with a stable identity by setting `NYX_CODESIGN_IDENTITY="Developer ID Application: …"` (a real Developer ID also needs notarization for Gatekeeper).

The binary accepts `--help` and `--version`. For deterministic UI checks without OS window capture, run:

```bash
nyx --screenshot out.png --view settings --settings-tab updates --size 1440x900 --lang zh-CN
```

`--view` accepts `chat|sessions|models|usage|agents|workers|integrations|settings`.

### CI and releases

- `.github/workflows/build.yml` builds `nyx-windows-x64.exe`, `nyx-macos-universal.zip` (containing `Nyx.app`), and `nyx-linux-x64` on pushes to the `release` branch and uploads them as workflow artifacts.
- `.github/workflows/release.yml` runs for version tags (`v*` or `*.*.*`): it verifies the tag against `Cargo.toml`, builds the three platform assets, and publishes a GitHub release. Stable and beta tags publish normal releases; alpha tags publish as pre-releases.
- Nyx's Stable channel accepts only stable releases; Testing also accepts alpha and beta releases.

### Project structure

```text
assets/             logos, icons, bundled fonts, localized omp descriptions
shots/              README screenshots
src/
  app.rs            app state, event loop, omp RPC wiring, shell and chat
  omp.rs            omp --mode rpc-ui worker, frame reassembly, event ring
  protocol.rs       transcript model, history recovery, RPC frame reducer
  pages.rs          sessions, models, usage pages
  settings.rs       preferences, omp settings, config editor, shortcuts
  overlays.rs       popovers, modals, extension UI requests, file picker
  extras.rs         session tree, agents/jobs/stream, live voice, dictation
  integrations.rs   MCP, plugins, marketplace, skills, credentials
  update.rs         GitHub release checks, channel selection, install helper
  recording.rs      .nyxcast player, .ompcast export, clip upload
  model_store.rs    speech model cache links and configurable storage migration
  speech.rs         speech model check/progress download orchestration
  gitinfo.rs        read-only branch, status and recent-commit inspection
  window_chrome.rs  frameless title bar, native controls, resize grips
  tray.rs           system tray integration
  single_instance.rs  per-profile single-instance lock
  markdown.rs, syntax.rs, theme.rs, widgets.rs, smooth_text.rs, i18n.rs
build.rs, Info.plist  embed the macOS microphone usage description in the binary
```

### Fonts and license

Nyx is MIT licensed. Bundled typefaces use the SIL Open Font License 1.1: **Space Grotesk** (English display), **Plus Jakarta Sans** (English interface text), **Noto Sans SC** (Chinese display/UI), and **JetBrains Mono** (code). License files live beside the fonts in `assets/fonts/`.

omp and its documentation belong to their respective authors.
