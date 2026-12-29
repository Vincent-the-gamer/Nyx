---
title: Sessions & workers
description: Manage saved sessions, workspaces, parallel workers and branches.
---

# Sessions & workers

Nyx separates **workspaces**, **workers** and **sessions** so several projects can run agent work in parallel without sharing a process.

## Sessions

Open **Sessions** (`Alt + 2`) to scan saved conversations from the omp agent directory.

- Sessions show title, preview, model, workspace, relative time and size.
- Search filters title, preview, model and path.
- Click a session to resume it; Nyx starts or reuses the worker for that session's workspace.
- Delete requires confirmation. If the session belongs to the active worker, stop the session first.
- **Refresh** rescans the session store.

The sidebar's **Recent sessions** list is a compact shortcut to the newest sessions. A session's title can be renamed from the session menu; omp stores the title in the session file.

## Workers and workspaces

Open **Workers** (`Alt + 6`) to see every worker, its selected directory, branch, status and recent commits.

- Add a workspace from the worker picker. Each worker is bound to one directory and keeps its own session list, branch and omp process.
- Switching workers swaps the active transcript and composer state. Background turns in other workers continue running.
- Nyx runs as a single instance; a second launch focuses the existing window.
- For Git workspaces, the workspace chip in the top bar shows the current branch, upstream/ahead/behind state, working-tree status and recent commits.

## Global session search

Press `Ctrl/⌘ + Shift + F`, use the search button in the top bar, or click the search icon beside **Recent sessions**.

The search dialog groups saved sessions by **Worker** and shows each worker's selected directory and session count. It searches across session titles, previews, models and paths. Sessions found in a directory that is not currently a worker are grouped by that directory so nothing disappears. Use `↑`/`↓` to move, `Enter` or click to open, and `Esc` to close.

::: tip
Press `Ctrl/⌘ + K` to open the command palette and run **Search sessions** from there.
:::

## Sessions and omp versions

Session history recovery follows the protocol returned by the installed omp build. On omp `19.8.16+`, `Usage.cacheReadMissing` distinguishes missing cache-read data from a real zero-hit request; Nyx omits the cache badge instead of showing `0%`.

## Related pages

- [Chat & composer](/guide/chat)
- [Data & storage](/reference/data-paths)
- [omp compatibility](/reference/omp-compatibility)
