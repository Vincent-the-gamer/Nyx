---
layout: home
hero:
  name: Nyx
  text: A nocturne for omp.
  tagline: One native desktop window for oh-my-pi. Real rpc-ui workers, parallel workspaces, searchable sessions and the complete omp config — with no browser, no WebView, and no local server.
  image:
    src: /logo.svg
    alt: Nyx
  actions:
    - theme: brand
      text: Get started
      link: /guide/getting-started
    - theme: alt
      text: View source
      link: https://github.com/Vincent-the-gamer/Nyx
features:
  - icon:
      src: /icons/window.svg
      alt: ''
      wrap: true
    title: Native by design
    details: Rust + egui. One process, one window, native input and filesystem access — no local server and no browser runtime.
  - icon:
      src: /icons/workers.svg
      alt: ''
      wrap: true
    title: Real omp workers
    details: Every worker owns a workspace-bound omp --mode rpc-ui process. Switch workers while background turns keep running.
  - icon:
      src: /icons/search.svg
      alt: ''
      wrap: true
    title: Search everywhere
    details: Find sessions across workers by title, preview, model or directory, and search inside raw omp config files with Ctrl+F.
  - icon:
      src: /icons/models.svg
      alt: ''
      wrap: true
    title: Full model control
    details: Live model catalog, provider sign-in, role shortcuts, thinking and fast modes, custom providers and media input badges.
  - icon:
      src: /icons/usage.svg
      alt: ''
      wrap: true
    title: Version-aware
    details: Nyx reads the installed omp version and config schema. Unsupported settings and capabilities stay out of the way automatically.
  - icon:
      src: /icons/extensions.svg
      alt: ''
      wrap: true
    title: Integrations included
    details: Manage MCP servers, plugins, marketplace, skills, credentials, and extension prompts without leaving the window.
---

## One window, real sessions

Nyx is a desktop client for [oh-my-pi](https://github.com/can1357/oh-my-pi) (`omp`). It launches and drives real `omp --mode rpc-ui` workers, renders the transcript natively, and keeps each workspace's sessions and background work alive while you move between workers.

The interface is dark by default — midnight surfaces, white type and violet light — and adapts its settings to the omp build you actually have installed.

![The Nyx home window](/screenshots/home.png)

## Start here

- **[Getting started](/guide/getting-started)** — install Nyx, connect omp, open your first session.
- **[Chat & composer](/guide/chat)** — messages, attachments, slash commands, approvals and voice input.
- **[Sessions & workers](/guide/sessions)** — workspaces, parallel workers, branches and global session search.
- **[omp compatibility](/reference/omp-compatibility)** — exactly which omp releases expose which features.

## Build from source

```bash
git clone https://github.com/Vincent-the-gamer/Nyx.git
cd Nyx
cargo build --locked
cargo run --release --locked
```

See **[Development](/development/)** for platform dependencies, packaging and release details.
