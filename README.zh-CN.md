<p align="center">
  <img src="assets/icon.png" width="112" alt="Nyx Logo">
</p>

<h1 align="center">Nyx</h1>
<p align="center"><strong>为 omp 而作的夜曲。</strong></p>
<p align="center"><a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a></p>

Nyx 是 [oh-my-pi](https://github.com/can1357/oh-my-pi)（`omp`）的原生桌面客户端。一个窗口管理真实的 `omp --mode rpc-ui` 工作进程——每个工作进程绑定一个工作区，内部可以开多个会话——没有本地服务、WebView 或浏览器。

## 下载与安装

从 [GitHub Releases](https://github.com/Vincent-the-gamer/Nyx/releases) 下载最新版本：

| 平台 | 文件 |
| --- | --- |
| Windows x64 | `nyx-windows-x64.exe` |
| macOS（Intel + Apple Silicon） | `nyx-macos-universal.zip`（内含 `Nyx.app`） |
| Linux x64 | `nyx-linux-x64` |

运行要求：

- 已安装 [oh-my-pi](https://github.com/can1357/oh-my-pi)（`omp`）并在 `PATH` 中（已验证 omp 19.8.14–19.8.16），或在 **设置 → 通用** 指定可执行文件。Nyx 会按已安装的 omp 版本动态匹配配置列表与功能；旧版 omp 不提供的设置和能力会自动隐藏。
- 桌面环境支持 Vulkan、DX12 或 Metal。
- `PATH` 中有 `curl`，用于自更新。
- 语音输入需要麦克风。

目前尚未做 Developer ID 签名与公证，macOS 的 `.app` 采用 ad-hoc 签名。macOS 请解压后直接打开 `Nyx.app`（保留 `.app` 包才能让 macOS 正常显示菜单栏托盘图标，也便于 Thaw 这类菜单栏管理器按 bundle ID 识别；同时 macOS 才能在该构建版本内记住文件夹与麦克风授权）。如果把“下载”“桌面”或“文稿”选作工作区，请允许一次文件夹访问弹窗。Linux 上如无执行权限请先运行 `chmod +x`，并按系统提示允许运行。

### 更新

在 **设置 → 更新** 中检查 GitHub Releases、查看下载进度并安装当前平台文件；开启自动更新后会下载、安装并重启 Nyx。

- **稳定通道**（默认）：只接收正式版。
- **测试通道**：额外接收 alpha 与 beta 预发布版。

手动检查与自动更新都使用当前选择的通道。更新代理默认关闭，可启用系统代理检测或手动填写地址与端口。更新下载与解压默认使用 `~/.nyx/temp`，可在 **设置 → 更新 → 下载临时目录** 修改（保存在 `~/.nyx/config.json` 的 `tempDir` 中）。

同一页面也通过已配置的 `omp` CLI 检查并安装 `omp` 更新（`omp update --check` / `omp update`）。`omp update` 会自动检测 omp 的安装方式，并通过对应机制更新（二进制增量补丁、Homebrew、mise、bun 或 npm）。更新正在运行的工作进程前，请重启它以便使用新的 `omp` 可执行文件。

## 使用方式

1. 打开 Nyx 时不会启动任何 `omp` 工作进程。在 **会话** 或侧栏中选择一条历史会话，会为它所在的工作区启动（或复用）对应工作进程并恢复该对话；点击 **新建会话** 时才会为当前工作区按需启动工作进程。在 **模型** 页面选择模型或登录模型厂商，也可以点击 **自定义提供商** 添加 OpenAI 兼容或 Anthropic 兼容端点；Nyx 会将其写入 `~/.omp/agent/models.yml`，并保留其他提供商与注释。
2. 在 **工作进程** 页面为其他工作区创建工作进程。每个工作进程独立保存会话列表、分支和 omp 进程；切换工作进程不会停止后台回合，因此多个工作进程可以并行执行 Agent 任务。Nyx 只运行一个实例。
3. 可以对话、排队消息、中止回合、用 `!` 运行 shell 命令，以及使用 `/` 斜杠命令。点击回形针按钮（或输入 `@`）会打开系统原生文件选择器：图片作为附件发送，其他文件会插入为 `@路径` 提及（omp 19.8.15+ 可通过提及读取支持的音频/视频文件，模型目录也会展示其音频/视频输入能力）。omp 19.8.15+ 的自定义提供商还可以在图片和音频之外声明视频输入。也可以直接粘贴复制的图片或文件，或从系统文件管理器拖拽到输入框。**智能体** 页面管理子智能体与后台作业。
4. 在 **设置** 中管理全部 omp 设置和原始配置文件；在 **集成** 中管理 MCP 服务器、插件、市场、Skills 与凭据。
5. 工具审批和选项对话框会直接显示在 Nyx 中。工具卡片按 **输入 → 批准（仅在需要批准时显示）→ 输出** 排列：批准内容以黄色审计框标注，输入/输出日志均带语法高亮。非审批类选项会在对话中生成专用卡片，展示 Agent 给出的全部选项与用户选择的结果。单选审批点击即提交；选项对话框支持额外填写自定义回复，并提供 **确认** 与 **停止会话** 按钮。可在 `~/.nyx/config.json` 设置 `expandTools`（或开启 **设置 → 通用 → 默认展开工具调用**）让工具日志默认展开。输入框底部还会显示当前会话总 Token、缓存命中率、费用、工具调用次数和上下文窗口环形指示（悬停查看详情）。

### 语音输入

点击输入框里的麦克风。如果 `stt.enabled` 尚未开启，Nyx 会通过 omp 配置启用它，并在同一个工作进程上直接开始听写，不会重启当前会话。Nyx 会先检查语音模型：首次使用会在输入框上方的状态条中用进度条显示模型下载百分比（默认 `local/fluid-speech-pro` 约 800 MB）。模型与语音运行时默认保存在 `~/.nyx/models`，状态条会显示当前下载目录。再次点击麦克风即可取消下载或停止收音；收音/转写时输入框上方会显示动态音频波形，转写文字会插入输入框。语音语言与模型遵循 omp 的 `stt.*` 与 `modelRoles.dictation` 设置。macOS 首次使用时请允许麦克风权限。

### 系统通知

Nyx 会为 Agent 事件发送原生系统通知：需要批准、等待输入、回合完成、任务出错以及 omp 扩展通知。可在 **设置 → 通知** 中分别开关总开关与各事件类型；偏好保存在 `~/.nyx/config.json` 的 `notificationsEnabled`、`notifyApproval`、`notifyInput`、`notifyComplete`、`notifyError` 与 `notifyExtension` 中。通知在每个平台都使用 Nyx 应用图标：Windows 将图标写入 Toast 与 AppUserModelId；macOS 从 `Nyx.app` 通过原生 UserNotifications 发送（直接运行开发二进制时回退到 `terminal-notifier` 或 `osascript`）；Linux 将图标路径传给 `notify-send` 和 `gdbus` 回退。页面内提供 **发送测试通知** 按钮。

### 界面截图

| 首页 | omp 设置 |
| --- | --- |
| ![首页](shots/zh-cn.png) | ![omp 设置](shots/zh-cn-settings-omp.png) |

| 客户端设置 | 更新（Nyx 与 omp） |
| --- | --- |
| ![客户端设置](shots/zh-cn-settings.png) | ![更新](shots/zh-cn-updates.png) |

### 快捷键

| 动作 | 快捷键 |
| --- | --- |
| 新会话 | `Ctrl/⌘ + Shift + O` |
| 命令面板 | `Ctrl/⌘ + K` |
| 设置 | `Ctrl/⌘ + ,` |
| 展开/收起侧栏 | `Ctrl/⌘ + B` |
| 对话 / 会话 / 模型 / 用量 | `Alt + 1 / 2 / 3 / 4` |
| 全局搜索会话 | `Ctrl/⌘ + Shift + F` |
| 配置文件编辑器内查找 | `Ctrl/⌘ + F` |
| 智能体 / 工作进程 / 集成 | `Alt + 5 / 6 / 7` |
| 发送（发送键 = Enter） | `Enter`（`Shift+Enter` 换行） |
| 发送（发送键 = Ctrl+Enter） | `Ctrl/⌘ + Enter` |
| 中止当前回合 | `Ctrl/⌘ + .` |
| 接受幽灵文本预测 | `Tab` |
| 继续上一回合（`.` 或 `c`，空闲时） | 发送 `.` 或 `c` |
| 保存配置文件（编辑器内） | `Ctrl/⌘ + S` |
| 关闭弹层 / 取消对话框 | `Esc` |

偏好保存在 `~/.nyx/config.json`（例如 `expandTools`、`bgMotion`、`queueMode`、`tempDir`、`rememberWindow`、`windowPlacement`）；omp 设置仍保存在 omp 自己的配置目录中，可在 Nyx 内编辑。窗口大小、位置与最大化状态默认会在下次启动时恢复；`--size` 会覆盖恢复的大小，关闭 **设置 → 通用 → 记录窗口大小和位置** 会清空已保存的窗口信息。语音模型目录可在 **设置 → 通用 → 语音模型** 中自定义（默认 `~/.nyx/models`），修改时会迁移已下载文件并通过缓存链接让 omp 直接使用，无需重启会话。更新临时目录可在 **设置 → 更新** 中自定义（默认 `~/.nyx/temp`）。Git 工作区可点击顶栏分支标签查看当前分支、upstream/ahead/behind、工作区状态与最近提交；**工作进程** 页面也会显示各工作进程的分支、状态与最新提交。

### 说明与限制

- omp 的 `--mode rpc-ui` 不提供计划模式，也不处理仅限终端 UI 的斜杠命令（`/loop`、`/schedule`、`/collab` 宿主启动/停止、`/join`、`/vibe`、`/precise`、`/guided-goal`）；这些仍可在 omp 终端使用。
- `omp git`、`omp shell`、`omp acp` 等全屏交互式子命令仍需终端；非交互式子命令可在 **设置 → 通用 → omp 命令行** 运行。
- 扩展 HTML 表单支持安全子集（输入框、textarea、select、单选/复选、label、校验属性），不执行脚本；扩展 widget 只显示纯文本行。
- `.nyxcast` 录制可导出为 `.ompcast` 用于 `omp clip`；分享片段受终端网格分辨率（120×38 字符）与约 4 fps 限制。
- 目前尚未代码签名与公证。Nyx 更新需要 `curl` 与安装路径的写权限；omp 更新使用 `omp` 自身配置的更新通道与权限。
- Thaw 等菜单栏管理器默认会把新出现的菜单栏项放入 Hidden。若 Nyx 托盘图标没有出现在菜单栏，请在 Thaw 的 Layout 中将 Nyx 拖到 Visible，并把 **New Items** 标记也拖到 Visible。

## 参与贡献

欢迎人类开发者和 AI Agent 参与 Nyx 开发。Nyx 使用 Fork + Pull Request 的协作流程：

1. Fork 本仓库，并从最新的上游 `main` 创建分支，命名格式为 `<type>/<slug>`（例如 `feat/session-search`、`fix/title-chip`、`docs/contributing-guide`）。
2. 每个分支只包含一个逻辑变更，提交信息遵循 Conventional Commits。
3. 运行相关检查：`cargo build --locked`、`cargo test --locked`、`cargo clippy --locked --all-targets -- -D warnings`；修改 VitePress 文档时运行 `cd docs && bun install --frozen-lockfile && bun run build`。
4. 按照规定的 PR 标题和描述格式向 `main` 提交 Pull Request。

开始前请完整阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。如果使用 AI Agent 参与开发，请让它先阅读 [CONTRIBUTING.md](CONTRIBUTING.md) 和 [AGENTS.md](AGENTS.md)，并严格遵循其中规定的分支、提交、验证与 PR 流程。

## 开发

### 从源码构建

需要稳定版 Rust 工具链（验证版本 Rust/Cargo 1.100.0）以及用于手动运行的 `omp`。Ubuntu/Debian 还需安装 `.github/workflows/build.yml` 中列出的 X11/Wayland/Vulkan/字体依赖。

```bash
cargo build --locked
cargo test --locked
cargo run --release --locked
```

macOS 可用以下命令生成发布用的 `.app` 包：

```bash
scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

打包脚本默认对 `Nyx.app` 做 ad-hoc 签名。若希望 macOS 隐私授权跨更新保留，请设置 `NYX_CODESIGN_IDENTITY="Developer ID Application: …"` 使用稳定签名身份（正式发布还需要公证以通过 Gatekeeper）。

程序支持 `--help` 与 `--version`。用于无系统窗口截图的界面检查：

```bash
nyx --screenshot out.png --view settings --settings-tab updates --size 1440x900 --lang zh-CN
```

`--view` 支持 `chat|sessions|models|usage|agents|workers|integrations|settings`。

### CI 与发布

- `.github/workflows/build.yml`：向 `release` 分支推送时构建 `nyx-windows-x64.exe`、`nyx-macos-universal.zip`（内含 `Nyx.app`）、`nyx-linux-x64` 并上传为 workflow artifact。
- `.github/workflows/release.yml`：推送版本标签（`v*` 或 `*.*.*`）时校验 `Cargo.toml` 版本、构建三个平台文件并发布 GitHub Release。正式版与 beta 标签发布为普通 release，alpha 标签归档为 pre-release。
- Nyx 的稳定通道只接收正式版；测试通道额外接收 alpha 与 beta 版本。

### 项目结构

```text
assets/             图标、内置字体、omp 配置本地化说明
shots/              README 截图
src/
  app.rs            应用状态、事件循环、omp RPC 接线、壳层与对话
  omp.rs            omp --mode rpc-ui 工作进程、帧重组与事件环
  protocol.rs       消息模型、历史恢复与 RPC 帧处理
  pages.rs          会话、模型、用量页面
  settings.rs       偏好、omp 设置、配置编辑器与快捷键
  overlays.rs       弹层、模态框、扩展 UI 请求与文件选择器
  extras.rs         会话树、智能体/作业/直播、实时语音与听写
  integrations.rs   MCP、插件、市场、Skills 与凭据
  update.rs         GitHub Release 检查、更新通道与安装辅助
  recording.rs      .nyxcast 播放、.ompcast 导出与片段上传
  model_store.rs    语音模型缓存链接与可配置存储迁移
  speech.rs         语音模型检查与进度下载编排
  gitinfo.rs        只读分支、状态与最近提交检查
  window_chrome.rs  无边框标题栏、原生窗口按钮与缩放手柄
  tray.rs           系统托盘
  single_instance.rs  单实例锁
  markdown.rs, syntax.rs, theme.rs, widgets.rs, smooth_text.rs, i18n.rs
build.rs, Info.plist  将 macOS 麦克风权限说明嵌入二进制
```

### 字体与许可

Nyx 采用 MIT 许可证。内置字体采用 SIL Open Font License 1.1：**Space Grotesk**（西文标题）、**Plus Jakarta Sans**（西文界面）、**Noto Sans SC**（中文标题与界面）、**JetBrains Mono**（代码）。许可证文件位于 `assets/fonts/`。

omp 及其文档归各自作者所有。
