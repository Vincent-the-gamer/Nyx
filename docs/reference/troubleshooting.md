---
title: Limitations & troubleshooting
description: Known limits and fixes for common Nyx and omp issues.
---

# Limitations & troubleshooting

## Common fixes

### Nyx cannot find omp

Install [oh-my-pi](https://github.com/can1357/oh-my-pi) so `omp` is on `PATH`, or set the executable under **Settings → General → omp executable**. The same page shows the resolved binary, version and agent directory.

### A new session shows 1% context usage

The usage ring comes from omp's `contextUsage` and includes the system prompt and tool definitions. A fresh session can therefore show about `1%` while the cumulative token counters are still zero. Hover the ring to see exact used / total tokens. See [Usage & costs](/guide/usage).

### A setting or feature is missing

Nyx hides config keys that are not returned by `omp config list --json` and hides version-gated features unsupported by the installed omp build. Check `omp --version` and [omp compatibility](/reference/omp-compatibility). After pointing Nyx at a different omp executable, cached schema and defaults are cleared automatically.

### Voice input will not start

The microphone requires `stt.enabled` in the installed omp build and a speech model. The first use downloads the default model (about 800 MB) into `~/.nyx/models` (or your configured speech-model directory). Watch the composer strip for progress; click the microphone again to cancel. On macOS grant microphone permission when prompted.

### Updates fail

Nyx self-updates require `curl` on `PATH`, network access and write permission to the installed executable path. Check **Settings → Updates** for the active channel, proxy settings and temp directory. On Linux ensure the binary is executable; on macOS keep the `.app` bundle and allow folder access if prompted.

### macOS menu bar icon is hidden

Menu bar managers such as Thaw hide newly appearing items in their Hidden section by default. Move Nyx to Visible and move Thaw's **New Items** badge to Visible in its Layout settings.

### The window will not open a second time

Nyx runs one instance per profile; a second launch focuses the existing window. Check the terminal or process list if it could not focus.

## Known limitations

- omp's `--mode rpc-ui` does not expose plan mode or TUI-only slash commands (`/loop`, `/schedule`, `/collab` host start/stop, `/join`, `/vibe`, `/precise`, `/guided-goal`). Use the omp terminal for those.
- `omp git`, `omp shell`, `omp acp` and other full-screen interactive subcommands still need a terminal. Non-interactive subcommands can run from **Settings → General → omp command line**.
- Extension HTML forms support a safe subset (inputs, textarea, select, radio/checkbox, labels, validation attributes); scripts are not executed. Extension widgets are plain text lines.
- `.nyxcast` recordings export to `.ompcast` for `omp clip`; shared clip resolution is limited to the terminal cell grid (120×38) at about 4 fps.
- Builds are not Developer ID signed or notarized yet; the macOS `.app` is ad-hoc signed.
- Nyx updates require `curl` and write permission to the installed executable path; omp updates use omp's own channel and permissions.

## Related pages

- [omp compatibility](/reference/omp-compatibility)
- [Data & storage](/reference/data-paths)
- [Models & providers](/guide/models)
