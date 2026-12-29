---
title: Models & providers
description: Browse the omp model catalog, sign in to providers and add custom providers.
---

# Models & providers

Open **Models** (`Alt + 3`) to manage the model catalog and provider accounts used by omp. The catalog comes from `omp models --json`; **Refresh** runs `omp models refresh`.

## Model catalog

- Filter by provider or search the catalog.
- Set the active model, thinking level and fast mode for the current worker.
- Role shortcuts include `smol`, `slow`, `plan`, `default`, `vision`, `commit`, `title`, `memory`, `advisor` and `task`.
- Provider sign-in and sign-out go through omp RPC, so credentials stay in omp's own store.
- Model rows show input capabilities as badges: `image`, `audio` and `video` (video is available with omp `19.8.15+`).

## Custom providers

Use **Custom provider** on the Models page to add an OpenAI-compatible or Anthropic-compatible endpoint. Nyx writes it into `~/.omp/agent/models.yml` without touching other providers or comments.

The editor lets you set:

- Provider ID, display name, base URL and optional headers
- Authentication (API key or environment variable)
- Models, including context window and max tokens
- Input modalities: **image**, **audio**, and — on omp `19.8.15+` — **video**

The generated YAML writes `input: [text, image, audio, video]` according to the selected flags. On older omp builds the **Video input** toggle is hidden and `video` is not written. Audio input remains available because the verified omp `19.8.14` catalog supports it.

## Thinking, fast and plan modes

The composer exposes thinking and fast-mode controls for the active model. Plan mode and goal commands are sent through omp prompts; availability depends on the commands reported by the installed omp worker. See [omp compatibility](/reference/omp-compatibility) for version-gated behavior.

## Related pages

- [Usage & costs](/guide/usage)
- [Settings & config files](/guide/settings)
- [omp compatibility](/reference/omp-compatibility)
