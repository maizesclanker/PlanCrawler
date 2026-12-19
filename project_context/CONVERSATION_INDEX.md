# PlanCrawler conversation archive index

_Last curated: 2026-12-18_

This index covers PlanCrawler-related ChatGPT project conversations known to the current assistant context. It does not include unrelated PdfPuller or SiteCalc conversations.

## Available summaries

| Date | Conversation / topic | Summary file |
| 2026-12-18 | Multi-sheet Excel estimate workbook, drawing-linked measurement detail, component and materials summaries | [2026-12-18-excel-export.md](conversations/2026-12-18-excel-export.md) |
| 2026-12-18 | SI-backed assembly unit conversion, mass/density formulas, and legacy compatibility | [2026-12-18-unit-conversion.md](conversations/2026-12-18-unit-conversion.md) |
| 2026-12-18 | Dimension-aware takeoff assembly formulas, legacy compatibility, and regression coverage | [2026-12-18-dimensional-validation.md](conversations/2026-12-18-dimensional-validation.md) |
| 2026-12-11 | Create Rust Takeoff Software — vector-backed PDF renderer | See `SESSION_LOG.md`; SVG scene pipeline, viewport-only rendering, known fidelity limits, and pending Windows validation. |
|---|---|---|
| 2026-12-01 | Create Rust Takeoff Software — initial foundation | [2026-12-01-foundation.md](conversations/2026-12-01-foundation.md) |
| 2026-12-01 to 2026-12-02 | Create Rust Takeoff Software — drawing tools, editing, docking panels | [2026-12-01-02-ui-and-panels.md](conversations/2026-12-01-02-ui-and-panels.md) |
| 2026-12-02 to 2026-12-05 | Continued development, builds, scale/rendering, cursor preferences, arcs, toolbar and packaging | [2026-12-02-05-feature-work.md](conversations/2026-12-02-05-feature-work.md) |
| 2026-12-08 | CI verification, schema integrity, portable project bundles, formatting repair, and 100% clanker-coded authorship declaration | [SESSION_LOG.md](conversations/SESSION_LOG.md) |
| 2026-12-09 | Windows feedback: crosshair color picker dismissal and vector-native PDF rendering requirement | [SESSION_LOG.md](conversations/SESSION_LOG.md) |
| 2026-12-09 | Vector PDF renderer architecture and snap-ready page geometry | [SESSION_LOG.md](conversations/SESSION_LOG.md) |
| Ongoing | Append-only session notes | [SESSION_LOG.md](conversations/SESSION_LOG.md) |

- 2026-12-17 — Fixed arc preview rendering so only the curved segment is drawn and midpoint construction legs are hidden. See [2026-12-17 arc preview summary](conversations/2026-12-17-arc-preview.md) and `SESSION_LOG.md`.
- 2026-12-17 — Updated W to commit pending takeoff/markup actions and start a new drawing for the selected takeoff item when idle; added the first reusable civil/site assembly formula engine, templates, per-item overrides, component schedule, and CSV rows. See the latest `SESSION_LOG.md`, `docs/TAKEOFF_WORKFLOW.md`, and `docs/ROADMAP.md`.
- 2026-12-17 — Added the visual Takeoff Assembly Editor for project-owned definitions, parameters, components, recursive formulas, and live sample-quantity preview. See the latest `SESSION_LOG.md`, `docs/TAKEOFF_WORKFLOW.md`, and `docs/REGRESSION_TEST_PLAN.md`; CI and Windows field validation are tracked there.
- 2026-12-18 — Added File → Export estimate workbook (Excel), with Estimate Summary, per-measurement drawing/page detail, Assembly Component Detail, and consolidated Materials Summary. Rust CI passed formatting, workspace tests, and Clippy; latest-main Windows packaging run 50419375325 and manual Excel review are pending. See [the Excel export handoff](conversations/2026-12-18-excel-export.md), `docs/TAKEOFF_WORKFLOW.md`, and the regression plan.
- 2026-12-18 — Added SI-backed conversion for recognized metric/US customary and construction estimating units, plus mass/density formula dimensions. See [the 2026-12-18 unit-conversion summary](conversations/2026-12-18-unit-conversion.md) and the takeoff workflow.
- 2026-12-18 — Added dimension-aware validation for known assembly formula units, with a legacy-compatible opt-in flag and editor control. See [the 2026-12-18 dimensional-validation summary](conversations/2026-12-18-dimensional-validation.md), CURRENT_STATE.md, and the regression test plan.
- 2026-12-17 — Re-ranked the next PlanCrawler milestones after 84 passing tests and successful Windows/Debian packaging: real-plan Windows validation, civil/site takeoff assemblies, bid-ready exports, geometry precision, multi-zone calibration, then advanced review/AI work. See `docs/ROADMAP.md`, `project_context/BACKLOG.md`, and the latest `SESSION_LOG.md` entry.

## Archive completeness

The current ChatGPT context exposed prior-conversation summaries and selected user requirements, not full raw message-by-message transcripts. Therefore these files are the fullest accurate archive possible from the information currently available; they are not represented as verbatim transcripts. No complete transcript files have been fabricated.

If full transcripts become available from the user, preserve them separately (for example under `conversations/raw/`), sanitize credentials and confidential drawing/customer data, and add them to this index. Keep the curated summaries as the quick-start handoff.

## How to maintain this index

For each future PlanCrawler conversation:
- Add one row with date, topic, and linked summary.
- Add a dated entry to `SESSION_LOG.md`.
- Include user requirements, implementation details, commit SHA, tests, CI runs, artifacts, decisions, unresolved issues, and follow-ups.
- Update `CURRENT_STATE.md`, `DECISIONS.md`, and `BACKLOG.md` where applicable.
| 2026-12-09 | PDFium ordered page-object inventory extraction milestone | [SESSION_LOG.md](conversations/SESSION_LOG.md) |

