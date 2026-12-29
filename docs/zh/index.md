---
layout: home
hero:
  name: Nyx
  text: 为 omp 而生的夜色工作台。
  tagline: 一个原生桌面窗口，装下 oh-my-pi 的全部工作。真实的 rpc-ui Worker、并行工作区、可检索的会话与完整的 omp 配置——没有浏览器，没有 WebView，也没有本地服务。
  image:
    src: /logo.svg
    alt: Nyx
  actions:
    - theme: brand
      text: 快速开始
      link: /zh/guide/getting-started
    - theme: alt
      text: 查看源码
      link: https://github.com/Vincent-the-gamer/Nyx
features:
  - icon:
      src: /icons/window.svg
      alt: ''
      wrap: true
    title: 原生桌面体验
    details: Rust + egui。单进程、单窗口，原生输入与文件系统访问——没有本地服务，也没有浏览器运行时。
  - icon:
      src: /icons/workers.svg
      alt: ''
      wrap: true
    title: 真实的 omp Worker
    details: 每个 Worker 持有绑定工作区的 omp --mode rpc-ui 进程。切换 Worker 时，后台任务仍会继续运行。
  - icon:
      src: /icons/search.svg
      alt: ''
      wrap: true
    title: 处处可搜索
    details: 按标题、预览、模型或目录跨 Worker 检索会话；在原始 omp 配置文件中用 Ctrl+F 查找。
  - icon:
      src: /icons/models.svg
      alt: ''
      wrap: true
    title: 完整的模型控制
    details: 实时模型目录、服务商登录、角色快捷设置、思考与快速模式、自定义服务商以及媒体输入标记。
  - icon:
      src: /icons/usage.svg
      alt: ''
      wrap: true
    title: 感知 omp 版本
    details: Nyx 读取已安装的 omp 版本与配置 schema，自动隐藏当前版本不支持的设置与能力。
  - icon:
      src: /icons/extensions.svg
      alt: ''
      wrap: true
    title: 集成开箱即用
    details: 在一个窗口内管理 MCP 服务、插件、市场、Skills、凭证，以及扩展弹窗。
---

## 一个窗口，真实会话

Nyx 是 [oh-my-pi](https://github.com/can1357/oh-my-pi)（`omp`）的桌面客户端。它启动并驱动真实的 `omp --mode rpc-ui` Worker，原生渲染对话记录，并在你切换 Worker 时保留每个工作区的会话与后台任务。

界面默认采用暗色——午夜般深邃的基底、白色文字与紫色微光——并根据你实际安装的 omp 版本调整设置项。

![Nyx 主窗口](/screenshots/zh-cn.png)

## 从这里开始

- **[快速开始](/zh/guide/getting-started)** — 安装 Nyx、连接 omp、打开第一个会话。
- **[对话与输入框](/zh/guide/chat)** — 消息、附件、斜杠命令、审批与语音输入。
- **[会话与 Worker](/zh/guide/sessions)** — 工作区、并行 Worker、分支与全局会话搜索。
- **[omp 兼容性](/zh/reference/omp-compatibility)** — 每个 omp 版本究竟开放哪些能力。

## 从源码构建

```bash
git clone https://github.com/Vincent-the-gamer/Nyx.git
cd Nyx
cargo build --locked
cargo run --release --locked
```

平台依赖、打包与发布流程见 **[开发](/zh/development/)**。
