# Durable product and engineering decisions

_Last updated: 2026-12-18_

These are user-approved requirements or established architecture decisions. Change them only when the user asks or when a necessary technical constraint is explained and approved.

## Product and workflow
1. PlanCrawler is a Rust open-source construction drawing review and takeoff desktop app, aiming at a PlanSwift/Bluebeam class workflow.
2. The user wants direct implementation work, not a list of setup steps, when the request is sufficiently clear.
3. Use **main only**. Do not create feature branches or pull requests.
4. The user's primary target environment is Debian 13 x86_64; Windows packages are also required.
5. Preserve clear README, changelog, architecture, workflow, build, and AI handoff documentation.

## Measurement and geometry
6. Geometry and quantities must be based on page coordinates and page calibration, never viewport zoom. Zoom/pan are presentation-only.
7. Core calculations and persisted real-world units use SI; the UI defaults to Imperial and provides Metric as an option.
8. Page calibration supports independent X and Y factors.
9. Shift drawing snap supports orthogonal and 45-degree directions in calibrated page coordinates.
10. During a path/shape draw, A arms the next placed vertex as a circular arc midpoint between the prior and next vertices. The next vertex completes the arc.
11. W finishes an Area / Volume polygon.
12. Right-clicking a vector point offers removal; double-clicking a path segment inserts a vector point.
13. Line/fill appearance is per object, independent of geometry and quantity calculations.

## Panels and UI
14. Takeoff Items and Properties are tabs in a resizable right dock, with reorder and independent float/redock behavior.
15. Floating panels should behave as independent native OS windows, with dock-back behavior.
16. Preferences support cursor choices and configurable orthogonal crosshair visibility, color, and line weight.
17. The View menu controls which toolbar groups are visible.
18. Calibrate control belongs alongside page scale settings (not in the general tool-selection row).

## AI and data safety
19. AI analysis returns reviewable proposal data only. It must not silently write geometry or quantities into the project.
20. Treat source PDFs as external references. Do not claim PDF source files are embedded in .plan projects.
21. Never commit API keys, credentials, tokens, passwords, or private customer drawing contents.

## Recovery and persistence
24. Autosave/recovery snapshots must be stored separately from primary `.plan` files and must never silently overwrite them.
25. Restoring a recovery snapshot is an explicit user action; it loads into memory, and the user must explicitly Save to update the primary project.
26. Recovery snapshots are written atomically and retained with a bounded five-file policy.

## Release packaging
22. Linux and Windows package artifact names include the version read from workspace Cargo.toml, currently `v0.1.0`.
23. Keep package documentation aligned with actual workflow output names.

27. Project authorship is explicitly described as **100% clanker-coded**: ChatGPT authors application code and project documentation; the human owner supplies requirements and product direction.
28. Portable project bundles use an inspectable directory format rather than ZIP. The bundle contains a versioned manifest, a project copy, and UUID-named PDF assets.
29. Bundle export/import never modifies original source PDFs or overwrites an existing destination. Import rejects symlinks, unsafe paths, and mismatched manifest/project/asset metadata.


## Recovery preferences (2026-12-09)

- Keep recovery autosave enabled by default with a 2-second quiet period to preserve existing behavior.
- Expose enable/disable and fixed intervals (2, 5, 10, 30, 60 seconds) in Preferences; avoid arbitrary values that could create excessively frequent disk writes or long recovery gaps.
- Store preferences in a separate atomically replaced JSON file under the application state directory, not in project files.
- Disabling autosave only stops future snapshots; existing snapshots remain available for explicit startup restore/discard.
- Recovery retention remains five snapshots. This milestone does not add manual backup/export or alter primary `.plan` save semantics.


## PDF display and snapping (2026-12-09)

- Keep the original PDF as the authoritative drawing source and use PDFium to re-render it at the resolution required by the current viewport/zoom. Do not recreate PDF appearance by manually repainting paths, glyphs, images, or effects in egui.
- Keep stable logical page coordinates separate from render bitmap dimensions. Existing `.plan` measurements and calibration must remain unchanged as render resolution changes.
- Keep PDF page-object extraction separate from display rendering; use it to build snap geometry only after source-render behavior is stable.
- Start with bounded whole-page resolution buckets; investigate viewport tiles only after verifying the exact clipping/render API exposed by pinned `pdfium-render 0.9.6`.


