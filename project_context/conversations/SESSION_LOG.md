## 2026-12-08 — Bundle, formatting, tests, and Clippy verified

- Fixed the bundle exporter to check for a missing source PDF before attempting symlink metadata inspection. Missing files now return the documented `BundleError::MissingSource` and failed exports clean up partial bundle directories.
- Added the desktop crate's missing `tempfile.workspace = true` dev-dependency so its unit-test targets compile.
- Applied canonical rustfmt output to `app.rs`, `bundle.rs`, `model.rs`, and `storage.rs` in commit `70fcee289079d510200475ee4c5bf1766ad4a910`; removed the temporary formatter workflow in the subsequent docs cleanup.
- Fixed Clippy's `collapsible_if` finding in project page-scale validation in `dba43a33352aa8bffed4188ac273eedeec7dc604`.
- Final Rust CI run `48198772935` passed formatting, tests, and Clippy. Exact test results: 4 AI + 33 core + 22 desktop = 59 passed, 0 failed.
- Debian package workflow `48198772832` succeeded on the same source commit.
- Windows package workflow `48198772981` was still in progress at the time of this log update; its outcome will be recorded once complete.
- No Debian desktop manual testing was attempted because the user still does not have access to that machine. No local assistant-side build is claimed.

## 2026-12-08 — Clippy follow-up from project validation

- On commit `1246c574d92324a2480b17c9380776c99f2f3c9c`, `cargo fmt --all --check` passed and the complete workspace test suite passed: 53 tests, 0 failures (4 AI, 33 core, 16 desktop).
- Clippy then failed on one `clippy::collapsible-if` warning in `Project::validate` around optional page-scale validation. The nested `if let Some(scale)` and scale-value condition are being combined using a Rust let-chain; behavior remains unchanged.
- No Clippy pass is claimed until the next run completes.

## 2026-12-08 — Bundle missing-source test failure and correction

- After adding the desktop `tempfile` dev-dependency, the workspace compiled and the test suite ran.
- On commit `a0c480c2434546cf8f1429db7603bc74d9e8e263`, 32 of 33 core tests passed. The failing test was `bundle::tests::export_rejects_missing_pdf_without_leaving_partial_bundle`.
- Root cause: export called `symlink_metadata` before checking whether the PDF existed. For a missing file, that returned `BundleError::Io(NotFound)` instead of the intended `BundleError::MissingSource`. The exporter now checks existence first, then rejects symlinks and verifies it is a regular file.
- Clippy did not run because the test step failed. No full-suite pass is claimed until CI reruns.

## 2026-12-08 — Desktop test dependency uncovered by CI

- The cleaned main commit `6f2d746cc2025974d62df179f4f31d32c30b4f72` passed `cargo fmt --all --check`.
- `cargo test --workspace --all-targets` then failed compiling desktop tests: `apps/plancrawler-desktop/src/app.rs` contains tests using `tempfile::tempdir()`, but the desktop crate did not declare `tempfile` as a dev-dependency. The root workspace already declares `tempfile`; the fix is to add `tempfile.workspace = true` under the desktop crate's `[dev-dependencies]`.
- Clippy was skipped because the test step failed. No unit-test or Clippy pass is claimed for this commit.

## 2026-12-08 — Rust formatting repair and CI restart

- Continued the portable project bundle milestone after the first Rust CI run failed at `cargo fmt --all --check`; tests and Clippy had not run on that commit.
- Added a temporary one-time GitHub Actions workflow on `main` to run the repository's pinned stable rustfmt and commit its exact formatting output. The formatter job completed successfully.
- Formatting-only commit: `70fcee289079d510200475ee4c5bf1766ad4a910` (`Apply rustfmt across workspace`). It reformatted `app.rs`, `bundle.rs`, `model.rs`, and `storage.rs`; no functional edits were intended.
- The temporary formatter workflow is being removed in the follow-up documentation commit. The standard Rust CI, Debian packaging, and Windows packaging workflows will then run against the cleaned main commit.
- No test or Clippy pass is claimed yet. Debian desktop manual testing remains deferred because the user does not currently have access to that machine.
- Authorship remains explicitly **100% clanker-coded**: application code and project documentation are authored by ChatGPT (the clanker), with requirements and product direction from the human owner.

