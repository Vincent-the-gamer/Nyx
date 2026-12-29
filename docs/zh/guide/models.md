---
title: 模型与服务商
description: 浏览 omp 模型目录、登录服务商并添加自定义服务商。
---

# 模型与服务商

打开 **模型**（`Alt + 3`）管理 omp 使用的模型目录与服务商账号。目录来自 `omp models --json`，点击 **刷新** 会运行 `omp models refresh`。

## 模型目录

- 按服务商筛选或搜索模型。
- 为当前 Worker 设置活跃模型、思考等级与快速模式。
- 角色快捷设置包括 `smol`、`slow`、`plan`、`default`、`vision`、`commit`、`title`、`memory`、`advisor` 与 `task`。
- 服务商登录与退出通过 omp RPC 完成，凭证始终保存在 omp 自己的存储中。
- 模型行会以标记展示输入能力：`image`、`audio` 与 `video`（`video` 需要 omp `19.8.15+`）。

## 自定义服务商

在模型页面点击 **自定义服务商**，可以添加 OpenAI 兼容或 Anthropic 兼容的端点。Nyx 会写入 `~/.omp/agent/models.yml`，不会修改其他服务商或注释。

编辑器支持设置：

- 服务商 ID、显示名称、Base URL 与可选请求头
- 认证方式（API Key 或环境变量）
- 模型列表，包括上下文窗口与最大 Token
- 输入模态：**图片**、**音频**，以及在 omp `19.8.15+` 上可用的 **视频**

生成的 YAML 会根据开关写入 `input: [text, image, audio, video]`。在旧版 omp 上，**视频输入** 开关会隐藏，也不会写入 `video`。音频输入仍然可用，因为已验证的 omp `19.8.14` 目录支持它。

## 思考、快速与计划模式

输入框提供当前模型的思考等级与快速模式控制。计划模式与目标命令会通过 omp 提示词发送；具体可用性取决于已安装 omp Worker 返回的命令。版本门控行为参见 [omp 兼容性](/zh/reference/omp-compatibility)。

## 相关页面

- [用量与费用](/zh/guide/usage)
- [设置与配置文件](/zh/guide/settings)
- [omp 兼容性](/zh/reference/omp-compatibility)