## PDF zoom rendering implementation (2026-12-09)

- Render the original PDF again through PDFium when the visible page needs more physical pixels than the current cached texture provides.
- Use power-of-two width buckets, a baseline of 1,600 pixels, a maximum dimension of 8,192 pixels, and a 32-million-pixel texture budget. Preserve the existing logical page coordinate extent; only the bitmap dimensions change.
- Keep the previous texture if a higher-resolution render fails. Keep rendering and snapping as separate pipelines. This first version performs the rerender synchronously and caches only the active page; do not treat it as the final large-sheet tiling solution.


## PDF viewport tile rendering (2026-12-09)

- The pinned `pdfium-render 0.9.6` exposes `PdfRenderConfig::set_origin()`, `PdfBitmap::empty()`, and `PdfPage::render_into_bitmap_with_config()`. These APIs permit rendering a strip or tile into a bounded bitmap while positioning the full page relative to that bitmap.
- A tile renderer must use the same full-page render dimensions and origin offsets for every tile, preserve paint order and annotations, and verify that stitched tile output matches a full-page render before becoming the default. This API confirmation does not yet constitute a tested tile implementation.


## PDF renderer responsiveness

- High-resolution PDF renders must run outside egui's frame loop. Use one persistent worker, a short zoom-settle debounce, request identity checks, and UI-thread-only texture upload.
- PDFium's native API must be serialized process-wide. The app owns a mutex that guards every PDFium call and teardown from both the UI and render worker. Keep each `Pdfium` instance on the thread that created it; do not share instances across threads or spawn parallel PDFium workers.
- Keep the previous texture visible until the replacement is ready. Discard stale results after drawing/page changes. Keep page-object extraction out of the display-critical render path.


## PDF import diagnostics and lazy page metadata (2026-12-09)

- PDF import must not enumerate every page and read each page's dimensions before adding a drawing. Read the page count first; fetch dimensions lazily for the active page when a feature such as standard-scale calculation needs them.
- Native PDFium crash investigation uses a small append-only log in the OS temporary directory. Log operation boundaries and non-sensitive numeric metadata only; do not log drawing paths, customer filenames, PDF text, or page contents.
- A successful package build is not evidence that PDFium can open or render a real customer PDF. Mark the import path fixed only after a Windows runtime test succeeds.


## PDFium document lifetime diagnostics (2026-12-10)

- The user's Windows log showed successful PDF open and page-count access (58 pages) twice, with no subsequent render marker. Since the local `PdfDocument` is dropped at the end of the page-count scope, document close/destruction is the leading next operation and a plausible native crash point, but the log does not prove it.
- Explicitly log immediately before and after dropping the imported document. Add subsequent markers for drawing construction/insertion, thumbnail request, and waiting for the PDFium mutex. Use the next run to identify the exact boundary; do not prematurely treat the suspected close path as confirmed.


## PDFium runtime version alignment (2026-12-10)

- Keep the bundled PDFium runtime on the exact API release selected by the `pdfium-render` crate feature. Pin `pdfium-render` to exactly `=0.9.6` (not a caret range) so `pdfium_latest` maps deterministically to PDFium 8125; packaging must download the immutable `chromium/8125` runtime, not the moving `latest` asset. Keep the crate pin and both platform runtime pins in sync.
- The repository has no committed `Cargo.lock`, so an inexact 0.9.6 requirement can resolve newer compatible 0.9.x versions. A newer runtime may be API-compatible in many cases, but it is not the binding version this application is built and tested against. Avoid silent runtime drift. Upgrade the crate version/binding feature and both platform runtime packages together as one change.
- The user's latest log ends during `PdfDocument` destruction. Runtime mismatch is a plausible explanation to test, not a confirmed diagnosis. Keep explicit close-stage logging until a Windows import test passes.


## Full-page zoom memory budget (2026-12-10)