# PlanCrawler session log

Append new entries at the top. Do not delete or rewrite older entries; add a correction entry if needed.

## 2026-12-08 — Project schema and integrity safeguards

- Added a centralized schema-version gate to project loading. Current v1 documents pass unchanged; unsupported older/future versions are rejected rather than guessed at or rewritten. Explicit transition functions will be added when a new schema is defined.
- Added project integrity validation for unique IDs, drawing page lists/indices, measurement and markup references, geometry-kind compatibility, finite geometry, valid scale/page dimensions, and style values.
- Both load and save validate project integrity. Save validation occurs before temporary-file creation/replacement, protecting existing `.plan` files from invalid in-memory state.
- Added tests for valid projects, orphan references, missing/unsupported schema versions, and preservation of an existing file when validation fails.
- Updated architecture, changelog, regression plan, backlog, and current-state handoff notes. CI results will be appended after verification.

## 2026-12-08 — Drawing source repair and portability

- User approved continuing with persistence hardening after the autosave/recovery milestone.
- Added project-relative PDF reference resolution when opening a project and restoring a recovery snapshot. If a relative PDF exists beside the project, the app uses its resolved path.
- Added missing-source status in the Drawings panel and a Relink PDF action. The replacement must open through PDFium and have exactly the stored page count; otherwise the project reference is not changed. This preserves page-indexed measurement and calibration mapping.
- Relinking updates the in-memory project and marks it modified; the user must explicitly save for the repaired reference to persist.
- Added regression checklist steps and updated architecture, changelog, backlog, and current-state handoff notes.
- Added automated desktop tests for successful relative-path resolution and preservation/reporting of unresolved paths.
- Implementation commit and CI results will be appended after push/verification.

## 2026-12-08 — Initial autosave and crash recovery implementation

- Implemented core recovery snapshots in `crates/plancrawler-core/src/recovery.rs`; snapshots are keyed by project UUID, stored separately from the `.plan` file, written through a synced temporary file and atomic replacement, and limited to the five newest recovery files.
- Integrated a 2-second quiet-period autosave into the desktop app. Storage uses the platform user state/application-data directory; unsaved projects are also eligible.
- Added startup Restore/Discard prompt. Restore loads the snapshot into memory and preserves the original `.plan` path as metadata; it never overwrites the saved project. A normal successful Save removes that project's recovery file.
- Added core tests for recovery round-trip, primary `.plan` preservation, corrupt and unsupported recovery/project files, failed writes, newest-first listing, and five-file retention.
- Implementation was committed to `main` across `4ad78351de870b2b54d8e871757bae5c7a52ce05`, `535b65790c91b78f06ac7b86b680a79198890405`, `de6f78d8e697b05ec93ac691673289581c477ce9`, `d778324d2faa2f1cc920e3c2319178d9701f9e03`, and final verified commit `960025ffc5bc2d7054e3397b263122559633b9d2`. Intermediate CI attempts caught formatting and a deprecated egui identifier; both were corrected before the final run.
- Final Rust CI run `48168425066` passed formatting, all tests, and Clippy. Test totals: 49 passed, 0 failed (4 AI, 25 core, 20 desktop).
- Final Debian package run `48168425021` and Windows package run `48168425080` both built and uploaded successfully.
- Desktop manual verification remains deferred because the user currently lacks access to the Debian machine; no user-side testing was requested.

## 2026-12-08 — Debian desktop testing deferred

- User asked to skip Debian desktop testing because they do not currently have access to that machine.
- Agreed not to block development or repeatedly request manual testing until access returns.
- The manual checklist remains in `docs/REGRESSION_TEST_PLAN.md`; its desktop-only items are deferred, not passed or failed.
- Verified all three workflows on documentation commit `ae053fb64dfd4b573602f288938e3ce4411cfd2e`: Rust CI, Debian packaging, and Windows packaging all succeeded.
- Next work can proceed with automated regression coverage and reliability features, beginning with safe autosave/recovery snapshots and persistence-failure tests. Any recovery system must never silently overwrite the primary `.plan` file.

