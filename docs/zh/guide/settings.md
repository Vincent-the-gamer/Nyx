---
title: 设置与配置文件
description: 配置 Nyx 偏好、系统通知、omp 设置、原始配置文件与更新。
---

# 设置与配置文件

打开 **设置**（`Ctrl/⌘ + ,`）。页面包含六个标签：**通用**、**通知**、**omp 设置**、**配置文件**、**快捷键** 与 **更新**。

## 通用

保存在 `~/.nyx/config.json` 中的客户端偏好：

- 界面语言（English、简体中文、繁體中文）
- 强调色（Violet、Orchid、Plasma）与背景（Constellation、Aurora、Plain）
- 动态背景开关与减少动态效果
- 字体缩放与紧凑密度
- 记录并恢复窗口大小、位置与最大化状态（默认开启；`--size` 会覆盖恢复的大小）
- 发送键与忙碌时排队模式
- 工具展开、时间戳与欢迎页开关
- **omp 可执行文件** 覆盖、解析到的二进制/版本/agent 目录
- **语音模型** 目录（默认 `~/.nyx/models`）

## 通知

在 **设置 → 通知** 中控制系统原生通知：

- **启用通知**：总开关（`notificationsEnabled`）。
- **智能体需要批准**：工具、计划与权限审批（`notifyApproval`）。
- **智能体等待输入**：等待回复的确认、提问与表单（`notifyInput`）。
- **智能体已完成**：回合完成，并附带可选的助手回复预览（`notifyComplete`）。
- **智能体出错**：回合失败或工作进程连接断开（`notifyError`）。
- **扩展通知**：`extension_ui_request` 通知消息与 `nyx_notify` 宿主工具（`notifyExtension`）。
- **发送测试通知**：通过当前平台后端发送一条示例通知。

Windows 使用带 Nyx 应用图标和 AppUserModelId 图标的系统 Toast；macOS 从 `Nyx.app` 使用原生 UserNotifications，让通知中心显示应用图标（直接运行开发二进制时回退到 `terminal-notifier`/`osascript`）；Linux 将图标传给 `notify-send`，并在失败时传给 `gdbus` 回退。偏好保存在 `~/.nyx/config.json`。

## omp 设置

该标签页会渲染 `omp config list --json` 返回的全部键，支持分组、搜索、编辑、重置，以及只显示已修改项。写入通过 `omp config set`，重置通过 `omp config reset`。当前 omp 版本中不存在的设置不会显示。

更改 omp 可执行文件路径时，Nyx 会清空缓存的配置 schema 与默认值，从新二进制重新加载，并刷新版本门控界面。

## 配置文件

直接编辑 omp 原始文件：

- `config.yml` 与 `config.yaml`
- `models.yml` 与 `models.yaml`
- `AGENTS.md`

编辑器提供行号、未保存修改追踪与 **保存** 按钮（`Ctrl/⌘ + S`）。覆盖前会生成备份 `<name>.nyx.bak`。**重新加载** 会丢弃本地修改并重新读取文件。

### 文件内搜索

按 `Ctrl/⌘ + F` 或点击编辑器工具栏的搜索按钮。搜索栏支持：

- 高亮全部匹配，并突出当前匹配项
- 显示 `当前 / 总数` 匹配数量
- 使用 `Enter`、`Shift + Enter` 或上下箭头切换匹配
- 自动滚动到当前匹配位置
- 保持焦点，连续按 Enter 可逐个跳转
- 使用 `Esc` 或 `X` 按钮关闭

![omp 设置标签](/screenshots/zh-cn-settings-omp.png)

## 更新

**设置 → 更新** 会检查 GitHub Releases 并安装匹配当前平台的资源。可选择 **稳定版** 或 **测试版** 通道，配置可选更新代理，以及设置下载临时目录（默认 `~/.nyx/temp`）。同一页面还会通过 `omp update --check` / `omp update` 检查和安装 omp 更新；`omp update` 会自动检测 omp 的安装方式，并通过对应机制更新（二进制增量补丁、Homebrew、mise、bun 或 npm）。更新 omp 后请重启 Worker 以使用新二进制。

![更新](/screenshots/zh-cn-updates.png)

## 相关页面

- [键盘快捷键](/zh/reference/shortcuts)
- [数据与存储](/zh/reference/data-paths)
- [omp 兼容性](/zh/reference/omp-compatibility)
