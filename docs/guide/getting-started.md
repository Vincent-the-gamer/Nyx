---
title: Getting started
description: Install Nyx, connect oh-my-pi and open your first session.
---

# Getting started

## Requirements

- **[oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`)** installed and available on `PATH`, or set its executable in **Settings → General**. Nyx is verified against omp `19.8.14–19.8.16` and adapts its config list and version-gated features to the installed build.
- A desktop with **Vulkan, DX12 or Metal** support.
- **`curl`** on `PATH` if you want built-in self-updates.
- A **microphone** if you want to use voice input.

## Download

Download the latest build from [GitHub Releases](https://github.com/Vincent-the-gamer/Nyx/releases):

| Platform | Asset |
| --- | --- |
| Windows x64 | `nyx-windows-x64.exe` |
| macOS (Intel + Apple Silicon) | `nyx-macos-universal.zip` (`Nyx.app`) |
| Linux x64 | `nyx-linux-x64` |

On macOS, unzip the archive and open `Nyx.app`. Keep it as an `.app` bundle so macOS can expose the menu bar tray item and remember folder or microphone grants. On Linux, make the binary executable if needed:

```bash
chmod +x nyx-linux-x64
```

Builds are not Developer ID signed or notarized yet; the macOS bundle is ad-hoc signed. If you select Downloads, Desktop or Documents as a workspace, allow the single folder-access prompt once.

## First launch

1. **Confirm omp.** Open **Settings → General** and check the resolved omp binary, version and agent directory. If omp is not on `PATH`, use **omp executable** to point Nyx at it.
2. **Choose a workspace.** Use the workspace chip in the top bar or open **Workers**. The selected directory becomes the worker's `cwd`.
3. **Connect a model.** Open **Models**, sign in to a provider if needed, and choose the active model. Role shortcuts such as `default`, `smol`, `slow`, `vision` and `commit` are available there too.
4. **Start a session.** Click **New session**, or pick a saved conversation from **Sessions** or the sidebar. Nyx starts the workspace worker on demand and resumes the session.
5. **Send a message.** Type in the composer and press `Enter` (or `Ctrl/⌘ + Enter` if **Send key** is changed in General settings).

![Nyx main window](/screenshots/home.png)

## What happens when you open a session

Nyx starts (or reuses) the workspace-bound `omp --mode rpc-ui` worker, negotiates the RPC protocol, loads available commands and history, and renders the transcript natively. If another worker was active, its state is swapped aside rather than lost — background turns keep running until you stop them.

## Updates

Open **Settings → Updates** to check GitHub Releases and install the matching asset for your platform.

- **Stable** accepts stable releases only.
- **Testing** also accepts alpha and beta pre-releases.
- Automatic updates can download, install and restart Nyx when enabled.
- Downloads and extraction use `~/.nyx/temp` by default; change this under **Download temp directory** (`tempDir` in `~/.nyx/config.json`).
- The same page can run `omp update --check` and `omp update` through the configured omp CLI; `omp update` detects how omp was installed and updates through the matching mechanism (binary delta patches, Homebrew, mise, bun, or npm). Restart a running worker after updating omp so it uses the new binary.

![Settings and updates](/screenshots/updates.png)

## Next steps

- [Chat & composer](/guide/chat)
- [Sessions & workers](/guide/sessions)
- [omp compatibility](/reference/omp-compatibility)
