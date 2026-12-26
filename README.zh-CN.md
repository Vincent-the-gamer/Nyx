# Nyx

### 为 omp 而作的夜曲。

[English](README.md) | **简体中文**

**面向 [oh-my-pi](https://github.com/can1357/oh-my-pi)（`omp`）的原生跨平台桌面客户端。** 一个窗口统一调度多个真实的 `omp --mode rpc-ui` 工作进程 —— 每个工作进程绑定一个工作区文件夹，内部可开多个会话 —— 没有本地 HTTP 服务，没有 WebView，也没有浏览器。

> [!WARNING]
> **Nyx 仍处于积极开发阶段。** 当前是可供试用的初版：界面、配置格式与构建产物在 1.0 前都可能调整。尚未提供独立界面的能力见[功能对照](#功能对照)；交互式 TUI 流程暂未模拟。

![Nyx — Night Iris](assets/logo-preview.png)

黑色为底，白色为字，紫色为光。Night Iris 标志是一枚超采样紫色渐变方印，中心是午夜食环瞳孔与四芒脉冲星。字体已随应用打包，并与 omp 官网使用同一套西文搭配：标题使用 **Geist Bold**，界面正文使用 **Geist Medium**，中文使用 **Noto Sans SC Bold / Medium**，代码使用 **JetBrains Mono Medium**。每个字体族都内置了中文回退字体，因此即使界面语言为英文，中英混排也保持统一、饱满的观感。

## 界面截图

| 首页 | omp 设置 |
| --- | --- |
| ![首页](shots/home.png) | ![omp 设置](shots/settings-omp.png) |

| 客户端设置 | `@` 文件提及 |
| --- | --- |
| ![客户端设置](shots/settings.png) | ![文件提及](shots/mention.png) |

中文界面：

![中文首页](shots/zh-cn.png)

## 环境要求

- 稳定版 Rust（本机验证：rustc / cargo 1.100.0）
- 已安装 `omp`（本机验证：`omp 19.7.0`；需在 `PATH` 中，或在 设置 → 通用 里手动指定可执行文件）
- 支持 Vulkan、DX12 或 Metal 的桌面环境（eframe / wgpu 原生窗口）
- `PATH` 中有 `curl` 用于检查和下载更新（Windows 10+、macOS 及多数 Linux 桌面自带）

仓库内置全部字体，Windows、macOS、Linux 使用同一套排版，不依赖系统字体。

## 运行

```bash
cargo run --release
```

支持 `nyx --help` 与 `nyx -V`。首次启动会创建 `~/.nyx/config.json`；omp 的配置仍保存在 `omp config path`（通常是 `~/.omp/agent`）。

用于界面检查与问题反馈：`nyx --screenshot out.png --view settings --settings-tab omp --size 1440x900` 会直接回读 egui/wgpu 帧缓冲并退出，不依赖系统窗口截图，因此系统截图空白时仍可用。`--view` 支持 `chat|sessions|models|usage|agents|workers|integrations|settings`，`--lang` 可覆盖界面语言。

## 功能对照

目标不是做缩水版终端，而是让 omp 的真实能力都能在 GUI 里顺手使用。下表如实记录当前覆盖情况。

图例：**原生界面** = 有直接的 GUI 控件；**斜杠 / 配置** = 可在输入框直接输入真实的 omp 斜杠命令，或编辑对应配置项；**规划中** = 暂无独立界面。

| 能力 | 状态 | 说明 |
| --- | --- | --- |
| 流式对话、思考卡片、工具卡片、用量信息 | 原生界面 | Markdown 标题、列表、引用、表格、链接、行内代码、带复制按钮的代码块；工具输入输出与思考块可展开；消息时间戳跟随 omp 的 `display.usage.enabled` 与 `display.usage.items`（`request.stamp`），Nyx 不另设时间戳开关 |
| 输入框控制：模型、推理强度、快速模式、权限审批 | 原生界面 | 单行紧凑控件；模型按 Provider 显示专属图标；模型芯片底部带上下文窗口指示条，悬停显示已用百分比、Token 总量、上次回复缓存命中、费用与工具调用；模型选择器来自 omp 的 `get_model_picker`；切换权限会重启并恢复当前会话。Plan 芯片显示 omp 状态，点击时说明 RPC 限制 |
| 图片、剪贴板图片、`@` 文件提及 | 原生界面 | 单条消息最多 4 张图片；输入 `@` 或点击文件按钮插入相对工作区的 `@路径`；历史图片以缓存、限尺寸缩略图显示 |
| 排队引导 / 后续消息、停止回合 | 原生界面 | 点击移除排队消息，右键将消息移到最前；可正常停止，或选择“停止并发送排队消息” / “停止并恢复排队消息”；可切换忙碌时 Steer / Follow up |
| Shell 命令 | 原生界面 | 消息以 `!` 开头时通过 omp 的 `bash` RPC 执行；输出写入对话，停止按钮可中止正在运行的命令 |
| Goal 目标模式 | 原生界面 | 查看、新建、暂停、继续、移除；目标文案读取自 omp 状态 |
| 输入框预测 | 原生界面 | 跟随 omp 的 `composer.predictions`；空闲时对正文请求 `predict_word` 并在光标后显示幽灵后缀，`Tab` 接受，继续输入时上报 `predict_word_feedback`；空闲时输入 `.` / `c` 会发送 `resume`，与 omp 的继续快捷键一致 |
| 扩展 UI 请求 | 原生界面 | `confirm`、`select`、`input`、`editor`、`ask`、`form`（HTML 子集解析：包裹/外部 `label`、textarea、select、range/color/hidden 输入、radio/checkbox 组、required/disabled/readonly、placeholder），以及通知、状态、标题、编辑器文本、URL 与超时处理；通过 `set_ask_dialog` 启用 `ask`，`setWidget` 文本行显示在输入框上方/下方。单选 `select`（含工具审批）点击选项即提交，单问题 `ask` 选择选项也会直接提交 |
| 会话与工作区 | 原生界面 | 扫描 `~/.omp/agent/sessions`，搜索、打开/恢复（重开当前会话只返回对话，不重启进程；同一工作进程内用 `switch_session` 切换）、新建（在同一工作进程内用 `new_session` 新开会话）、删除（当前会话也可删除，随后新开对话；侧栏最近会话行也提供删除按钮）、重命名、压缩上下文、清空上下文、复制最新回复；工作区弹层与原生文件夹浏览器 |
| 多工作进程管理 | 原生界面 | 工作进程页面、工作区切换弹层与命令面板可为一个工作区文件夹创建一个 `omp --mode rpc-ui` 进程；切换工作进程不会中断后台回合；可在每个工作进程内新建/查看多个会话，查看分支、权限模式与状态，并独立关闭。工作区列表在重启后保留，恢复的工作进程在首次选中时懒启动 |
| 单实例 | 原生界面 | 每个用户配置只运行一个 Nyx 实例；再次启动 Nyx 会激活已有窗口，而不是打开第二个实例。额外工作区在该窗口内作为工作进程管理 |
| 系统托盘 | 原生界面 | 托盘菜单：显示 Nyx、新建会话、新建工作进程、检查更新、退出；左键恢复窗口；关闭窗口默认隐藏到托盘（设置 → 通用 可关闭）。macOS 使用模板菜单栏图标加标题，并在事件循环就绪后创建托盘项 |
| 更新 | 原生界面 | 检查 GitHub Releases、显示更新日志、下载当前平台产物、退出后由独立辅助脚本安装并重启；设置 → 更新 可选择稳定通道（只收正式版）或测试通道（同时接收 alpha/beta 预发布版），自动检查/下载/退出安装也遵循所选通道。设置 → 通用 还可通过 `omp update` 检查并安装 omp 更新 |
| 模型目录与模型角色 | 原生界面 | 实时 `omp models --json` 目录（按 Provider 显示专属图标）、按 provider 筛选，以及 `smol`、`slow`、`plan`、`default`、`vision`、`commit`、`title`、`memory`、`advisor`、`task` 角色快捷入口 |
| 厂商登录 / 登出 | 原生界面 | RPC 登录与登出流程；授权链接与提示均以对话框呈现 |
| 用量与统计 | 原生界面 | 全宽提供商额度卡片（支持嵌套 `amount.usedFraction`/`remainingFraction`、百分比与 token 窗口、重置倒计时、状态标签）；`omp stats --json` 的请求、Token、费用、缓存节省及分模型表格；全宽可展开原始 JSON 查看器 |
| Nyx 偏好设置 | 原生界面 | 语言（English / 简体中文 / 繁體中文）、强调色、背景、动态效果、字号比例、密度、发送键、排队方式 |
| omp 设置 | 原生界面 | `omp config list --json` 的全部键（本机 707 项）：分组、搜索、编辑、重置、仅看已修改；说明按 English / 简体中文 / 繁體中文 本地化；枚举项使用来自 omp 合法值的下拉选择；数组/对象值可在内联 JSON 高亮编辑器中修改并校验。终端/TUI 专属的 omp 配置仍完整可编辑并作用于 omp 本身，Nyx 自身外观由设置 → 通用控制 |
| 原始配置文件 | 原生界面 | 内置编辑器支持 `config.yml`、`config.yaml`、`models.yml`、`models.yaml`、`AGENTS.md`，带 YAML/Markdown 语法高亮、行号、保存前备份与错误提示 |
| 窗口外观与布局 | 原生界面 | 无边框圆角窗口（Windows 11 DWM 圆角 / macOS 内容层遮罩）、可拖拽自定义标题栏与平台原生窗口按钮（Windows 标题按钮、macOS 红绿灯、Linux Adwaita 圆形按钮）、边缘缩放手柄、单行紧凑输入框控件、占位文字垂直居中、固定底部的侧栏页脚、窄窗口自适应布局与自动换行工具栏 |
| 命令面板与快捷键 | 原生界面 | 可搜索操作面板 + 输入框斜杠命令面板 |
| 旁问（`/btw`） | 原生界面 | 通过原生 RPC `btw`：`/btw <问题>` 发起旁问，`/btw cancel` 取消，空 `/btw` 查看历史；完成的回答会写入对话记录 |
| 进阶斜杠命令：`/export`、`/share`、`/handoff`、`/retry`、`/todo`、`/jobs`、`/context`、`/mcp`、`/plugins`、`/skills`、`/advisor`、`/prewalk` 等 | 原生界面 + 斜杠 / 配置 | 输入框斜杠面板会列出 omp 通过 RPC 上报的全部命令（`get_available_commands`，可滚动）并原样发送参数；会话树、Fork/Branch 选择器、交接、HTML 导出、`/share`、清空上下文与扩展上下文开关已放入会话菜单；`/goal` 与 `/btw` 直接使用对应的 RPC 命令 |
| 仅终端 UI 的斜杠命令（`/plan`、`/loop`、`/schedule`、`/collab` 宿主启动/停止、`/join`、`/vibe`、`/precise`、`/guided-goal`） | 已知边界 | omp 的 RPC 模式不上报也不处理这些命令。Nyx 在输入 `/plan`/`/join` 时解释限制，在 `/collab` 时展示现有协作宿主与链接；这些功能仍可在 omp 终端中使用 |
| Slow 模式、缓存预热、自动压缩、自动重试、队列/中断语义、provider 调优 | 原生界面 | 会话菜单可通过 RPC 切换慢速模式、自动压缩、自动重试，循环缓存预热（`off → streaming → idle`），并切换引导投递、后续投递与打断模式；持久化值位于 omp 设置 |
| 子智能体、后台任务、直播宿主、树 / Fork / Branch 导航 | 原生界面 | 智能体页面列出实时子智能体（查看对话记录、引导、取消）、守护进程后台作业（日志、停止、重启、强杀）、协作宿主，以及 `omp stream --no-tui` 直播控制台（标题、直播链接、日志、聊天输入、复制/打开链接）；会话树弹窗支持移动、派生与分支 |
| MCP / 插件 / 市场 / Skills 管理界面 | 原生界面 | 集成页面：列出/添加/移除用户与项目 `mcp.json` 的 MCP 服务器、插件安装/卸载、市场列表/添加/更新/浏览/安装、Skillshare 列表/搜索/安装/卸载、桌面控制开关，以及命名 `omp secrets`（列出、通过 stdin 添加、移除） |
| 实时语音、听写、屏幕录制/片段、协作宿主列表、桌面控制 | 原生界面 | 输入框提供实时语音与听写按钮（RPC `live_*` / `dictation_*`，显示阶段、音量条、静音与转写条）；`stt.enabled` 未开启时点击麦克风会通过 omp 配置自动启用、保会话重启工作进程并开始听写（首次使用由 omp 下载语音模型）；协作宿主与链接在智能体页面；桌面控制通过 `computer.enabled`；会话菜单或 `/record` 可在 Nyx 中原生录制屏幕到 `~/.nyx/recordings/*.nyxcast`，内置播放器支持暂停、拖动、重新开始与 0.5×/1×/2× 倍速。完整兼容 `omp clip`：`.nyxcast` 按需转换为真正的 `.ompcast`（真彩色 `.ompcast` viewport/patch 帧），通过 `omp clip` 上传，可填写标题、描述与可选 `--server`，返回链接支持复制/浏览器打开。Nyx 也会列出并原生播放 `~/.nyx/recordings` 和 omp `/record` 临时目录中的 `.ompcast`，兼容 `omp play` |
| omp CLI 桥接 | 原生界面 | 设置 → 通用 → omp 命令行可直接运行任意非交互式 `omp` 子命令（如 `worktree list --json`、`gc --json`、`browser-relay install`、`agents unpack`、`setup speech --check`），支持引号参数并显示 stdout/stderr；有状态的功能同时提供上面的原生界面 |
| Host tool / URI 注册、凭据导入导出、按账号重置用量界面 | 原生界面 | Nyx 注册宿主工具（`nyx_open_url`、`nyx_notify`）与只读 `nyx://config.json|session.json|state.json` 协议；凭据导出/导入位于集成页面；已保存用量重置可在用量页面列出并使用 |

**结论：** Nyx 已覆盖日常 omp 使用的完整流程——对话、模型、审批、会话、登录、用量、扩展 UI、全部 omp 配置、子智能体/后台作业、会话树分支、集成、语音/听写与宿主桥接。剩余边界见下方说明。

## 快捷键

| 动作 | 快捷键 |
| --- | --- |
| 新会话 | `Ctrl/⌘ + Shift + O` |
| 命令面板 | `Ctrl/⌘ + K` |
| 设置 | `Ctrl/⌘ + ,` |
| 展开/收起侧栏 | `Ctrl/⌘ + B` |
| 对话 / 会话 / 模型 / 用量 | `Alt + 1 / 2 / 3 / 4` |
| 智能体 / 工作进程 / 集成 | `Alt + 5 / 6 / 7` |
| 发送（发送键 = Enter） | `Enter`（`Shift+Enter` 换行；`Ctrl/⌘+Enter` 也可发送） |
| 发送（发送键 = Ctrl+Enter） | `Ctrl/⌘ + Enter` |
| 中止当前回合 | `Ctrl/⌘ + .` |
| 接受幽灵文本预测 | `Tab` |
| 继续上一回合（`.` 或 `c`，空闲时） | 发送 `.` 或 `c` |
| 保存配置文件（编辑器内） | `Ctrl/⌘ + S` |
| 关闭弹层 / 取消对话框 | `Esc` |

## CI 与构建

每次向 **`release`** 分支推送提交时，GitHub Actions 会构建三个桌面平台（`.github/workflows/build.yml`）：

- `windows-latest` → `nyx-windows-x64.exe`
- `macos-latest` → `nyx-macos-universal`（通过 `lipo` 合并 arm64 与 x86_64）
- `ubuntu-22.04` → `nyx-linux-x64`

每次运行都会将二进制作为 workflow artifact 上传。目前尚未配置代码签名与公证。

推送匹配 `*-alpha*` 或 `*-beta*` 的标签会触发 `.github/workflows/prerelease.yml`：校验标签与 `Cargo.toml` 版本一致，构建三个平台并发布 GitHub 预发布版。Nyx 只有在用户选择测试通道时才会获取这些预发布版；稳定通道只接收正式版。

本地发布构建：

```bash
cargo build --release --locked
```

## 项目结构

```text
nyx/
  .github/workflows/build.yml   release 分支触发的 Windows / macOS / Linux 构建
  .github/workflows/prerelease.yml  alpha/beta 标签校验、构建并发布 GitHub 预发布版
  Cargo.toml                    eframe/egui（wgpu）、serde_json、chrono、image、webbrowser
  assets/
    logo.svg                    Night Iris 矢量源文件
    icon.png                    窗口图标
    logo-preview.png
    fonts/                      内置 OFL 字体与许可证
    i18n/omp-descriptions.tsv   omp 配置项的多语言说明
  shots/                        应用内 framebuffer 截图
  src/
    window_chrome.rs            无边框标题栏、平台原生窗口按钮与缩放手柄
    tray.rs                     系统托盘图标、菜单与事件分发
    update.rs                   GitHub Release 检查、下载与退出后安装辅助
    syntax.rs                   YAML / Markdown / JSON 编辑器语法高亮
    extras.rs                   会话树、子智能体/作业/协作/直播、实时语音、听写、宿主桥接
    integrations.rs             MCP / 插件 / 市场 / Skills / 凭据 / 命名密钥页面
    recording.rs                .nyxcast 录制/播放、.ompcast 播放、片段上传弹窗
    ompcast.rs                  ompcast v1 编解码、ANSI SGR 解析、截屏转终端字符帧
    omp_i18n.rs                 omp 配置说明本地化
    main.rs                     窗口启动、视口、图标、CLI
    app.rs                      应用状态、事件循环、omp RPC 接线、壳层、对话、输入框
    backend.rs                  omp CLI 封装、会话扫描、模型目录、用量、文件读写
    omp.rs                      omp --mode rpc-ui 工作进程、分片重组、事件环
    protocol.rs                 消息模型、历史恢复、RPC 帧归约
    overlays.rs                 弹层、模态框、扩展 UI 请求、文件提及选择器
    pages.rs                    Sessions / Models / Usage 页面（含已保存用量重置）
    settings.rs                 Nyx 偏好、omp 设置、文件编辑器、快捷键
    markdown.rs                 转义安全的 Markdown 渲染器
    theme.rs                    调色板、内置字体、星图 / 极光背景
    widgets.rs                  手绘矢量图标、按钮、chip、开关、卡片
    i18n.rs                     English / 简体中文 / 繁體中文
    single_instance.rs          进程级单实例锁与已有窗口激活
    config.rs                   ~/.nyx/config.json 与 omp 路径解析
```

## 字体与许可

所有内置字体均采用 **SIL Open Font License 1.1**，许可证文件与字体放在同一目录 `assets/fonts/`。

| 用途 | 字体 | 文件 |
| --- | --- | --- |
| 西文标题 / 展示 | Geist Bold | `Geist-Bold.ttf`、`OFL-Geist.txt` |
| 西文界面正文 | Geist Medium | `Geist-Medium.ttf`、`OFL-Geist.txt` |
| 中文标题 / 展示 | Noto Sans SC Bold | `NotoSansSC-Bold.ttf`、`OFL-NotoSansSC.txt` |
| 中文界面正文 | Noto Sans SC Medium | `NotoSansSC-Medium.ttf`、`OFL-NotoSansSC.txt` |
| 代码 / 键名 / 日志 | JetBrains Mono Medium | `JetBrainsMono-Medium.ttf`、`OFL-JetBrainsMono.txt` |

Geist 与 JetBrains Mono 为拉丁静态子集；Noto Sans SC Medium 由官方可变字体实例化为完整字重，Bold 标题字面为紧凑简体子集，缺失字形会回退到完整的 Medium 字面，再回退到 egui 内置字体（罕见符号与表情）。

## 已知边界

- 每个工作进程是一个绑定到工作区文件夹的 `omp --mode rpc-ui` 进程；一个窗口可同时托管多个工作进程，每个工作进程内可通过 `new_session` / `switch_session` 托管多个会话。工作区列表与当前文件夹在重启后恢复，恢复的工作进程在首次选中时才启动。每个用户配置只允许运行一个 Nyx 实例。
- omp 的 `--mode rpc-ui` 协议没有提供计划模式、协作宿主启动/停止或加入、loop、schedule、vibe、precise、guided-goal 的命令；这些仍是终端界面功能。Nyx 支持 omp 通过 `get_available_commands` 上报的全部命令，以及会话树/Fork/Branch RPC、goal、btw、实时语音、听写与扩展 API。
- 自更新来自 GitHub Releases：稳定通道只接受正式版，测试通道还会接收 alpha/beta 预发布版。更新下载与安装依赖 `curl`；覆盖正在运行的可执行文件会延迟到 Nyx 退出后由独立辅助进程执行，安装到受保护目录时可能需要写入权限。omp 更新按钮会调用已安装 omp 自己的 `omp update`，沿用其更新通道与权限。
- 语音输入使用 omp 的麦克风采集与语音模型。首次收音可能下载 omp 的语音依赖（当前版本为 `fluid-speech-pro` 模型）；麦克风权限与模型下载失败会通过提示消息显示。
- `.nyxcast` 在 Nyx 播放器中保留完整截图清晰度。为兼容 `omp clip` / live.omp.sh，导出会转换成真正的 `.ompcast` 帧，并以真彩色终端半块字符渲染，因此分享片段受终端网格分辨率（120×38 字符）与约 4 fps 限制。
- 智能体 → 直播 标签运行的是 omp 自己的 `omp stream --no-tui` 控制台，广播的是该控制台与聊天，而不是 Nyx 窗口的像素中继。
- 扩展 HTML 表单使用轻量解析器（input 含 range/color/hidden、textarea、select、radio/checkbox 组、包裹式与 `label for` 标签、legend、required/disabled/readonly/placeholder 属性）；不执行脚本与 Web Components，复杂表单会退化为可用子集。扩展 widget 只显示纯文本行，不是交互组件。
- `omp git`、`omp shell`、`omp acp` 等全屏/交互式 TUI 子命令仍需要终端；非交互式 CLI 子命令可通过 设置 → 通用 → omp 命令行 运行。
- 暂无代码签名与公证。

## 许可证

MIT。omp 及其文档归各自作者所有。内置字体采用 SIL OFL 1.1。
