---
title: 限制与故障排查
description: Nyx 与 omp 的已知限制，以及常见问题的修复方式。
---

# 限制与故障排查

## 常见问题

### Nyx 找不到 omp

安装 [oh-my-pi](https://github.com/can1357/oh-my-pi) 并确保 `omp` 在 `PATH` 中，或在 **设置 → 通用 → omp 可执行文件** 中指定路径。同一页面会显示解析到的二进制、版本与 agent 目录。

### 新会话显示 1% 上下文占用

占用圆环来自 omp 的 `contextUsage`，其中包含系统提示词与工具定义。因此新会话可能显示约 `1%`，而累计 Token 计数器仍为 0。将鼠标悬停在圆环上可查看精确的已用 / 总 Token。详见 [用量与费用](/zh/guide/usage)。

### 某个设置或功能不见了

Nyx 会隐藏 `omp config list --json` 未返回的配置键，也会隐藏当前 omp 版本不支持的版本门控功能。检查 `omp --version` 并阅读 [omp 兼容性](/zh/reference/omp-compatibility)。将 Nyx 指向其他 omp 可执行文件后，缓存的 schema 与默认值会自动清空。

### 语音输入无法启动

麦克风需要当前 omp 版本提供 `stt.enabled` 并且具备语音模型。首次使用会把默认模型（约 800 MB）下载到 `~/.nyx/models`（或你配置的语音模型目录）。在输入框区域查看进度；再次点击麦克风可取消。macOS 首次使用请在弹窗中允许麦克风权限。

### 更新失败

Nyx 自动更新需要 `PATH` 中的 `curl`、网络访问，以及对已安装可执行文件路径的写入权限。可在 **设置 → 更新** 检查当前通道、代理设置与临时目录。Linux 上确保二进制有执行权限；macOS 请保留 `.app` 包，并在需要时允许文件夹访问。

### macOS 菜单栏图标被隐藏

Thaw 等菜单栏管理工具默认会把新出现的项目放到 Hidden 区域。请在对应工具的布局设置中将 Nyx 移到 Visible，并将 Thaw 的 **New Items** 标记移到 Visible。

### 第二次启动没有打开新窗口

Nyx 每个配置只运行一个实例；再次启动会聚焦已有窗口。如果聚焦失败，可以检查终端输出或进程列表。

## 已知限制

- omp 的 `--mode rpc-ui` 不暴露计划模式或仅限 TUI 的斜杠命令（`/loop`、`/schedule`、`/collab` 启动/停止、`/join`、`/vibe`、`/precise`、`/guided-goal`）。这些命令请在 omp 终端中使用。
- `omp git`、`omp shell`、`omp acp` 等全屏交互式子命令仍需要终端。非交互式子命令可以在 **设置 → 通用 → omp 命令行** 中运行。
- 扩展 HTML 表单支持安全子集（input、textarea、select、radio/checkbox、label、校验属性），不会执行脚本。扩展 Widget 是纯文本行。
- `.nyxcast` 录制可以导出为 `.ompcast` 供 `omp clip` 使用；共享 clip 分辨率受终端字符网格（120×38）限制，约为 4 fps。
- 当前构建尚未进行 Developer ID 签名或公证，macOS `.app` 为 ad-hoc 签名。
- Nyx 更新需要 `curl` 与对已安装可执行文件路径的写入权限；omp 更新遵循 omp 自己的通道与权限。

## 相关页面

- [omp 兼容性](/zh/reference/omp-compatibility)
- [数据与存储](/zh/reference/data-paths)
- [模型与服务商](/zh/guide/models)
