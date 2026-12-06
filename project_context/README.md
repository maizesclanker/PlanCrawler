# PlanCrawler project context and AI handoff

This folder is the durable project memory for PlanCrawler. It is intended to let a new AI assistant or developer resume work without relying on the original ChatGPT session.

## Read first

1. [CURRENT_STATE.md](CURRENT_STATE.md) — verified repository state, architecture, working features, builds, and current known limitations.
2. [DECISIONS.md](DECISIONS.md) — durable product and engineering decisions that should not be casually reversed.
3. [BACKLOG.md](BACKLOG.md) — next work, deferred features, and open verification items.
4. [CONVERSATION_INDEX.md](CONVERSATION_INDEX.md) — project chat summaries and the limits of this archive.
5. [conversations/](conversations/) — chronological summaries of available PlanCrawler conversations.

Then read the repository's [README](../README.md), [architecture](../docs/ARCHITECTURE.md), [roadmap](../docs/ROADMAP.md), and [takeoff workflow](../docs/TAKEOFF_WORKFLOW.md).

## Rules for future contributors and AI agents

- Work on **main only**. Do not create branches or pull requests unless the user explicitly changes this instruction.
- Before editing, fetch the latest `main` head and inspect the relevant source and documentation. Do not assume a previous chat's commit is still current.
- After editing, fetch the branch head again and use a compare-and-swap/expected-SHA update when committing. Never overwrite a newer main commit.
- Verify changes against the latest commit. Prefer CI and platform package workflows; do not claim a build passed until the exact commit's workflow is successful.
- The user's development platform is Debian 13 x86_64. The user has reported that a Debian package works. This does not replace testing on other platforms.
- Keep user-facing documentation, this context folder, and the changelog aligned with behavior changes.
- On every meaningful PlanCrawler task, append a dated entry to `conversations/SESSION_LOG.md` (or create a dated conversation summary), and update `CURRENT_STATE.md`, `DECISIONS.md`, and `BACKLOG.md` when the facts in them change.
- Preserve prior session-log entries. Correct mistakes with a dated correction rather than silently erasing history.
- Record the commit SHA, tests/workflows and their outcomes, artifact names, known failures, and anything still unverified.
- Treat AI-generated takeoff as proposals only; human review and approval are required before project measurements are changed.
- Do not store credentials, API keys, tokens, passwords, or private customer drawing content in this folder.

## Archive scope

The available ChatGPT context contains project summaries and selected requirements, not a complete export of every message in the historical conversations. The files here preserve all PlanCrawler-related context that was available when this archive was created, including decisions and implementation history. They are **curated summaries, not verbatim transcripts**. If the user later provides a ChatGPT data export or full transcripts, add them under `conversations/raw/` only after checking for secrets and sensitive plan/customer data, and update the index.

## Updating this folder

At the end of a project session:
1. Write a dated summary of the user's request, implementation, decisions, and outcomes.
2. Record commits and exact verification state.
3. Update the current-state and backlog documents.
4. Link any relevant code/docs/workflow artifacts.
5. Commit the documentation on `main` with the code changes when practical; otherwise make a dedicated documentation commit on `main`.
