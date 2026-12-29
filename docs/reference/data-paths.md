---
title: Data & storage
description: Where Nyx preferences, omp settings, sessions and caches live.
---

# Data & storage

Nyx keeps its own preferences separate from omp's configuration. It never edits omp config directly except through `omp config set/reset` or the config-file editor.

## Paths

| Path | Owner | Contents |
| --- | --- | --- |
| `~/.nyx/config.json` | Nyx | Client preferences (`lang`, `accent`, `background`, `density`, `sendKey`, `queueMode`, `expandTools`, `tempDir`, `modelDir`, `ompPath`, …). |
| `~/.nyx/models` | Nyx/omp speech | Speech models and runtime cache (configurable in **Settings → General → Speech models**). |
| `~/.nyx/temp` | Nyx | Update download and extraction temp (configurable under **Settings → Updates**). |
| `~/.omp/agent` | omp | Default agent directory; actual path comes from `omp config path`. |
| `<agent>/config.yml` / `config.yaml` | omp | Main omp config, editable in Nyx's config-file editor. |
| `<agent>/models.yml` / `models.yaml` | omp | Model provider definitions; custom providers are written here. |
| `<agent>/AGENTS.md` | omp | Agent instructions, editable in Nyx. |
| `<agent>/sessions/<project>/*.jsonl` | omp | Saved conversations scanned by **Sessions** and global search. |

`NYX_HOME` overrides the home directory used for `~/.nyx`.

## Backups

Before the config-file editor overwrites a file, it writes `<name>.nyx.bak` beside it. Use **Reload** to discard unsaved edits, or restore the backup manually if needed.

## Config fields worth knowing

- `ompPath` — optional override for the omp executable
- `sendKey` — `enter` or `ctrl-enter`
- `queueMode` — how messages queued during a running turn are delivered
- `expandTools` — open tool logs automatically
- `bgMotion` / `reduceMotion` — background motion controls
- `lang` — `en`, `zh-CN` or `zh-TW`
- `accent` — `violet`, `orchid` or `plasma`
- `background` — `constellation`, `aurora` or `plain`
- `fontScale`, `density` — interface sizing
- `tempDir`, `modelDir` — update temp and speech-model storage

Changes to appearance, language and layout are saved atomically through a temporary file and rename.

## Session storage

The **Sessions** page and global session search read the omp session store under the agent directory's `sessions/` tree. Nyx reads metadata from the start of each `.jsonl` file and scans up to the newest sessions; deletion is confirmation-gated and verified to stay inside the session store before removing a file.

## Related pages

- [Settings & config files](/guide/settings)
- [CLI & environment](/reference/cli)
- [Limitations & troubleshooting](/reference/troubleshooting)
