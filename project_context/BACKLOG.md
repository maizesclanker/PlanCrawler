# Project backlog and next steps

_Last reviewed: 2026-12-17 (post arc-preview CI verification)_

This is a prioritized working list. The canonical roadmap remains [docs/ROADMAP.md](../docs/ROADMAP.md); update both when priorities or status change.

## Active priorities — 2026-12-17

1. **Manual Windows validation (highest priority).** The user confirmed initial snapping works. Test the latest package on representative drawings: arc-only preview and committed arc, clockwise/counterclockwise arcs, linear/area/perimeter behavior, each OSNAP mode individually and together, Shift constraints, PDF fidelity at several zoom levels, dense hatches, rapid page switching, calibration/overlay alignment, and save/reopen.
2. **Construction takeoff assemblies and formulas.** Design editable reusable assemblies for slab, sidewalk, curb/gutter, aggregate base, excavation/backfill, and related civil/site work. Keep formula evaluation in `plancrawler-core`, with explicit units, input validation, waste, and fixture tests.
3. **Bid-ready exports.** CSV summary and per-measurement detail; then .xlsx bid summary/detail sheets with drawing/page references, quantities, units, waste, and uncalibrated warnings.
4. **Geometry/precision refinement.** Evaluate whether sampled circular arcs produce acceptable length/area/perimeter accuracy. If not, preserve analytic arc parameters in the domain model and persistence, then add numeric length/angle entry and dimension-aware constraints.
5. **Scale-region support.** Multiple named calibration zones per page and explicit scale carryover behavior.
6. **Plan-review/AI work.** Annotation layers and revision compare before a human-reviewed AI proposal workflow, OCR/legend extraction, and local provider support.

## Latest automated verification — 2026-12-17

- Source: `037a2d08a6292901433633897e89176da7131786`.
- Rust CI: formatting and Clippy passed; 84 tests passed (4 AI, 35 core, 45 desktop). [Workflow run 50164293509](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293509).
- Windows x64 packaging passed and uploaded `PlanCrawler-Windows-x64-v0.1.0`. [Workflow run 50164293521](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293521).
- Debian 13 x86_64 packaging passed and uploaded `PlanCrawler-Debian13-x86_64-v0.1.0`. [Workflow run 50164293501](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293501).
- Both package artifacts expire 2027-01-16. Packaging does not constitute manual visual/runtime verification.
- Added tests specifically for completed arcs without straight midpoint legs and for an unfinished midpoint that must not create a visible straight segment.

## Immediate follow-up / verification

- [x] Resolve Clippy's deprecated texture-resolution accessor and unnecessary casts in `4981f4b`; final Rust CI, Windows, and Debian workflows pass on `01903dd`.
- [x] Verify CI for the initial zoom-bucketed PDFium re-rendering implementation on `01903dd`: Rust formatting, 70 tests, and Clippy passed; Windows x64 and Debian 13 packages passed.
- [x] Verify background PDF rendering CI on `7a76f51b`: formatting, 71 tests, Clippy, Windows x64, and Debian 13 all passed.
- [ ] Manual Windows regression test for the background-render follow-up: zoom continuously, confirm UI remains responsive, then verify sharpness and overlay/calibration alignment after each render completes. Also pan/fit, switch pages during a render, and inspect portrait/landscape sheets. Download `PlanCrawler-Windows-x64-v0.1.0` from run `48438419458` (artifact expires 2027-01-09).

- [x] Verify the latest archive commit's Rust CI, Debian package, and Windows package workflows. All passed on `960025ffc5bc2d7054e3397b263122559633b9d2`; Rust CI reports 49 tests passed (4 AI, 25 core, 20 desktop), formatting and Clippy passed. See [CI run links and coverage](CURRENT_STATE.md#latest-ci-verification--recovery-milestone-2026-12-08) and the [manual regression plan](../docs/REGRESSION_TEST_PLAN.md).
- [ ] **Manual Windows validation:** Manually exercise the Arrow option and other cursor selections in Preferences; record results when supplied.
- [ ] **User can now test Debian 13:** Manually test crosshair color and line-weight controls at multiple zoom levels and verify visual contrast.
- [ ] **User can now test Debian 13:** Test A-key arc construction for clockwise/counterclockwise paths, area polygons, perimeter polygons, near-collinear points, and cancellation/reset paths.
- [ ] **Manual Windows validation with a sample drawing:** Confirm arc midpoint behavior on real drawings; inspect closure behavior for areas/perimeters.
- [ ] **Manual Windows validation:** Verify the arc-only preview on a real plan: no midpoint construction legs while the cursor is moving, and no straight legs after committing linear, area, or perimeter arcs.
- [ ] **User can now test Debian 13:** Test View toolbar visibility combinations and ensure hidden controls remain accessible through menus/keyboard shortcuts.
- [ ] **User can now test Debian 13:** Test imperial defaults for new projects, calibration distance entry, and all length/area/volume displays; confirm existing project compatibility.
- [ ] **User can now test Debian 13:** Run the packaged Debian 13 build on the target machine; CI packaging has passed, but local runtime verification remains unperformed.

