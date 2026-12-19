# Project backlog and next steps

## Latest implementation — Excel estimate workbook (2026-12-18)

- Added native .xlsx export to the File menu with Estimate Summary, per-measurement drawing/page detail, Assembly Component Detail, and consolidated Materials Summary sheets. Existing CSV export remains unchanged.
- Workbook quantities come from the core project schedule and assembly evaluator; per-measurement quantities use the core geometry calculator. Metric/Imperial display follows Preferences. Unscaled geometry is explicitly flagged and never assigned a guessed quantity.
- Rust CI on workbook source 33cf935cf0c6e02ac301fd57640911addf95dfc8 [run 50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) passed formatting, workspace tests, and Clippy. A latest-main Windows x64 package run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) is underway; manual Excel verification is not yet complete.

## Verified milestone — SI-backed assembly unit conversion (2026-12-18)

- Added recognized metric/US customary and construction unit conversions, mass/density/count dimensions, and legacy-compatible conversion settings.
- Rust CI passed formatting, all workspace tests, and Clippy on source f60c90eac64f728455f6ccb6084c8f79c383c377 [run 50404090729](https://github.com/maizesclanker/PlanCrawler/actions/runs/50404090729).
- Windows package/manual regression for unit conversion remains part of the next hands-on verification gate.

## Latest implementation — dimensional formula validation (2026-12-18)

- Added formula checks for recognized length, area, volume, mass, count, and dimensionless units. Addition/subtraction require compatible dimensions; multiplication/division propagate exponents.
- New and built-in assemblies enable validation by default; older definitions remain compatible until the user enables it.
- The visual editor includes separate controls for dimensional validation and unit conversion.

## Latest implementation — editable keyboard shortcuts (2026-12-18)

- Added Preferences keyboard-shortcut editing, per-user persistence, clear/reassign/reset actions, and optional Dimension binding. Escape cancels the active command and switches to Pan/Selection by default.
- Rust CI passed on f9a531c (105 tests, formatting and Clippy).

This is a prioritized working list. The canonical roadmap remains [docs/ROADMAP.md](../docs/ROADMAP.md); update both when priorities or status change.

## Active priorities — 2026-12-18

1. **Finish workbook verification.** Confirm Clippy on the exact source, produce a Windows test package, and inspect the workbook in Excel/LibreOffice. Reconcile against the takeoff panel and CSV using calibrated, unscaled, assembly, waste, and Metric/Imperial examples.
2. **Reusable assembly library.** Add import/export for project-independent templates while preserving project-local copies, per-item overrides, and unit definitions.
3. **Expand construction assemblies.** Add curb/footing variants, granular excavation/backfill factors, erosion-control and traffic-control bid items, and other validated civil/site presets.
4. **Estimate refinement.** Add detailed CSV controls, optional unit-cost/extended-cost columns, estimate grouping, and export selection without introducing a second quantity calculation path.
5. **Extend unit semantics.** Add custom unit definitions and more derived estimating units, plus precision/rounding tests.
6. **Precision and scale.** Numeric length/angle entry, offsets, analytic arcs if needed, and multiple named calibration zones.
7. **Plan review/AI/release.** Annotation layers, revision comparison, OCR/symbol assist, human-approved AI proposals, large-plan profiling, accessibility, privacy, installers, and release hardening.

## Active priorities — 2026-12-17

1. **CI and manual Windows validation (highest priority).** Confirm the assembly-editor source commit builds and passes Rust CI, then exercise W start/finish, arcs, OSNAP, editor CRUD/formulas, existing presets, CSV, and save/reopen on a representative plan.
2. **Extend formula confidence.** Initial dimension checks now cover recognized length, area, volume, count, and dimensionless labels. Add mass-based dimensions, explicit unit conversions, and a supported custom-unit definition model; continue testing against estimating workflows.
3. **Reusable template exchange.** Add import/export or a shared project-independent library while keeping each project's copied definitions independently editable.
4. **Expand construction assemblies.** Add footing/curb variants and relevant site items including erosion control and traffic control; keep formula evaluation deterministic, SI-based, and tested.
5. **Bid-ready exports.** Add per-measurement CSV and Excel summary/detail sheets with drawing/page references, units, waste-adjusted totals, and uncalibrated warnings.
6. **Precision and scale.** Validate sampled arc measurement error; add analytic arcs if warranted, numeric length/angle entry, dimension-aware constraints, and multiple named calibration zones.
7. **Plan review/AI/release.** Annotation layers, revision comparison, OCR/symbol assist, human-approved AI proposals, local provider option, large-plan profiling, accessibility and privacy review.

## Latest source changes — 2026-12-17

- W command and regression tests: `8c464c4`.
- Core assembly/formula engine and first presets: `672f13e`.
- Project persistence, per-item assembly parameters, and component schedule: `0431d6a`.
- Assembly compatibility, schedule and backward-compatible project tests: `cf9f38a`.
- Desktop assembly selection, parameter editing, preview and CSV export: `c16fa44`.
- Assembly editor implementation: `c2459054f49a09aa97de96dcfe6ae87bc4cd89ee`.
- Component reorder boundary correction: `d28b3c70bb9b7a338b44b956467436707ccf8185`.
- Rustfmt correction: `630bce961d34e686a5b7e5e74b17768179235121`.
- Live formula preview and Clippy corrections: `364e8670f2836869331f5ac03a4673dfedece874` and `8c780cca33da581b5bc0ecb6dc930f383efda5d9`.
- Latest Rust, Debian, and Windows CI runs for `8c780cc` are 50195264071, 50195264045, and 50195263986. The prior verified baseline remains 96 passing workspace tests and successful Windows/Debian packaging on `90b1a18`; the `630bce9` pass on formatting/tests did not pass Clippy.
- The editor provides project-level CRUD, parameter defaults/bounds, component add/edit/remove/reordering, waste settings, recursive formula editing, an interactive sample-quantity preview, and apply-time validation. Dimensional analysis and shared template exchange remain open.

## Immediate follow-up / verification

- [x] Verify source commit `037a2d08a6292901433633897e89176da7131786`: Rust formatting, 84 workspace tests (4 AI, 35 core, 45 desktop), and Clippy passed. [Rust CI 50164293509](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293509).
- [x] Verify Windows x64 package on the same commit; artifact `PlanCrawler-Windows-x64-v0.1.0` uploaded. [Windows run 50164293521](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293521).
- [x] Verify Debian 13 x86_64 package on the same commit; artifact `PlanCrawler-Debian13-x86_64-v0.1.0` uploaded. [Debian run 50164293501](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293501).
- [ ] **Manual Windows validation:** Test the arc-only preview and committed shape for linear, Area/Volume, and Perimeter geometry; no straight midpoint construction legs should appear.
- [ ] **Manual Windows validation:** Test clockwise/counterclockwise arcs, near-collinear points, very short segments, cancel/reset, and multiple arc segments in one path.
- [ ] **Manual Windows validation:** Exercise END, MID, INT, NEA, CEN, QUAD independently and together; confirm snap markers match committed cursor locations, including at different zoom levels.
- [ ] **Manual Windows validation:** Inspect PDF fidelity and performance on representative dense plan sheets (hatches, small text, rotated/cropped pages, embedded images, transparency); verify page transitions and calibration/overlay alignment.
- [ ] **Manual Windows validation:** Save/reopen a project containing linear, arc, area, perimeter, and markup geometry; compare displayed quantities and object styles.
- [ ] **Manual Windows validation:** Recheck outstanding Preferences/View interactions (cursor types, crosshair color/weight, toolbar visibility) when exercising the package.
- [ ] Record the app version, Windows version, sample PDF characteristics, and exact repro steps for any failure. Do not commit confidential plan PDFs to the repository.

## Next implementation work (not blocked by desktop access)

1. **Reusable takeoff assemblies/formulas:** Start with site/concrete assemblies (slab, sidewalk, curb/gutter, aggregate base, excavation/backfill). Keep formula evaluation deterministic in `plancrawler-core`, with explicit units, validated dimensions/depths, waste, and tests.
2. **Bid-ready export:** Add detailed measurement CSV, then Excel summary/detail sheets containing drawing/page references, units, waste-adjusted totals, and uncalibrated-item warnings.
3. **Geometry precision:** Measure the error introduced by sampled circular arcs. If the error is material, add an analytic arc model and persistence support; then add numeric length/angle entry and dimension-aware constraints.
4. **Scale regions:** Add multiple named calibrations per page and define how measurements crossing zone boundaries are handled.
5. **Snap/render refinement:** Based on field reports, extend to image bounds and improve exact arc/circle intersection handling. Avoid broadening the snap index before measuring real-plan impact.
6. **Plan review and AI:** Annotation layers, revision comparison, text/legend extraction, and a human-reviewed AI proposal/approval UI.

## Maintenance cleanup
- [ ] Remove the unused workspace `tokio` dependency and unused `authors` workspace field, or wire them into package manifests if they are intended to be used; CI currently reports these as non-fatal Cargo warnings.
- [ ] Update GitHub Actions dependencies before the hosted runner's Node.js 20 compatibility window closes; current workflows passed but emitted a Node.js 20 deprecation notice.

## Longer-term work

See the active priorities above and [the roadmap](../docs/ROADMAP.md) for the ordered feature sequence. The implemented portable project bundle/relink workflow is complete at the core feature level; optional asset digests and richer conflict/migration handling remain follow-up hardening.

## Quality and release readiness
- [ ] Native OS-level floating-panel test on Linux and Windows; current headless tests do not fully validate window-manager behavior.
- [ ] Large multi-page plan-set performance and memory testing, including rapid pan/zoom responsiveness on dense vector sheets.
- [ ] Accessibility and keyboard-first workflow review.
- [ ] Security/privacy review of AI provider configuration and project file handling.
- [ ] Signed installers / native distribution formats and release process for 1.0.

- [x] Resolve repository-wide `cargo fmt --all --check` failures in `app.rs`, `bundle.rs`, `model.rs`, and `storage.rs` with canonical `cargo fmt --all`; committed as `70fcee289079d510200475ee4c5bf1766ad4a910`.
- [x] Fix the desktop test compile failure by declaring `tempfile.workspace = true` under desktop dev-dependencies (`a0c480c2434546cf8f1429db7603bc74d9e8e263`).
- [x] Fix bundle export's missing-source error classification: check source existence before calling `symlink_metadata`, so a missing PDF returns `BundleError::MissingSource` (`1246c574d92324a2480b17c9380776c99f2f3c9c`).
- [x] Fix the Clippy `collapsible_if` in `Project::validate`'s optional page-scale validation. Final Rust CI on `dba43a33352aa8bffed4188ac273eedeec7dc604` passed formatting, all 59 workspace tests (4 AI, 33 core, 22 desktop), and Clippy.

- [x] Correct the `rustfmt` differences in the new `pdf_vector.rs` identified by Rust CI run `48410126996`; rerun format, tests, and Clippy before extending renderer code.


## PDF renderer progress

- [x] Keep the outgoing page visible until the incoming page's visible vector tiles render; add a two-entry recently viewed page cache, preserve per-page zoom/pan, trim inactive GPU textures, and cancel queued work on inactive page workers. Source commit `18f3206`; Rust CI, Windows x64 packaging, and Debian 13 packaging passed. Manual Windows validation still required.
- [ ] Manually verify page switching on Windows, including first-time loads, rapid back-and-forth navigation, switching away from a zoomed page, and memory stability on a large multi-page PDF.

- [x] Integrate the vector-backed zpdf / SVG page pipeline and viewport-only resvg display cache (CI pending on integration commit).
- [ ] Validate the vector-backed canvas against the user's real Windows plan set at 100%, 200%, and 400% zoom; compare dense linework, text, hatches, images, rotation, crop, and transparency against PDFium reference output.
- [x] Move viewport SVG rasterization off the egui frame loop into a dedicated worker with request coalescing and stale-result rejection.
- [x] Replace full-viewport rasterization with bounded 512 px vector viewport tiles and CPU/GPU LRU caches.
- [ ] Validate tile seams, cache reuse, edge clipping, and memory bounds on Windows, including 4K viewport coverage. CI/package builds passed on `1952c9362020096007860eaeb03bc284777c61c9`; manual runtime validation is still pending.

- [x] Capture an owned, ordered PDFium page-object inventory (path/text/image/shading/XObject form/unsupported) alongside the existing reference render; commit pending CI.
- [x] Separate stable logical page coordinates from bitmap render dimensions; add regression coverage so changing render resolution cannot change takeoff/calibration mapping. Implemented on `fcbf829` / formatting correction `af32628`; CI verification follow-up in progress.
- [x] Replace the fixed 1,600 x 2,200 page preview with a retained SVG vector scene and viewport-sized output rendered at current device-pixel scale; keep logical page extent stable (integration CI pending).
- [x] Bound active canvas rendering to the visible viewport rather than allocating a full-sheet high-zoom bitmap.
- [ ] Build snap candidates from the same interpreted display list/SVG scene: endpoints, segments, cubic curves, glyph outlines, and image bounds; record unsupported/approximated content.
- [ ] Validate high-zoom sharpness, crop/rotation, tile seams, memory bounds, and unchanged takeoff alignment.


## PDFium stability

- [ ] User-reported Windows Import PDF crash after the background-render change: remove the second worker-owned Pdfium binding (mitigation committed; awaiting CI and user runtime confirmation).
- [ ] Reintroduce asynchronous zoom rendering only with one PDFium owner servicing import, thumbnail, initial render, and zoom-render requests. Do not initialize multiple independent Pdfium bindings in one process.
- [ ] Re-run Windows Import PDF, multi-page import, page switching, thumbnails, and zoom-resolution regression tests.


## PDF import stability — active investigation

- [ ] Reproduce the user's Windows hang/crash with the same PDF and inspect %TEMP%\\PlanCrawler-pdf-import.log to identify the last completed PDFium operation.
- [ ] Confirm that lazy page metadata and stage diagnostics eliminate the eager all-page scan; do not claim the import crash fixed until a Windows runtime test succeeds.
- [ ] If the last marker is document open or page-count access, isolate PDFium load/page-tree behavior with a minimal PDFium-only harness and inspect PDFium version/runtime compatibility. If the last marker is render, isolate first-page rendering and bitmap conversion separately.
- [ ] Keep a single PDFium owner. Any future asynchronous architecture must route import, metadata, thumbnails, initial rendering, and zoom rendering through that one owner rather than creating independent PDFium bindings.


- [ ] Investigate the repeated Windows PDF import crash using the supplied log: the final checkpoint in both attempts is successful page-count retrieval (58 pages) for a 45,491,858-byte file. Current leading hypothesis is native PDFium document close/drop; verify using explicit before/after drop markers in commit `a97ce97`.
- [ ] If the next log records document close and drawing insertion but crashes at thumbnail request or render lock, isolate thumbnail/page rendering separately. If it stops at document close, reproduce PDFium close on the supplied document in a minimal harness and inspect PDFium runtime/version compatibility.

- [ ] Verify the Windows PDF import crash after pinning `pdfium-render` to exact version `=0.9.6` and the bundled PDFium runtime to release 8125. User's latest log stops during `PdfDocument` drop; retest the same 58-page PDF with the newly packaged runtime before considering the issue resolved.

- [ ] Windows verification of the zoom crash mitigation: test repeated zoom-in and zoom-out on the same PDF. Current code intentionally scales the fixed 1,600-pixel texture and does not call PDFium during zoom; high-zoom sharpness is temporarily reduced.


- [ ] Reintroduce high-resolution zoom rendering only through one long-lived PDFium owner that services all native commands, preferably using bounded visible-area tiles. No PDFium call may run from the egui frame or a second independently initialized binding. Require stress tests for zoom in/out, rapid wheel gestures, page changes, and memory bounds before enabling.


## Visible-only vector tile scheduling — 2026-12-15

- [x] Replace queued tile work with the latest complete visible viewport request; discard obsolete pending zoom/pan jobs.
- [x] Send an empty viewport request to cancel queued work when the page moves entirely outside the viewport.
- [x] Prioritize tiles nearest the viewport center so the main viewing area becomes sharp first.
- [x] Use quarter-octave scale buckets to reduce repeated rasterization during small zoom movements; keep existing/fallback textures scaled until replacement tiles arrive.
- [ ] Profile dense real-world plan sheets to determine whether per-tile resvg rendering traversals dominate CPU time.
- [ ] If profiling supports it, add an SVG/display-list bounding-box index and cull off-tile nodes before rasterization, preserving paint order, clipping, masks, forms, and transparency.
- [ ] Verify pan/zoom responsiveness, tile seams, edge clipping, and memory use on Windows after the 2026-12-15 changes.


## PDF page-space spatial culling — 2026-12-15

- [x] Build a 256-unit page-space uniform-grid index once per interpreted SVG page on the background tile worker.
- [x] Query each visible tile for intersecting SVG nodes using conservative layer/stroke bounds.
- [x] Preserve paint order by sorting candidate node IDs in their original depth-first document order.
- [x] Descend through transform-only groups, while preserving groups with opacity, clipping, masks, filters, isolation, and non-normal blend modes as atomic render units.
- [x] Keep unknown-bound and very large nodes in a conservative overflow path rather than incorrectly culling them.
- [x] Add byte-for-byte indexed-vs-full-scene tile render tests with transformed, clipped, and opacity groups; add a spatial-query candidate reduction test.
- [x] Rust formatting, workspace tests, and Clippy passed on `051646707d8b6a305d569ab7880e24bbe88ede6f`.
- [x] Debian 13 package passed on `051646707d8b6a305d569ab7880e24bbe88ede6f`.
- [ ] Windows x64 package/runtime test and manual validation on dense civil/site plan sheets.
- [ ] Profile candidate counts and tile render times on a representative real plan PDF; tune grid cell size only from measured results.
- [x] Build the initial PDF path geometry snap index from the retained page-space SVG scene.
- [ ] Extend snapping to embedded image bounds and exporter content not represented by SVG paths, then tune arc/circle detection using real plan sheets.

## PDF snap validation — 2026-12-15

- Initial vector path snapping and full-width bottom AutoCAD-style controls are implemented on `bcab51c`. Rust quality (82 tests, formatting, Clippy) and Debian packaging passed; Windows packaging remains pending.
- Manual validation remains required for snap accuracy and responsiveness on dense real plan sheets. Text glyphs emitted as SVG paths are supported; embedded image bounds/content are not yet indexed.
