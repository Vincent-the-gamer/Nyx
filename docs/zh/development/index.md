---
title: 从源码构建
description: 构建、打包 Nyx 并参与文档开发。
---

# 从源码构建

## 环境要求

- 稳定版 Rust 工具链（已验证 Rust/Cargo 1.100.0）
- 手动运行时需要 `omp`
- Ubuntu/Debian 上需要安装 `.github/workflows/build.yml` 中列出的 X11/Wayland/Vulkan/字体依赖

## 构建与运行

```bash
git clone https://github.com/Vincent-the-gamer/Nyx.git
cd Nyx
cargo build --locked
cargo test --locked
cargo run --release --locked
```

常用检查：

```bash
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
```

二进制支持 `--help` 与 `--version`；截图与播放参数见 [命令行](/zh/reference/cli)。

## macOS 应用包

使用以下命令构建发布用 `.app` 包：

```bash
scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

脚本默认对 `Nyx.app` 进行 ad-hoc 签名。如需在更新后保留 macOS 隐私授权，请指定稳定签名身份：

```bash
NYX_CODESIGN_IDENTITY="Developer ID Application: …" \
  scripts/package-macos.sh target/release/nyx dist/nyx-macos-universal.zip
```

真正的 Developer ID 还需要公证才能通过 Gatekeeper。

## 项目结构

```text
assets/                标志、图标、内置字体与本地化 omp 描述
shots/                 README 截图
src/
  app.rs               应用状态、事件循环、omp RPC 接线、外壳与对话
  omp.rs               omp --mode rpc-ui Worker、帧重组、事件环
  omp_caps.rs          版本与配置 schema 能力检测
  protocol.rs          对话模型、历史恢复、RPC 帧归约
  pages.rs             会话、模型、用量页面
  settings.rs          偏好、omp 设置、配置编辑器、快捷键
  overlays.rs          弹出层、弹窗、扩展 UI 请求、文件选择器
  extras.rs            会话树、智能体/任务/流、实时语音与听写
  integrations.rs      MCP、插件、市场、Skills、凭证
  update.rs            GitHub Release 检查、通道选择、安装辅助
  recording.rs         .nyxcast 播放器、.ompcast 导出、clip 上传
  model_store.rs       语音模型缓存链接与存储迁移
  speech.rs            语音模型检查/下载进度编排
  gitinfo.rs           只读分支、状态与最近提交检查
  window_chrome.rs     无边框标题栏、系统控件、缩放手柄
  tray.rs              系统托盘集成
  single_instance.rs   按配置的单实例锁
  markdown.rs          转义安全的 Markdown 渲染器
  syntax.rs            语法高亮器
  theme.rs             调色板、内置字体、egui 样式、背景
  widgets.rs           手绘矢量图标与共享控件
  i18n.rs              英文 / 简体中文 / 繁体中文字符串
build.rs, Info.plist    嵌入 macOS 麦克风用途描述
```

## CI 与发布

- `.github/workflows/build.yml` 在推送到 `release` 时构建 `nyx-windows-x64.exe`、`nyx-macos-universal.zip`（包含 `Nyx.app`）与 `nyx-linux-x64`。
- `.github/workflows/release.yml` 在版本标签（`v*` 或 `*.*.*`）时运行：校验标签与 `Cargo.toml` 一致，构建三个平台资源并发布 GitHub Release。稳定版与 beta 标签正常发布；alpha 标签作为预发布版本发布。
- Nyx 的 **稳定版** 通道只接受稳定发布；**测试版** 同时接受 alpha 与 beta 发布。

## 文档站点

文档使用 VitePress 构建，位于 `docs/`：

```bash
cd docs
bun install
bun run dev
```

使用 `bun run build` 构建静态站点，`bun run preview` 预览。英文位于根路径，简体中文位于 `/zh/`。

## 字体与许可证

Nyx 使用 MIT 许可证。内置字体使用 SIL Open Font License 1.1：**Space Grotesk**（英文标题）、**Plus Jakarta Sans**（英文界面正文）、**Noto Sans SC**（中文显示/界面）与 **JetBrains Mono**（代码）。许可证文件与字体一起位于 `assets/fonts/`；文档站点使用 Space Grotesk、Noto Sans SC 与 JetBrains Mono。

omp 及其文档归各自作者所有。
