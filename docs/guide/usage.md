---
title: Usage & costs
description: Read provider limits, token and spend statistics, and purchased credits.
---

# Usage & costs

Open **Usage** (`Alt + 4`) to inspect what omp reports for provider quotas and local session usage. Data comes from `omp usage --json` and `omp stats --json`.

## Provider limits and credits

The report lists each provider's limits and current status. On omp `19.8.16+`, a purchased-credit row is shown when the `credits` payload is present:

- Available balance and unit
- Unlimited-credit state
- Credit funding source
- Spend-cap and overage-limit warnings when reached

Older omp builds do not emit `credits`; the row is hidden automatically.

## Tokens, spend and cache

Usage aggregates prompt/completion tokens, cache reads/writes, cost, tool calls and per-model breakdowns. The composer's bottom line shows the session's total tokens, cache-hit percentage, cost, tool-call count and context usage ring.

### Context usage ring

The ring reports `contextUsage` from omp: the current context-window occupancy, including the system prompt and tool definitions. That means a brand-new session can show about **1%** while the token counters are still zero — the initial instructions already occupy part of the window. Hover the ring to see the exact used / total tokens.

### Cache-read missing

On omp `19.8.16+`, `Usage.cacheReadMissing` marks responses whose cache-read counters are unknown rather than truly zero. Nyx treats those as unknown and omits the cache badge instead of displaying `0%`.

## Related pages

- [Models & providers](/guide/models)
- [Chat & composer](/guide/chat)
- [omp compatibility](/reference/omp-compatibility)
