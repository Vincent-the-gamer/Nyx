---
title: Chat & composer
description: Use the chat view, composer, attachments, tool approvals and voice input.
---

# Chat & composer

The **Chat** view is the active worker's conversation surface. Messages, thinking blocks, tool cards, queue chips and extension dialogs are rendered in place, with Markdown and syntax-highlighted code blocks.

## Sending messages

- By default `Enter` sends and `Shift + Enter` inserts a newline. **Settings → General → Send key** can switch sending to `Ctrl/⌘ + Enter`.
- While a turn is running, new messages enter the queue according to **Busy queue mode** (`queueMode` in config): they can steer the current turn or wait as follow-up messages. Click a queued chip to remove it.
- `Ctrl/⌘ + .` aborts the active turn.
- Send a single `.` or `c` while idle to continue the previous turn when the model supports it; the composer also shows ghost-text predictions from the provider when available.

## Slash commands and shell

Type `/` in the composer to open the slash-command palette. Commands are loaded from the worker and filtered as you type. Commands such as `/plan on|off`, `/compact` and `/btw` are sent as prompts to omp. Running `!command` executes a shell command through omp.

::: tip
omp's `--mode rpc-ui` does not expose TUI-only commands such as `/loop`, `/schedule`, `/collab` and `/join`. Use the omp terminal for those.
:::

## Attachments and mentions

- Click the paperclip or type `@` at a word boundary to open the file picker.
- Images become attachments (up to four per message; PNG, JPEG, GIF or WebP, 12 MB each).
- Other files are inserted as `@path` mentions. On omp `19.8.15+`, supported audio and video files can also be read through mentions.
- Paste copied images or files into the composer, or drag and drop them from the OS file manager.
- The command palette and mention picker are keyboard navigable; `Esc` closes the active overlay.

## Tool approvals and cards

Tool cards show **Input → Approval (only when required) → Output**. Approval requests open with an amber audit box; input and output logs are syntax-highlighted. Non-approval choice prompts are recorded as conversation cards showing every option and the selected answer.

- Single-choice approvals submit when clicked.
- Choice dialogs accept an optional free-text reply plus **Confirm** and **Stop session**.
- On omp `19.8.16+`, approvals resolved by an extension are labelled **Approved by extension** / **Denied by extension**.
- Enable **Expand tool calls by default** (`expandTools`) to open tool logs automatically.

## Model and session controls

The composer exposes the active model, thinking level, approval mode, fast mode, plan mode and goal controls. Goal actions (`pause`, `resume`, `drop`) are available from the goal chip. The top bar shows the workspace and Git branch (if any), plus connection, todo and working-process pills.

## Voice input

Click the microphone in the composer. If `stt.enabled` is off, Nyx enables it in omp config and starts dictation on the same worker without restarting the session.

- Nyx checks the speech model first. The first use downloads it (about 800 MB for the default `local/fluid-speech-pro`) with progress in the composer strip.
- Models and the speech runtime live under `~/.nyx/models` by default; the folder is configurable under **Settings → General → Speech models**.
- Click the microphone again to cancel a download or stop recording. While listening, a waveform shows the microphone is open and the transcript is inserted into the composer.
- Voice language and model follow omp's `stt.*` and `modelRoles.dictation` settings.

## Related pages

- [Models & providers](/guide/models)
- [Usage & costs](/guide/usage)
- [Keyboard shortcuts](/reference/shortcuts)
