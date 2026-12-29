---
title: omp compatibility
description: How Nyx detects the installed omp version and adapts its settings and features.
---

# omp compatibility

Nyx is built for [oh-my-pi](https://github.com/can1357/oh-my-pi) and verified against omp `19.8.14–19.8.16`. It does not assume one fixed release: it reads the installed binary and adapts the visible feature set.

## Detection

1. `omp --version` supplies the semantic version (for example `omp/19.8.16`).
2. `omp config list --json` supplies the authoritative set of configuration keys for that build.
3. When the config list cannot be read, Nyx treats the schema as unknown and does not hide config-gated features.

Switching the omp executable in **Settings → General** clears cached config values, defaults and schema, then reloads from the new binary so stale keys cannot leak between versions.

## Config keys are schema-driven

The **omp settings** tab and config-gated controls follow `omp config list --json` rather than a hardcoded list. If a key is not present in the installed omp build, it is not shown. This is why new keys such as `btw.ternActions` and `compaction.snapcompactReminder` appear only on omp builds that expose them.

## Version-gated features

Only features that cannot be inferred from config keys use explicit version checks:

| omp version | Capability in Nyx |
| --- | --- |
| `19.8.14` | Baseline verified build. Image and audio input are available in the model catalog/custom provider editor; the Gemini-style video modality and purchased-credit UI are hidden. |
| `19.8.15+` | Video input modality for models; **Video input** toggle in the custom-provider editor; audio/video files can be read through `@` mentions; custom-provider YAML can emit `input: [text, image, audio, video]`. |
| `19.8.16+` | Purchased credits in the Usage page (`UsageReport.credits`); approval audit source (`by: "extension"`); `Usage.cacheReadMissing` handling. |

Version-gated UI is hidden when the installed omp build is older than the gate. For example, on omp `19.8.14` Nyx omits the **Video input** toggle and does not write `video` to `models.yml`.

## Behaviour of new payload fields

API payloads remain data-driven:

- `credits` is rendered only when the Usage report contains it.
- `cacheReadMissing` changes cache-rate handling only when supplied; otherwise Nyx keeps the previous calculation.
- An approval without `by` is labelled **Approved** / **Denied** without an extension suffix.

## Version support policy

- `19.8.14–19.8.16` are the verified releases.
- Older builds should still launch when their RPC protocol is compatible, but version-gated capabilities stay hidden.
- If a future omp release changes RPC frames or config schema, the UI adapts config keys dynamically; RPC changes may require a Nyx update.

## Related pages

- [Models & providers](/guide/models)
- [Usage & costs](/guide/usage)
- [Troubleshooting](/reference/troubleshooting)
