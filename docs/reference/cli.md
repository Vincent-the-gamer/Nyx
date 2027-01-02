---
title: Command line
description: Nyx binary flags, startup views and screenshot QA mode.
---

# Command line

The Nyx binary accepts a small set of startup options. Run `nyx --help` to print them.

```text
USAGE:
    nyx

OPTIONS:
    -h, --help               Show help
    -V, --version            Show version
    --screenshot <PATH>      Render the framebuffer to a PNG and exit (QA / headless capture)
    --view <VIEW>            Startup view: chat|sessions|models|usage|agents|workers|integrations|settings
    --play <PATH>            Open a .nyxcast or .ompcast recording in the player on startup
    --settings-tab <TAB>     Settings tab: general|notifications|omp|files|shortcuts|updates
    --lang <CODE>            Override UI language: en|zh-CN|zh-TW
    --delay-ms <N>           Delay before --screenshot capture (default 2500)
    --size <WxH>             Initial inner window size (default 1440x900; overrides remembered size)
```

## Deterministic UI capture

`--screenshot` writes the rendered app to a PNG and exits which is useful for visual checks without OS window capture:

```bash
nyx --screenshot out.png --view settings --settings-tab updates --size 1440x900 --lang zh-CN
```

## Opening recordings

`.nyxcast` recordings can be exported to `.ompcast` for `omp clip`. Pass a recording to `--play` to open it in the built-in player on startup:

```bash
nyx --play session.nyxcast
```

## Environment

| Variable | Effect |
| --- | --- |
| `NYX_HOME` | Overrides the home directory used for `~/.nyx` (preferences, speech models, temp). |
| `HOME` / `USERPROFILE` | Default home directory on Unix / Windows. |

omp's own environment and config resolution still belong to the omp CLI; see [Data & storage](/reference/data-paths).
