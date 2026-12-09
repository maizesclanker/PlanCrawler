## 2026-12-09 — Configurable recovery preferences

- User confirmed Debian desktop access is available again and can run a quick manual test while implementation continues.
- Verified all workflows on latest pre-change main commit ababd05e5e112388bb7be55c5df0eaf2eb63b5c1: Rust CI 48199316051, Windows package 48199316079, Debian package 48199315976; all completed successfully.
- Implemented configurable recovery preferences: autosave enabled/disabled, quiet-period interval choices of 2/5/10/30/60 seconds, separate atomically persisted recovery-settings.json, validation and safe defaults, snapshot count and recovery folder diagnostics.
- Existing behavior remains the default (enabled, 2 seconds); disabling autosave does not remove existing recovery snapshots or suppress startup restore/discard.
- Added core tests for missing-file defaults, settings round-trip, invalid interval rejection, and preserving existing settings on invalid writes.
- Updated project context docs. Await CI results for this feature commit before claiming test/build success.