---
title: 命令行
description: Nyx 二进制参数、启动视图与截图 QA 模式。
---

# 命令行

Nyx 二进制支持少量启动参数。运行 `nyx --help` 可查看完整列表。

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

## 确定性界面截图

`--screenshot` 会把渲染后的界面写入 PNG 并退出，适合在不依赖系统窗口捕获的情况下做视觉检查：

```bash
nyx --screenshot out.png --view settings --settings-tab updates --size 1440x900 --lang zh-CN
```

## 打开录制

`.nyxcast` 录制可以导出为 `.ompcast` 供 `omp clip` 使用。通过 `--play` 可以在启动时用内置播放器打开录制：

```bash
nyx --play session.nyxcast
```

## 环境变量

| 变量 | 作用 |
| --- | --- |
| `NYX_HOME` | 覆盖 `~/.nyx` 使用的用户主目录（偏好、语音模型、临时目录）。 |
| `HOME` / `USERPROFILE` | Unix / Windows 上的默认用户主目录。 |

omp 自身环境与配置解析仍由 omp CLI 负责；参见 [数据与存储](/zh/reference/data-paths)。
