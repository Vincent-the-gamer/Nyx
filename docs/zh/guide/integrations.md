---
title: 集成与扩展
description: 管理 MCP 服务、插件、Skills、凭证与扩展弹窗。
---

# 集成与扩展

打开 **集成**（`Alt + 7`）即可在 Nyx 中管理 omp 的扩展面：

- **MCP 服务** — 查看与配置已连接的服务
- **插件** 与 **市场** — 浏览和管理已安装或可用插件
- **Skills** — 查看和管理已安装的 Skills
- **凭证** — 查看已保存的服务商凭证

修改会通过 omp 自己的配置/命令写入，因此 omp 终端中看到的也是同一份状态。

## 扩展界面请求

扩展可以要求 Worker 展示弹窗。Nyx 会直接处理通知、状态更新、Widget、编辑器文本、打开链接与取消请求，并安全地排队模态请求（`confirm`、`select`、`input`、`editor`、`ask`、`form`）。

- 扩展 **HTML 表单** 支持安全子集：input、textarea、select、radio/checkbox、label 以及校验属性。不会执行脚本。
- 扩展 **Widget** 以纯文本行显示。
- 响应通过 `extension_ui_response` 发回 omp；取消与超时路径会发送 `{ cancelled: true }`。

## 来自扩展的审批

审批弹窗会内联显示在对话中。在 omp `19.8.16+` 上，由扩展处理的审批会以 `by: "extension"` 记录，并在对话审计中显示为 **已由扩展批准** 或 **已由扩展拒绝**。

::: tip
MCP 服务、插件与 Skills 仍归 omp 管理。如果某个集成需要仅限终端的能力或全屏界面，请在 omp 终端中使用。
:::

## 相关页面

- [设置与配置文件](/zh/guide/settings)
- [限制与故障排查](/zh/reference/troubleshooting)
