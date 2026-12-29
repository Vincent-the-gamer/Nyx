---
title: omp 兼容性
description: Nyx 如何检测已安装的 omp 版本，并自适应设置与功能。
---

# omp 兼容性

Nyx 为 [oh-my-pi](https://github.com/can1357/oh-my-pi) 而构建，并已针对 omp `19.8.14–19.8.16` 验证。它不假设固定版本，而是读取已安装的二进制并调整可见功能。

## 检测方式

1. `omp --version` 提供语义化版本号（例如 `omp/19.8.16`）。
2. `omp config list --json` 提供该版本权威的配置键集合。
3. 如果无法读取配置列表，Nyx 会把 schema 视为未知，不会隐藏依赖配置键的功能。

在 **设置 → 通用** 中切换 omp 可执行文件时，Nyx 会清空缓存的配置值、默认值与 schema，再重新加载，避免旧版本键值残留。

## 配置键由 schema 驱动

**omp 设置** 页面与依赖配置键的控件都遵循 `omp config list --json`，而不是硬编码列表。如果当前 omp 版本没有某个键，它就不会显示。因此 `btw.ternActions`、`compaction.snapcompactReminder` 等新键只会在提供它们的 omp 版本中出现。

## 版本门控功能

只有无法从配置键推断的功能才使用显式版本判断：

| omp 版本 | Nyx 中的能力 |
| --- | --- |
| `19.8.14` | 已验证的基线版本。模型目录/自定义服务商编辑器支持图片与音频输入；类似 Gemini 的视频模态与已购额度界面隐藏。 |
| `19.8.15+` | 模型支持视频输入模态；自定义服务商编辑器显示 **视频输入** 开关；可通过 `@` 提及读取音频/视频文件；自定义服务商 YAML 可写入 `input: [text, image, audio, video]`。 |
| `19.8.16+` | 用量页面显示已购额度（`UsageReport.credits`）；审批审计来源（`by: "extension"`）；处理 `Usage.cacheReadMissing`。 |

当已安装的 omp 版本低于门控要求时，对应界面会隐藏。例如在 omp `19.8.14` 上，Nyx 会隐藏 **视频输入** 开关，也不会向 `models.yml` 写入 `video`。

## 新载荷字段的行为

API 载荷仍以数据为准：

- 只有用量报告包含 `credits` 时才渲染已购额度。
- 只有提供 `cacheReadMissing` 时才改变缓存命中率处理；否则保留原有计算方式。
- 没有 `by` 字段的审批会显示为 **已批准** / **已拒绝**，不带扩展后缀。

## 版本支持策略

- `19.8.14–19.8.16` 是已验证版本。
- 更旧的版本在其 RPC 协议兼容时仍可启动，但版本门控能力会保持隐藏。
- 如果未来 omp 版本修改 RPC 帧或配置 schema，配置项会通过动态 schema 适配；RPC 变化可能需要更新 Nyx。

## 相关页面

- [模型与服务商](/zh/guide/models)
- [用量与费用](/zh/guide/usage)
- [限制与故障排查](/zh/reference/troubleshooting)
