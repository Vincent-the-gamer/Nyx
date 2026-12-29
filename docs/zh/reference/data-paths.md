---
title: 数据与存储
description: Nyx 偏好、omp 设置、会话与缓存分别存放在哪里。
---

# 数据与存储

Nyx 把自己的偏好与 omp 配置分开保存。除非通过 `omp config set/reset` 或配置文件编辑器，Nyx 不会直接修改 omp 配置。

## 路径

| 路径 | 所属 | 内容 |
| --- | --- | --- |
| `~/.nyx/config.json` | Nyx | 客户端偏好（`lang`、`accent`、`background`、`density`、`sendKey`、`queueMode`、`expandTools`、`tempDir`、`modelDir`、`ompPath` 等）。 |
| `~/.nyx/models` | Nyx/omp 语音 | 语音模型与运行时缓存（可在 **设置 → 通用 → 语音模型** 修改）。 |
| `~/.nyx/temp` | Nyx | 更新下载与解压临时目录（可在 **设置 → 更新** 修改）。 |
| `~/.omp/agent` | omp | 默认 agent 目录；实际路径来自 `omp config path`。 |
| `<agent>/config.yml` / `config.yaml` | omp | 主 omp 配置，可在 Nyx 配置文件编辑器中修改。 |
| `<agent>/models.yml` / `models.yaml` | omp | 模型服务商定义；自定义服务商会写入这里。 |
| `<agent>/AGENTS.md` | omp | 智能体指令，可在 Nyx 中编辑。 |
| `<agent>/sessions/<project>/*.jsonl` | omp | **会话** 与全局搜索扫描的已保存对话。 |

`NYX_HOME` 可覆盖 `~/.nyx` 使用的用户主目录。

## 备份

配置文件编辑器覆盖文件前，会在同目录写入 `<name>.nyx.bak`。可以使用 **重新加载** 丢弃未保存修改，必要时也可以手动恢复备份。

## 值得了解的配置字段

- `ompPath` — 可选的 omp 可执行文件覆盖路径
- `sendKey` — `enter` 或 `ctrl-enter`
- `queueMode` — 回合运行期间排队消息的投递方式
- `expandTools` — 自动展开工具日志
- `bgMotion` / `reduceMotion` — 动态背景控制
- `lang` — `en`、`zh-CN` 或 `zh-TW`
- `accent` — `violet`、`orchid` 或 `plasma`
- `background` — `constellation`、`aurora` 或 `plain`
- `fontScale`、`density` — 界面尺寸
- `tempDir`、`modelDir` — 更新临时目录与语音模型存储

外观、语言与布局修改通过临时文件 + 重命名进行原子保存。

## 会话存储

**会话** 页面与全局会话搜索会读取 agent 目录下 `sessions/` 树中的 omp 会话。Nyx 从每个 `.jsonl` 文件开头读取元数据，并扫描最新会话；删除操作需要确认，并会在删除前验证目标文件仍位于会话存储目录内。

## 相关页面

- [设置与配置文件](/zh/guide/settings)
- [命令行](/zh/reference/cli)
- [限制与故障排查](/zh/reference/troubleshooting)