- Bound the active viewport texture to 16 million pixels and 8,192 pixels per dimension. The full page is not rasterized at zoom; only the visible viewport is rasterized from the retained SVG scene.
- Do not force the calculated safe width back up to the base render width if that would violate the height or pixel ceiling. The initial display render may use its existing base dimensions, but zoom upgrades must honor the computed safe bound.
- If zoom still crashes with the lower memory ceiling, use the stage log to determine whether it fails in PDFium rendering, bitmap conversion, or texture upload before making further architectural changes.


## Zoom crash mitigation decision (2026-12-11)

- Stability takes priority over high-zoom sharpness. Zoom and pan must remain presentation-only and must not invoke PDFium from the egui frame.
- Keep the active PDF page at its initial 1,600-pixel texture while zooming. Accept temporary interpolation blur rather than risk repeatable native crashes.
- Do not create multiple independent `Pdfium` bindings in the process. Future high-resolution rendering must be implemented as a single-owner command service and should use bounded visible-area tiles to cap transient memory.
- Re-enable enhanced zoom rendering only after Rust CI, both platform packages, and repeated Windows zoom-in/zoom-out tests pass.


## Vector viewport responsiveness (2026-12-11)

- The active canvas remains vector-backed; do not revert to scaling the old 1,600-pixel PDFium bitmap.
- Full-scene SVG viewport rasterization must not run synchronously inside egui's update/input frame. A dedicated worker owns the parsed vector tree and performs rasterization and pixel-buffer creation off the UI thread.
- Coalesce rapid pan/zoom transforms after a short quiet interval. Tag requests/results with the full viewport key and discard stale results so an older render cannot overwrite the current view.
- Keep the last completed texture visible while the next viewport is prepared. egui texture creation/update remains on the UI thread.
- The vector worker must not initialize PDFium or use a second PDFium binding. PDFium import/thumbnail operations remain on their existing serialized path.
- If this change does not provide sufficient responsiveness on dense plan sheets, prioritize viewport tile caching and interaction/settled quality tiers; do not sacrifice the retained vector scene or takeoff coordinate mapping.


## Vector viewport resource budget (2026-12-11)

- Keep the retained SVG scene and background worker; do not return to the fixed-resolution PDF bitmap.
- This viewport-wide approach was superseded by the tile cache below. The current renderer requests only missing visible tiles and prioritizes the newest visible region.
- Current bounds are a 32 MiB worker-side RGBA LRU and up to 32 off-screen GPU tile textures in addition to all visible tiles.


## Vector viewport tile cache (2026-12-11)

- Rasterize the retained SVG scene into 512 × 512 device-pixel tiles with a one-pixel gutter, not a full viewport image.
- Cache tiles by page-local X/Y coordinate and a quantized 1/8-octave render scale. This permits reuse during pan and modest zoom changes.
- Bound the worker's CPU RGBA tile cache to 48 MiB. Retain up to 12 off-screen GPU textures in addition to all tiles needed for the current viewport; evict least-recently-used off-screen content first.
- Keep tile rasterization on the existing page-owned worker and retain the stable logical page coordinate system for takeoff/calibration.


## Arc preview display contract — 2026-12-17

- The A-key arc midpoint is a construction control point, not a pair of straight geometry segments. Preview and committed rendering should display the curved segment only.
- While the arc midpoint has been placed but its following endpoint is not yet placed, do not paint a straight leg to the midpoint. The cursor-driven preview should continue to update the curve through the selected midpoint.
- Keep measurement/takeoff geometry separate from preview/control handles. If sampled-arc accuracy is insufficient for quantities, follow up with an analytic arc representation instead of adding visible construction legs.

## Initial vector snap implementation status — 2026-12-17

- The initial page-space vector snap modes are implemented and the user reports that snapping works: endpoint, midpoint, intersection, nearest, circular center, and quadrant, with an AutoCAD-style bottom OSNAP bar.
- Snapping currently indexes SVG paths (including text glyphs exported as paths); embedded image bounds/content are not included. Curve nearest/intersection and circular fitting are approximations pending representative-plan validation.
- Source commit `037a2d08a6292901433633897e89176da7131786` passed formatting, 84 workspace tests, and Clippy; Windows x64 and Debian 13 package workflows passed. Manual Windows validation on dense real plans remains the next validation gate.


## Universal W drawing command — 2026-12-17