## 2026-12-08 — CI verification and regression audit

- User approved proceeding with CI verification and regression testing.
- Confirmed `main` began this audit at `11b6b5ab3ee1dd4181daa18e04c3f804d51d66b1`; no source-code changes were made during the audit.
- Rust CI run `47591139471` passed formatting, all workspace tests, and Clippy. The log records 40 passing tests (4 AI, 16 core, 20 desktop); 0 failures.
- Debian package run `47591139531` passed all build/package/upload steps.
- Windows package run `47591139537` passed all build/package/upload steps.
- Reviewed source and test coverage. Existing automated coverage includes geometry/calibration/quantity math, persistence compatibility, arc midpoint tessellation, snap behavior, imperial conversions, canvas hit testing/editing, markup operations, CSV escaping, and headless panel interactions.
- Native runtime checks remain outstanding: actual preferences/menu interactions, View toolbar visibility, CW/CCW and degenerate arc behavior on drawings, PDFium runtime, and native floating-window behavior. These cannot be certified by headless CI; a repeatable manual checklist was added at `docs/REGRESSION_TEST_PLAN.md` for the user's Debian 13 desktop.
- CI reported two non-fatal manifest warnings (`tokio` unused; workspace `authors` field unused) and an Actions Node.js 20 deprecation notice. Added cleanup follow-ups to backlog.
- No build was run locally in the assistant environment; exact CI outcomes above are the verification evidence.

## 2026-12-05 — AI handoff archive created

- User requested a repository folder containing PlanCrawler conversations/chats and important context so another AI can take over.
- Created `project_context/` with current state, durable decisions, backlog, conversation index, and chronological summaries.
- Archive is based on available conversation summaries and current repository evidence; complete raw historical chat transcripts were not available in the assistant context. This limitation is explicitly documented.
- Repository head at archive creation: `7c0e45310cdfdf097f9c753856d5b565fb408755`.
- All three workflows on that commit passed: Rust CI, Debian Linux package, Windows package.
- Latest artifact names: `PlanCrawler-Debian13-x86_64-v0.1.0`, `PlanCrawler-Windows-x64-v0.1.0`.
- Going forward, append a dated summary for every meaningful PlanCrawler chat and keep the state/decision/backlog docs synchronized.


## 2026-12-08 — Portable project bundles and authorship declaration

- User instructed to continue with portable project bundles, keep all documentation updated as work proceeds, and clearly identify the project as **100% clanker-coded**.
- Added core bundle directory format: `.planbundle/` containing `project.plan`, `manifest.json`, and UUID-named PDF assets under `drawings/`.
- Export resolves absolute and project-relative source paths, copies each PDF, rewrites only the bundled project copy to relative paths, and preserves original project/PDF files.
- Import validates the bundle format/version, project schema and integrity, manifest-to-project drawing references, UUID-derived safe relative paths, symbolic-link exclusion, asset existence, and byte sizes. Existing destinations are not overwritten; partial copies are removed after failure.
- Added desktop File menu actions for bundle import/export. Export requires a saved project; import asks for the bundle folder and destination parent.
- Authored automated coverage for round-trip, missing source cleanup, existing destination preservation, and traversal rejection. These tests have not yet been executed; exact-commit GitHub Actions results will be recorded after push.
- Updated README, changelog, architecture, roadmap, regression test plan, current state, decisions, backlog, and this archive.
- No Debian manual testing was attempted because the user previously said that machine is unavailable. No assistant-side local build is claimed.
- Commit: `f50a55653b0f279fd25c5029d482f263ae699668` (main).
- CI: Debian build run `48192590146` succeeded; Windows build run `48192590092` succeeded; Rust CI run `48192590084` failed at `cargo fmt --all --check`, so test and Clippy steps were skipped.
- Previous schema commit `a61436bab70d1066037ac1246fe7b03ffd96325f`: Debian run `48186669735` and Windows run `48186669769` succeeded; Rust CI run `48186669571` also failed at formatting.
- Follow-up: format the flagged Rust files and rerun formatting, workspace tests, and Clippy. No test pass is claimed for the bundle code yet.