- 2026-12-09 — Stable logical PDF page coordinates and separation from render bitmap dimensions are recorded in `SESSION_LOG.md` and `CURRENT_STATE.md`.

- 2026-12-09 — Renderer coordinate separation and render-cache consistency follow-up are tracked in `SESSION_LOG.md`, `CURRENT_STATE.md`, and `BACKLOG.md`.

- 2026-12-09 — PDFium render-cache assertion lint correction and zoom-aware renderer implementation phase recorded in `SESSION_LOG.md` and `CURRENT_STATE.md`.

- 2026-12-09 — Initial bounded zoom-aware PDFium re-rendering is implemented; verify CI and Windows alignment/sharpness before moving to tile rendering and snap geometry.

- 2026-12-09 — Zoom-aware PDFium rendering, final CI verification (`01903dd`), and pinned 0.9.6 clipped-render API research recorded in `SESSION_LOG.md` and `CURRENT_STATE.md`.

- 2026-12-09 — PDF renderer responsiveness follow-up: background render worker, 180 ms zoom debounce, stale-result rejection, RGBA conversion off the UI thread, removal of page-object inventory from the display path, and explicit process-wide PDFium call serialization. See latest session notes.

- 2026-12-09 — Windows PDF import hang/crash follow-up: eager page-dimension enumeration removed and staged PDFium diagnostics added; root cause still unconfirmed. See latest SESSION_LOG.md entry.

- 2026-12-09 — PDF import diagnostic implementation verified by CI on 34547256224ec5617ed2a22f6bdba52dfcc41a10: 71 tests, Clippy, Debian package, and Windows package passed; Windows runtime import test remains outstanding. See latest SESSION_LOG.md entry.

- 2026-12-10 — User-provided PDF import log analyzed: both runs stop after PDFium returns 58 pages; explicit document-close, model creation, thumbnail, and lock-wait checkpoints added in commit a97ce97; CI pending and Windows runtime diagnosis unresolved.

- 2026-12-10 — PDFium import failure localized to document destruction; Cargo dependency and Windows/Debian runtime pinned consistently to PDFium 8125. See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, and `DECISIONS.md`.

- 2026-12-10 — PDF imports successfully after PDFium runtime alignment; new crash occurs during zoom. Full-page zoom pixel budget reduced from 32 MP to 8 MP. See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, and `DECISIONS.md`.

- 2026-12-11 — Repeated Windows zoom crashes: removed synchronous zoom-triggered PDFium re-rendering and reverted to GPU scaling of the initial 1,600-pixel page texture. See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, `DECISIONS.md`, and `PDF_RENDERER_DESIGN.md`.


- 2026-12-11 — Vector viewport responsiveness follow-up: moved SVG rasterization off the egui UI thread, coalesced rapid pan/zoom requests, and discarded stale render results. See latest `SESSION_LOG.md` and `CURRENT_STATE.md`.


- 2026-12-11 — Vector renderer resource tuning: 80 ms navigation coalescing, 8 MP viewport budget, 6,144 px dimension ceiling, and 25 Hz pending-result polling. See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, and `PDF_RENDERER_DESIGN.md`.


- 2026-12-11 — Replaced full-viewport vector rendering with bounded vector tile caching (512 px tiles, scale buckets, 32 MiB CPU LRU, 12 off-screen GPU textures). See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, and `PDF_RENDERER_DESIGN.md`.


- 2026-12-11 — Vector viewport tile cache implementation verified: Rust formatting/tests/Clippy, Windows x64 package, and Debian 13 package all passed on source commit `1952c9362020096007860eaeb03bc284777c61c9`. Manual Windows performance and visual checks remain open.


- 2026-12-15 — Improved visible-only PDF tile scheduling: latest viewport replaces stale queued jobs, rendering prioritizes center tiles, and quarter-octave scale buckets reduce repeated rerasterization. See SESSION_LOG.md, CURRENT_STATE.md, and docs/PDF_RENDERER_DESIGN.md.


- 2026-12-15 — Implemented page-space SVG spatial culling for visible PDF tiles. The background worker builds a 256-unit uniform-grid index, queries intersecting nodes per tile, restores paint order, and keeps effect-heavy groups intact; byte-for-byte reference rendering tests pass. See `docs/PDF_RENDERER_DESIGN.md`, `CURRENT_STATE.md`, `BACKLOG.md`, and the latest `SESSION_LOG.md` entry.

- 2026-12-15 — Fixed PDF page-switch flashing by keeping the outgoing page as a tile preview until the incoming viewport is fully rendered; added a two-page inactive LRU and preserved preview zoom/pan. See latest `SESSION_LOG.md`, `CURRENT_STATE.md`, and `PDF_RENDERER_DESIGN.md`.

- 2026-12-15 — Implemented the initial vector PDF object-snap index and full-width AutoCAD-style bottom OSNAP bar (END/MID/INT/NEA/CEN/QUAD), with page-space indexing, zoom-independent screen-pixel tolerance, cursor snap markers, and background index construction. Rust CI (82 tests/format/Clippy) and Debian packaging passed; Windows packaging is pending. Source commit `bcab51c`; see renderer design, current state, backlog, and session log.


- 2026-12-17 — Resumed PlanCrawler development from `main`; confirmed Rust CI (96 tests), Windows x64 packaging, and Debian 13 packaging all passed for source `90b1a180c4d027da86f027d1d6fb43888e92add8`. Updated current state, backlog, and regression plan. Next implementation target is the visual takeoff assembly-definition editor after manual Windows field validation; see latest `SESSION_LOG.md`.
