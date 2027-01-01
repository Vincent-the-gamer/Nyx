---
title: 快速开始
description: 安装 Nyx、连接 oh-my-pi，并打开第一个会话。
---

# 快速开始

## 环境要求

- 已安装 **[oh-my-pi](https://github.com/can1357/oh-my-pi)（`omp`）** 并在 `PATH` 中，或在 **设置 → 通用** 中指定可执行文件。Nyx 已针对 omp `19.8.14–19.8.16` 验证，并会根据实际安装版本自适应配置项与版本门控功能。
- 支持 **Vulkan、DX12 或 Metal** 的桌面环境。
- 若使用内置自动更新，需要 `PATH` 中有 **`curl`**。
- 若使用语音输入，需要 **麦克风**。

## 下载安装

从 [GitHub Releases](https://github.com/Vincent-the-gamer/Nyx/releases) 下载最新构建：

| 平台 | 文件 |
| --- | --- |
| Windows x64 | `nyx-windows-x64.exe` |
| macOS（Intel + Apple Silicon） | `nyx-macos-universal.zip`（`Nyx.app`） |
| Linux x64 | `nyx-linux-x64` |

macOS 请解压后打开 `Nyx.app`，并保留 `.app` 包形态，以便系统显示菜单栏托盘图标并记住文件夹/麦克风授权。Linux 如需要可先添加执行权限：

```bash
chmod +x nyx-linux-x64
```

当前构建尚未进行 Developer ID 签名或公证，macOS 应用为 ad-hoc 签名。如果选择“下载”“桌面”或“文稿”作为工作区，请在首次弹窗时授予对应文件夹访问权限。

## 首次启动

1. **确认 omp。** 打开 **设置 → 通用**，检查解析到的 omp 可执行文件、版本与 agent 目录。如果 omp 不在 `PATH` 中，使用 **omp 可执行文件** 指向它。
2. **选择工作区。** 使用顶栏的工作区标签或打开 **工作进程**。选中的目录会成为 Worker 的 `cwd`。
3. **连接模型。** 打开 **模型**，按需登录服务商并选择当前模型。这里也提供 `default`、`smol`、`slow`、`vision`、`commit` 等角色快捷设置。
4. **开始会话。** 点击 **新建会话**，或从 **会话** / 侧栏选择已保存的对话。Nyx 会按需启动对应 Worker 并恢复会话。
5. **发送消息。** 在输入框输入内容后按 `Enter`（若在通用设置中更改了 **发送键**，则使用 `Ctrl/⌘ + Enter`）。

![Nyx 主窗口](/screenshots/zh-cn.png)

## 打开会话时发生什么

Nyx 会启动（或复用）绑定该工作区的 `omp --mode rpc-ui` Worker，协商 RPC 协议，加载可用命令与历史记录，然后原生渲染对话内容。如果之前有另一个活跃 Worker，它的状态会被切换保存而不是丢失——后台任务会继续运行，直到你停止它。

## 更新

打开 **设置 → 更新** 检查 GitHub Releases 并安装匹配当前平台的资源。

- **稳定版**：只接收稳定发布。
- **测试版**：同时接收 alpha 与 beta 预发布版本。
- 开启自动更新后，Nyx 可以自动下载、安装并重启。
- 下载和解压默认使用 `~/.nyx/temp`，可在 **下载临时目录** 中修改（对应 `~/.nyx/config.json` 的 `tempDir`）。
- 同一页面还可以通过已配置的 omp CLI 执行 `omp update --check` 与 `omp update`；`omp update` 会自动检测 omp 的安装方式，并通过对应机制更新（二进制增量补丁、Homebrew、mise、bun 或 npm）。更新 omp 后，请重启正在运行的 Worker 以使用新二进制。

![设置与更新](/screenshots/zh-cn-updates.png)

## 下一步

- [对话与输入框](/zh/guide/chat)
- [会话与 Worker](/zh/guide/sessions)
- [omp 兼容性](/zh/reference/omp-compatibility)
