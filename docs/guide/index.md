---
title: Overview
description: What Nyx is and how its workers, sessions and pages fit together.
---

# Overview

Nyx is a native desktop GUI for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`). It manages real `omp --mode rpc-ui` processes — one workspace-bound worker at a time per workspace, with many sessions per worker — from a single Rust/egui window. There is no local HTTP server, no embedded WebView and no browser dependency.

## Core model

| Concept | What it means |
| --- | --- |
| **Workspace** | A directory that omp works in. A workspace is attached to a **worker**. |
| **Worker** | A long-lived `omp --mode rpc-ui` process bound to one workspace. It keeps its own session list, branch and transcript. |
| **Session** | A saved omp conversation (`*.jsonl`) inside a workspace. Resume it from **Sessions** or the sidebar. |
| **Model** | The provider/model pair selected for the active worker, including thinking and fast-mode state. |

Workers are lazy: opening Nyx does not start an `omp` process. Picking a saved session starts or reuses the worker for that session's workspace; **New session** starts the current workspace worker on demand. Switching workers does not stop background turns.

## Main views

| View | Shortcut | Purpose |
| --- | --- | --- |
| **Chat** | `Alt + 1` | Conversation, composer, tool cards and approvals. |
| **Sessions** | `Alt + 2` | Browse, search, resume and delete saved sessions. |
| **Models** | `Alt + 3` | Model catalog, provider login and custom providers. |
| **Usage** | `Alt + 4` | Provider limits, token/spend stats and purchased credits. |
| **Agents** | `Alt + 5` | Subagents, background jobs and live streams. |
| **Workers** | `Alt + 6` | Workspace list, branches, status and recent commits. |
| **Integrations** | `Alt + 7` | MCP servers, plugins, marketplace, skills and credentials. |
| **Settings** | `Ctrl/⌘ + ,` | Nyx preferences, omp settings, raw config files, shortcuts and updates. |

The sidebar also exposes **Command palette** (`Ctrl/⌘ + K`) and **Search sessions** (`Ctrl/⌘ + Shift + F`).

## What stays where

- **Nyx preferences** live in `~/.nyx/config.json`: appearance, language, send key, queue mode, tool expansion, temp paths and other client behavior.
- **omp settings** stay in omp's own agent directory (usually `~/.omp/agent`). Nyx edits them through `omp config set/reset` or the raw file editor; it does not maintain a second copy.
- **Sessions** are stored by omp under the agent directory's `sessions/` tree.

## Design principles

- **Native first.** Everything is painted by egui; Markdown, syntax highlighting, modals and icons ship inside the binary.
- **No hidden state.** Switching omp binaries clears cached schema and defaults, then reloads from the new binary.
- **Version-aware UI.** Configuration keys and version-gated features follow the installed omp build. See [omp compatibility](/reference/omp-compatibility).
- **One instance per profile.** A second launch focuses the running window instead of starting another Nyx.

## Next steps

Start with [Getting started](/guide/getting-started), then read [Sessions & workers](/guide/sessions) and [Chat & composer](/guide/chat).
