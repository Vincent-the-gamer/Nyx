---
title: Settings & config files
description: Configure Nyx preferences, notifications, omp settings, raw config files and updates.
---

# Settings & config files

Open **Settings** (`Ctrl/⌘ + ,`). The page has six tabs: **General**, **Notifications**, **omp settings**, **Config files**, **Shortcuts** and **Updates**.

## General

Client preferences stored in `~/.nyx/config.json`:

- Interface language (English, Simplified Chinese, Traditional Chinese)
- Accent (Violet, Orchid, Plasma) and background (Constellation, Aurora, Plain)
- Motion toggle and reduced-motion option
- Font scale and compact density
- Remember window size, position and maximized state (on by default; `--size` overrides the restored size)
- Send key and busy queue mode
- Tool expansion, timestamps and welcome-screen toggles
- **omp executable** override, resolved binary/version/agent directory
- **Speech models** directory (`~/.nyx/models` by default)

## Notifications

Use **Settings → Notifications** to control native system notifications:

- **Enable notifications** is the master switch (`notificationsEnabled`).
- **Agent needs approval** — tool, plan and permission approvals (`notifyApproval`).
- **Agent needs input** — confirmations, questions and forms waiting for a reply (`notifyInput`).
- **Agent completed** — a finished turn with an optional assistant-reply preview (`notifyComplete`).
- **Agent error** — a failed turn or a lost worker connection (`notifyError`).
- **Extension notifications** — `extension_ui_request` notify messages and the `nyx_notify` host tool (`notifyExtension`).
- **Send test notification** sends a sample through the current platform backend.

Windows uses native toasts with the Nyx app logo and AppUserModelId icon, macOS uses native UserNotifications from `Nyx.app` so Notifications renders the app icon (with `terminal-notifier`/`osascript` fallbacks for raw development binaries), and Linux passes the icon to `notify-send` and its `gdbus` fallback. Preferences are saved in `~/.nyx/config.json`.

## omp settings

This tab renders every key returned by `omp config list --json`, grouped and searchable, with values editable, reset and filtered to changed keys only. Writes use `omp config set`; resets use `omp config reset`. Settings that do not exist in the installed omp build are not shown.

When you change the omp executable path, Nyx clears its cached config schema and defaults, reloads from the new binary, and refreshes version-gated UI.

## Config files

Edit the raw omp files in place:

- `config.yml` and `config.yaml`
- `models.yml` and `models.yaml`
- `AGENTS.md`

The editor has line numbers, unsaved-change tracking and a **Save** button (`Ctrl/⌘ + S`). A backup is written as `<name>.nyx.bak` before overwriting. **Reload** discards local edits and reads the file again.

### Search inside a file

Press `Ctrl/⌘ + F` or click the search button in the editor toolbar. The search bar:

- Highlights every match and emphasizes the current one
- Shows `current / total` matches
- Navigates with `Enter`, `Shift + Enter` or the up/down buttons
- Scrolls the editor to the current match
- Keeps focus so repeated Enter presses step through matches
- Closes with `Esc` or the `X` button

![omp settings tab](/screenshots/settings-omp.png)

## Updates

**Settings → Updates** checks GitHub Releases and installs the matching platform asset. Choose the **Stable** or **Testing** channel, configure an optional update proxy, and set the download temp directory (default `~/.nyx/temp`). The same page checks and installs omp updates through `omp update --check` / `omp update`; `omp update` detects how omp was installed and updates through the matching mechanism (binary delta patches, Homebrew, mise, bun, or npm). Restart a worker after updating omp so it picks up the new binary.

![Updates](/screenshots/updates.png)

## Related pages

- [Keyboard shortcuts](/reference/shortcuts)
- [Data & storage](/reference/data-paths)
- [omp compatibility](/reference/omp-compatibility)
