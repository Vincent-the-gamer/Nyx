---
title: Build from source
description: Build, package and contribute to Nyx and its documentation.
---

# Build from source

## Requirements

- Stable Rust toolchain (verified with Rust/Cargo 1.100.0)
- `omp` for manual runs
- On Ubuntu/Debian: the X11/Wayland/Vulkan/font dependencies listed in `.github/workflows/build.yml`

## Build and run

```bash
git clone https://github.com/Vincent-the-gamer/Nyx.git
cd Nyx
cargo build --locked
cargo test --locked
cargo run --release --locked
```

Useful checks:

```bash
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
```

The binary accepts `--help` and `--version`; see [Command line](/reference/cli) for screenshot and playback flags.

## macOS app bundle

Build the `.app` bundle used for releases with:

```bash
scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

The script ad-hoc signs `Nyx.app` by default. To persist macOS privacy grants across updates, sign with a stable identity:

```bash
NYX_CODESIGN_IDENTITY="Developer ID Application: …" \
  scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

A real Developer ID also needs notarization for Gatekeeper.

## Project structure

```text
assets/                logos, icons, bundled fonts, localized omp descriptions
shots/                 README screenshots
src/
  app.rs               app state, event loop, omp RPC wiring, shell and chat
  omp.rs               omp --mode rpc-ui worker, frame reassembly, event ring
  omp_caps.rs          version and config-schema capability detection
  protocol.rs          transcript model, history recovery, RPC frame reducer
  pages.rs             sessions, models, usage pages
  settings.rs          preferences, omp settings, config editor, shortcuts
  overlays.rs          popovers, modals, extension UI requests, file picker
  extras.rs            session tree, agents/jobs/stream, live voice, dictation
  integrations.rs      MCP, plugins, marketplace, skills, credentials
  update.rs            GitHub release checks, channel selection, install helper
  recording.rs         .nyxcast player, .ompcast export, clip upload
  model_store.rs       speech model cache links and storage migration
  speech.rs            speech model check/progress download orchestration
  gitinfo.rs           read-only branch, status and recent-commit inspection
  window_chrome.rs     frameless title bar, native controls, resize grips
  tray.rs              system tray integration
  single_instance.rs   per-profile single-instance lock
  markdown.rs          escaping-safe Markdown renderer
  syntax.rs            syntax highlighter
  theme.rs             palette, bundled fonts, egui styling, backgrounds
  widgets.rs           hand-painted vector icons and shared controls
  i18n.rs              English / Simplified Chinese / Traditional Chinese strings
build.rs, Info.plist    embed the macOS microphone usage description
```

## CI and releases

- `.github/workflows/build.yml` builds `nyx-windows-x64.exe`, `nyx-macos-universal.zip` (containing `Nyx.app`) and `nyx-linux-x64` on pushes to `release`.
- `.github/workflows/release.yml` runs for version tags (`v*` or `*.*.*`): verifies the tag against `Cargo.toml`, builds the three platform assets and publishes a GitHub release. Stable and beta tags publish normal releases; alpha tags publish as pre-releases.
- Nyx's **Stable** channel accepts only stable releases; **Testing** also accepts alpha and beta releases.

## Documentation site

The docs are built with VitePress and live in `docs/`:

```bash
cd docs
npm install
npm run dev
```

Build the static site with `npm run build` and preview it with `npm run preview`. English lives at the root and Simplified Chinese under `/zh/`.

## Fonts and licenses

Nyx is MIT licensed. Bundled typefaces use the SIL Open Font License 1.1: **Space Grotesk** (English display), **Plus Jakarta Sans** (English interface text), **Noto Sans SC** (Chinese display/UI) and **JetBrains Mono** (code). License files live beside the fonts in `assets/fonts/`; the docs site uses Space Grotesk, Noto Sans SC and JetBrains Mono.

omp and its documentation belong to their respective authors.