- **W** has two context-dependent functions. While a takeoff or markup action is pending, it commits/saves that action. When no action is pending, it activates the drawing tool associated with the selected takeoff item (Linear, Area/Volume, or Count).
- W commits Linear, Area/Volume, and Perimeter linework, as well as Pen and revision-cloud markups. It does not interrupt two-point calibration before the second endpoint; Escape cancels unfinished input.
- After a finish, the same takeoff item remains selected, so pressing W again starts another independent drawing/linework action within that item.

## Takeoff assembly foundation — 2026-12-17

- Reusable takeoff assemblies are project-owned serializable definitions, not hard-coded behavior in the desktop UI. A validated formula AST is evaluated in `plancrawler-core` using SI base quantities and explicit parameter units; arbitrary scripts are not executed.
- Each takeoff item may link to one compatible assembly and store independent parameter overrides. Components have a name, output unit, formula, and waste percentage. The base takeoff schedule remains available separately from the assembly component schedule.
- New projects are seeded with the initial civil/site templates. Missing assembly fields in older project JSON default safely, and old items do not receive an assembly implicitly.
- Initial templates are Concrete slab, Sidewalk, Aggregate base, Excavation, Backfill, and Curb and gutter. A full assembly-definition editor, broad unit/dimensional analysis, larger template library, and Excel bid workbook are still future work.


## Visual assembly editor behavior — 2026-12-17

- The first definition editor manages project-owned assemblies; editing a copied definition never mutates another project's definition or the built-in preset source.
- Definition changes are staged as a draft and affect schedules only after the user presses Apply changes. Invalid formula trees, duplicate names, invalid parameter ranges, or linked-item overrides that no longer fit the definition prevent applying the draft.
- Deleting an assembly or changing its measurement kind clears affected takeoff-item links and per-item overrides rather than leaving invalid project references.
- Formula editing exposes only the serializable safe AST operations (measured quantity, constants, parameters, add, subtract, multiply, divide). The editor previews evaluated component quantities from a user-selected sample quantity and default parameter values. Unit strings are descriptive labels at this stage; full dimensional analysis, conversions, and cross-project template sharing remain future work.


## GitHub Actions usage policy — 2026-12-18

30. Rust CI runs automatically on `main` only when application/source, Cargo/toolchain, packaging, or workflow inputs change. Pull requests targeting `main` still receive the full Rust CI check, and Rust CI can also be run manually. Windows and Debian package workflows run only when manually dispatched or when a `v*` version tag is pushed. Each workflow cancels superseded runs for the same ref.


## Dimension annotation and theme behavior — 2026-12-18

- Dimension is a persistent page markup, not a takeoff measurement. Use two page-space endpoints and a third point for dimension-line offset. Store the offset relative to the baseline so the annotation moves and edits predictably.
- Dimension labels use the page's calibrated X/Y factors and Metric/Imperial display preference. An uncalibrated page must clearly display page pixels rather than imply a real-world measurement.
- Dark is the default application theme; Preferences exposes Dark and Light. All app chrome, including the bottom OSNAP footer and dimension labels, follows active egui visuals.
- Linear, Area, Perimeter, and Count drawing tools automatically create and select a uniquely named compatible takeoff item when the current selection is absent or incompatible. Area accepts Area and Volume items. Pen, revision cloud, and Dimension remain annotation-only and do not create takeoff items.


## Keyboard shortcut management — 2026-12-18

- All currently implemented application shortcuts are represented as named actions with per-user key bindings. Users can reassign, clear, or restore the bindings from Preferences; these settings are stored outside project files and do not travel with a .plan project.
- Shortcut combinations include the platform command key (Ctrl on Windows/Linux, Command on macOS), Shift, and Alt. Captured egui key names are persisted as text so the complete egui key set can be used without maintaining a partial conversion table.
- Escape defaults to cancel current pending command/edit state and switch to the Pan/Selection tool. V remains a separate shortcut for switching to that tool without invoking the Escape cancellation behavior.
- A is intentionally context-sensitive: Area activates when idle; arc midpoint activates during eligible line/area/perimeter drawing. This pair may share its default key; other duplicate bindings are rejected.
- Dimension is exposed as an assignable action but has no default shortcut to avoid changing existing tool muscle memory.