## Next implementation work (not blocked by desktop access)
- [ ] **PDF display and vector snapping:** vector-backed SVG page scenes drive the canvas, and an initial page-space OSNAP index is implemented for endpoints, primitive midpoints, intersections, nearest curve points, circle/arc centers, and quadrant points. Next: validate rendering and snapping on real Windows construction plans; extend snapping to embedded image bounds and refine curve/circle approximations. Do not re-enable fixed-preview scaling or zoom-triggered PDFium page rendering.
- [x] Build the initial page-space vector snap index with endpoint, midpoint (including closing edges), intersection, nearest, circle/arc center, and quadrant modes; add a full-width AutoCAD-style bottom OSNAP bar and snap glyphs. Source commit `bcab51c`; superseded by the current validated arc-preview commit `037a2d0`.
- [ ] Validate every snap mode on the user's real Windows PDF at multiple zoom levels, including dense linework, arcs, circles, hatches, Shift angle constraints, and fast page switching.
- [ ] Extend snapping to embedded image bounds and any exporter content that is not represented by SVG paths; improve curve/circle fitting based on real-plan feedback.
- [x] Implement initial automatic project recovery snapshots, explicit startup restore/discard workflow, atomic writes, and five-snapshot retention. Recovery never silently overwrites the user's saved `.plan` file.
- [x] Add automated persistence tests for failed writes, corrupt project/recovery data, unsupported schema versions, and recovery restoration.
- [x] Resolve relative drawing-PDF paths against the project directory and add a validated Relink PDF workflow for missing sources.
- [x] Add configurable autosave intervals, user-visible recovery settings, and basic recovery diagnostics (enabled state, interval, snapshot count, storage path). Manual backup/export and richer diagnostics remain future work.
- [x] Add an explicit schema-version gate and validate project references, geometry, scale values, and appearance data before loading or saving.
- [ ] Add version-to-version migration functions when the schema next changes; no speculative rewrite of current v1 data.

## Maintenance cleanup
- [ ] Remove the unused workspace `tokio` dependency and unused `authors` workspace field, or wire them into package manifests if they are intended to be used; CI currently reports these as non-fatal Cargo warnings.
- [ ] Update GitHub Actions dependencies before the hosted runner's Node.js 20 compatibility window closes; current workflows passed but emitted a Node.js 20 deprecation notice.

## High-value product work (from roadmap)
1. Takeoff assemblies/formula libraries for concrete slabs, sidewalks, curb, footings, aggregate base, excavation, and related civil/site scopes.
2. Bid-ready Excel (.xlsx) and expanded CSV exports: summary and detailed per-measurement sheets, page/drawing references, units, waste-adjusted totals, and unscaled-item warnings.
3. Precision input and snapping, including dimension-aware constraints and numeric entry.
4. Multiple calibration zones per page, named scale regions, and scale carryover.
5. Drawing layers, annotation visibility, richer callouts/text/arrows/stamps and markup tools.
6. Revision overlay/comparison, bookmarks, hyperlinks, and sheet sets.
7. OCR, schedules/legend extraction, symbol detection and repeated-count assistance.
8. Desktop AI proposal review/edit/approval UI, image tiling, cross-sheet context, and local vision-model adapter.
9. Portability follow-ups: add optional SHA-256 asset digests, a user-selectable import folder name, richer conflict recovery, and bundle version migration policy. Core directory bundle export/import is implemented and Rust tests, Clippy, Debian packaging, and Windows packaging passed on `ababd05e5e112388bb7be55c5df0eaf2eb63b5c1`; manual desktop bundle checks remain pending.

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
