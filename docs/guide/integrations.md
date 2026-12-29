---
title: Integrations
description: Manage MCP servers, plugins, skills, credentials and extension dialogs.
---

# Integrations

Open **Integrations** (`Alt + 7`) to manage the omp extension surface from Nyx:

- **MCP servers** — inspect and configure connected servers
- **Plugins** and **marketplace** — browse and manage installed or available plugins
- **Skills** — view and manage installed skills
- **Credentials** — inspect stored provider credentials

Changes are written through omp's own configuration/commands, so the omp terminal sees the same state.

## Extension UI requests

Extensions can ask the worker to show dialogs. Nyx handles notifications, status updates, widgets, editor text, link opens and cancellations directly, and queues modal requests (`confirm`, `select`, `input`, `editor`, `ask`, `form`) safely.

- Extension **HTML forms** support a safe subset: inputs, textareas, selects, radio/checkbox controls, labels and validation attributes. Scripts are not executed.
- Extension **widgets** are plain text lines.
- Responses go back to omp as `extension_ui_response`; cancel and timeout paths send `{ cancelled: true }`.

## Approvals from extensions

Approval dialogs appear inline in the chat. On omp `19.8.16+`, an approval resolved by an extension is recorded with `by: "extension"` and displayed as **Approved by extension** or **Denied by extension** in the transcript audit.

::: tip
MCP servers, plugins and skills remain owned by omp. If an integration needs a terminal-only command or full-screen UI, use the omp terminal.
:::

## Related pages

- [Settings & config files](/guide/settings)
- [Limitations & troubleshooting](/reference/troubleshooting)
