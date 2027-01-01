# Contributing to Nyx

Nyx welcomes contributions from human developers and from AI agents working on their behalf. This document defines the collaboration workflow, branch naming, validation expectations, and the required pull request format. Everyone contributing to this repository must follow it.

If you are using an AI agent to contribute, read [AGENTS.md](AGENTS.md) as well. AI agents must read both documents before editing the repository or opening a pull request.

## Before you start

- Search existing issues and pull requests before starting work.
- For large changes — a new page, a new RPC flow, a storage/schema change, or a broad refactor — open an issue first so the approach can be agreed on.
- Keep one pull request focused on one logical feature or fix. Split unrelated cleanup into separate pull requests.
- Do not push directly to `main` in the upstream repository. All changes land through pull requests.

## Fork and branch workflow

1. Fork [Vincent-the-gamer/Nyx](https://github.com/Vincent-the-gamer/Nyx) on GitHub.
2. Clone your fork and add the upstream repository:

   ```bash
   git clone https://github.com/<your-username>/Nyx.git
   cd Nyx
   git remote add upstream https://github.com/Vincent-the-gamer/Nyx.git
   git fetch upstream
   ```

3. Create a branch from the latest `upstream/main`:

   ```bash
   git switch -c <type>/<slug> upstream/main
   ```

4. Make your change and run the relevant checks listed below.
5. Push the branch to your fork and open a pull request against `Vincent-the-gamer/Nyx:main`.

Keep your fork's `main` in sync when needed:

```bash
git fetch upstream
git switch main
git merge --ff-only upstream/main
git push origin main
```

If `upstream/main` advances while your branch is open, fetch it and merge it into your branch, or rebase only when the maintainer asks for it. Avoid force-pushing branches that have already been reviewed unless a maintainer requests a rewrite.

## Branch naming

Branch names use `<type>/<slug>`:

| Type | Use for | Example |
| --- | --- | --- |
| `feat` | New user-visible feature or behavior | `feat/global-session-search` |
| `fix` | Bug fix or regression fix | `fix/session-title-chip` |
| `docs` | Documentation-only change | `docs/contributing-guide` |
| `refactor` | Internal restructuring with no intended behavior change | `refactor/chat-state-reducer` |
| `perf` | Performance improvement | `perf/session-scan` |
| `test` | Test-only improvement | `test/update-installer` |
| `chore` | Maintenance, dependencies, build tooling | `chore/update-vitepress` |

Rules:

- Use a short, descriptive lowercase ASCII slug in kebab-case.
- Name the branch after the change, not after a ticket number alone.
- Do not use generic names such as `main`, `dev`, `patch-1`, `updates`, or `my-branch`.
- One branch carries one logical change. Do not bundle an unrelated fix, formatting pass, or documentation rewrite into the same branch.
- AI agents use the same naming convention as human contributors.

## Commit messages

Use Conventional Commits:

```text
type(scope): imperative summary
```

Examples:

```text
feat(sessions): show new sessions before the first reply
fix(overlays): close modal when clicking outside
docs: add contributing guide
```

Types are `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, and `chore`. The scope is optional.

- Use the imperative mood and a concise summary.
- Explain why the change is needed and which checks were run in the body when the summary is not enough.
- Stage explicit paths rather than `git add -A` or `git add .`, so unrelated work is not swept into the commit.
- Never commit secrets, credentials, generated build output, `node_modules`, `docs/.vitepress/dist`, or files from `.tmp/`.
- Do not mix unrelated formatting or dependency churn into a feature or fix.

## Validation

Run the checks for the areas you changed. A pull request is not ready for review until the applicable checks pass, or the pull request explains why a check could not run on your machine.

### Rust application

```bash
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

### Documentation site

The VitePress site uses Bun:

```bash
cd docs
bun install --frozen-lockfile
bun run build
```

### UI changes

Run Nyx locally and check the affected screens at a normal window size and, when relevant, a narrow window size.

```bash
cargo run --release --locked
```

For visual changes, include before/after screenshots in the pull request. Keep tests and fixtures isolated, deterministic, and safe for the full test suite.

When a change touches omp integration, check both the installed omp version used for development and any older version the change is meant to keep supporting. Nyx must continue to hide unsupported settings and features instead of exposing them to an incompatible omp version.

## Pull request format

Open pull requests against `Vincent-the-gamer/Nyx:main`. Keep the pull request small enough to review in one sitting. Mark it as a draft until the implementation and validation are complete.

### Title

Use the same conventional format as commits:

```text
type(scope): imperative summary
```

Examples:

```text
feat(sessions): show new sessions immediately
fix(overlays): wrap long dialog options
docs: add contributor workflow
```

### Description

Every pull request must use this template. Replace the placeholders and keep the section headings. Write `N/A` for a section that does not apply.

```markdown
## Summary

What changed and why. Keep this to a few direct sentences.

## Changes

- List the concrete files or areas changed.
- Call out user-visible behavior changes.
- Note compatibility or migration impact.

## Related issue

Closes #123 (or `N/A`).

## Validation

- `cargo build --locked` — passed
- `cargo test --locked` — 79 passed
- `cargo clippy --locked --all-targets -- -D warnings` — passed
- `cd docs && bun install --frozen-lockfile && bun run build` — passed (if docs changed)
- Manual UI check — describe what was checked (if applicable)

## Screenshots

Attach before/after screenshots or recordings for visual changes. Write `N/A` if not applicable.

## Risks and rollback

Describe platform, omp-version, data, or update risks. Explain how the change can be reverted or rolled back. Write `Low risk; revert the commit` if there is nothing special to call out.

## Follow-up

List only work that is intentionally left for a separate pull request. Write `None` if the change is complete.
```

### Pull request checklist

Before submitting, confirm:

- [ ] The branch starts from an up-to-date `upstream/main`.
- [ ] The branch name follows the `<type>/<slug>` convention.
- [ ] The pull request contains one logical change and no unrelated files.
- [ ] Rust checks pass when application code changed.
- [ ] Documentation checks pass when the VitePress site changed.
- [ ] UI changes were checked in the running application and screenshots are attached.
- [ ] User-visible strings, translations, and documentation were updated where needed.
- [ ] No secrets, generated output, `.tmp/` artifacts, or unrelated formatting changes are included.
- [ ] For AI-assisted work, the agent read `CONTRIBUTING.md` and `AGENTS.md` and reports the exact validation it ran.

## AI agent contributions

When a user asks an AI agent to implement, fix, or contribute something to Nyx, the agent must:

1. Read `CONTRIBUTING.md` and `AGENTS.md` before changing files.
2. Fork/branch according to the workflow above; never commit or push directly to the upstream `main` branch.
3. Keep the change scoped to the requested feature or fix and preserve existing behavior outside it.
4. Run the relevant validation commands from this document and report their exact results, including any check that could not run.
5. Fill in the pull request title and description using the required format in this document.
6. Never merge, self-approve, or enable auto-merge on its own pull request.
7. If network access or credentials prevent pushing or opening the pull request, leave the local branch and commits intact and give the user the exact push and PR-creation commands in its final message.

## Review and merge

Maintainers review the pull request and own the merge decision. Contributors should respond to review comments with follow-up commits or a clear explanation. Do not merge your own pull request, and do not mark a draft ready on someone else's behalf.

By contributing, you agree that your contribution is licensed under the repository's [MIT License](LICENSE).
