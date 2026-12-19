## Latest implementation — multi-sheet Excel estimate workbook (2026-12-18)

- Added `apps/plancrawler-desktop/src/xlsx_export.rs` and a pinned `rust_xlsxwriter = 0.106.0` dependency. The File menu now offers **Export estimate workbook (Excel)…** while keeping CSV export unchanged.
- Workbook sheets: Estimate Summary (per-item base/waste-adjusted quantity, units, measurement and unscaled counts, assembly); Measurements (one row per measurement with drawing/PDF/page, ID, geometry, quantity, waste, note, timestamp); Component Detail (assembly component rows and component waste); Materials Summary (totals grouped by component name and output unit).
- Export uses `Project::schedule()` and `Project::assembly_schedule()` for rollups. Individual measurement rows use the same core `compute_quantity()` with the same page scale/depth. Quantity presentation follows the active Metric/Imperial preference. Unscaled length/area/volume measurements are shown as UNSCALED, excluded from calibrated totals, and never assigned a guessed quantity.
- Added workbook generation tests for a calibrated area takeoff and an unscaled linear takeoff; both confirm that an XLSX container is created. Exact-source Rust CI [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) for `33cf935cf0c6e02ac301fd57640911addf95dfc8` passed formatting, all workspace tests, and Clippy. The Windows build workflow was updated to run on relevant main-branch changes. Rust CI for that workflow update [50419375312](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375312) also passed; latest-main Windows x64 package run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) is compiling. No artifact is uploaded yet, and manual Windows/Excel review remains pending.
- The user-confirmed working Windows build predates the workbook change. Do not report the workbook feature as manually tested until the latest Windows package has been exercised.

## Latest implementation — SI-backed assembly unit conversion (2026-12-18)

- Added public `UnitDefinition` and `UnitDimension` types to `plancrawler-core`, with conversion factors to SI base units and reverse conversion for outputs.
- Recognized units cover common metric/US customary length, area, volume, and mass; count labels; civil aliases LF/SF/SY/CY; US gallons/fluid ounces; metric tonnes/short tons; and derived units for mass per area, volume, and count.
- New definitions and built-in templates enable `convert_units` by default. Parameter defaults/overrides/minimums/maximums are expressed in the declared parameter unit and converted to SI before formula evaluation; recognized component outputs are converted from SI to their selected unit before waste-adjusted output.
- Formula dimensions now include mass. This supports Area × thickness → volume, Volume × lb/ft³ → mass, and Count × lb/ea → mass. `gal` means US liquid gallon and `ton` means US short ton.
- `convert_units` uses `serde(default)` false, preserving legacy projects that predate conversion. Unknown/custom unit labels remain unconverted; conversion is never guessed from arbitrary text.
- Added tests for unit round-trips, slab thickness in inches to cubic feet, count × unit-weight to short tons, volume × bulk density to short tons, fluid units, and legacy conversion-off behavior.
- The user confirmed the preceding Windows build was tested and working. That confirmation predates the unit-conversion change and does not substitute for testing this new revision. Latest unit-conversion source revision: `f60c90eac64f728455f6ccb6084c8f79c383c377`; Rust CI [50404090729](https://github.com/maizesclanker/PlanCrawler/actions/runs/50404090729) passed formatting, all workspace tests, and Clippy. The conversion feature still requires Windows package/manual regression.

## Latest implementation — dimension-aware takeoff assembly formulas (2026-12-18)

- Added formula dimension inference in the core crate for length, area, volume, count, and dimensionless values. Addition/subtraction reject mismatched known dimensions; multiplication/division propagate exponents; recognized component output labels are checked against the inferred result.
- Added recognition for common metric/imperial labels and civil-estimating abbreviations including LF, SF, CY, and EA. Unknown/custom labels remain untyped, preserving existing flexible labels but skipping dimensional guarantees for those expressions.
- Added Validate formula dimensions to the Takeoff Assembly Editor. New definitions and built-in templates enable it by default. The serialized flag defaults to false when absent, so pre-feature project assemblies load with their previous permissive behavior and can be upgraded individually.
- Numeric parameters and measured quantities remain SI-based. Unit labels are used for dimensional classification only; no conversion is performed. Mass-based units, explicit conversions, and custom unit definitions remain future work.
- Regression coverage added for built-in preset validity, incompatible formula additions, output-unit mismatches, construction-unit aliases, and older serialized assemblies without the new flag.
- Source commits: formula engine 7e0f701, editor control 8f7c6f0, label-normalization correction 9872e96, test-fixture correction 5d8095a, and formatting correction 1719547. Rust CI run [50400164218](https://github.com/maizesclanker/PlanCrawler/actions/runs/50400164218) is in progress; its result is not yet known. A local Cargo build could not be run because this environment cannot resolve github.com. A Windows package/runtime build for this exact revision has not been run.

## Latest implementation — editable keyboard shortcuts and Escape behavior (2026-12-18)

- Replaced the fixed keyboard shortcut tuple with a centralized action/binding table covering all previously handled commands: project operations, undo/redo (including Ctrl/Cmd+Shift+Z), delete/copy/cut/paste, page navigation, fit page, Select/Pan, calibration, linear/area/perimeter/count, Pen, revision cloud, W finish/start, and A arc midpoint.
- Added optional Dimension shortcut assignment (unbound by default), per-binding capture/reassignment, clear/unbind, and Restore defaults under Preferences → Keyboard shortcuts.
- Key bindings persist per user in `keyboard-shortcuts.tsv` next to the app's recovery settings, independently of project files. The format stores egui key names and Ctrl/Cmd, Shift, and Alt modifiers.
- Escape defaults to cancel unfinished geometry/edit state, clear the current selection, and activate `ToolMode::Select` (the Pan/Selection tool). Existing V selection shortcut remains available as a separate binding.
- The A shortcut intentionally serves Area while idle and arc midpoint while an eligible path is being drawn. Other duplicate combinations are rejected at capture time. Text-input/modal guards remain in place, and the entire shortcut editor window suppresses underlying app shortcuts to avoid accidental drawing commands while rebinding.
- Settings-load failures fall back to defaults and are shown in the startup status message. Added automated tests for Escape default, all action IDs, custom-binding persistence including cleared actions, and duplicate/conflict handling.
- Rust CI passed on source commit `f9a531c5ff68633bd7cabfe54a2086094637ec63`, run [50385254253](https://github.com/maizesclanker/PlanCrawler/actions/runs/50385254253): formatting passed, 105 workspace tests passed (4 AI, 42 core, 59 desktop), and Clippy passed. Windows UI/package validation is still pending.

# Current project state

## Latest implementation — Dimension tool, themes, and automatic takeoff items (2026-12-18)

- Added persistent `PageMarkupGeometry::Dimension`, storing two page-space endpoints and an offset vector. The tool uses three clicks: first endpoint, second endpoint, and dimension-line placement, with a live preview.
- Dimensions render with extension lines, arrowheads, and a theme-contrasting value label. Three handles edit both endpoints and the offset. Dimensions support selection, movement, copy/paste, undo/redo, and project persistence. Project validation rejects non-finite or zero-length dimension geometry; old markup formats remain unchanged.
- Labels use the page's independent X/Y calibration and current Metric/Imperial preference. Uncalibrated pages explicitly display page pixels. Dimension annotations do not affect takeoff schedules.
- Added Dark and Light appearance choices under Preferences. The bottom OSNAP panel uses the active theme's panel fill and border; dimension labels use theme-derived text/background colors.
- Length, Area, Perimeter, and Count tool activation ensures a compatible active takeoff item. If selection is missing or incompatible, a uniquely named item of the required kind is created and selected. Volume remains valid for Area. Pen, Rev cloud, and Dimension remain annotation-only.
- Added regression tests for tool compatibility, generated names, perpendicular dimension offsets, hit testing/handles, and translation. Updated manual regression coverage.
- The dimension-label egui API mismatch was corrected with `Context::global_style()`; Rust CI passed on commit `659885c065e21543f5ae9370466c0d005cd6727b` (formatting, workspace tests, and Clippy).


## Latest implementation — visual takeoff assembly editor (2026-12-17)

- Latest editor source commit: `8c780cca33da581b5bc0ecb6dc930f383efda5d9`; implementation: `c2459054f49a09aa97de96dcfe6ae87bc4cd89ee`. Follow-up commits corrected the component-reorder boundary, applied rustfmt output, added a live sample-quantity formula preview, and resolved Clippy findings.
- Added a project-level **Takeoff Assembly Editor** opened from the Takeoff Items panel. Users can create Linear, Area, Count, and Volume definitions; duplicate, rename, and delete definitions; edit component settings/order; and manage parameter labels, unit labels, defaults, and optional bounds.
- Component formulas are edited with a recursive safe formula builder supporting measured quantity, numeric constants, parameter references, addition, subtraction, multiplication, and division. Formula AST definitions stay in `plancrawler-core`; no arbitrary scripts are executed.
- Edits are staged in a draft and require **Apply changes**. A live sample-quantity preview shows component base and waste-adjusted outputs using default parameter values. Validation checks the formula tree, component/parameter invariants, duplicate names, and existing linked-item overrides. Deleting a definition unassigns linked items and clears their parameter overrides. Applying a measurement-kind change likewise detaches incompatible items.
- Parameter/output unit strings are editable labels; full dimensional algebra and unit conversion are not yet implemented. The library is project-owned; sharing or importing templates across projects remains planned.
- The W command behavior remains: commit pending Linear, Area/Volume, Perimeter, Pen, and revision-cloud actions; when idle, start the tool mapped to the selected item's kind. It does not prematurely end calibration.
- Initial civil/site assemblies remain available: Concrete slab, Sidewalk, Aggregate base, Excavation, Backfill, and Curb and gutter. Older project files without assembly fields remain compatible; users can install presets from the Takeoff panel if the project library is empty.
- Previous verified baseline: `90b1a180c4d027da86f027d1d6fb43888e92add8` passed formatting, Clippy, and 96 workspace tests (4 AI, 42 core, 50 desktop); Windows and Debian package workflows also passed.
- The `630bce9` CI run passed formatting and all workspace tests but Clippy found deprecated ID constructors, a collapsible `if`, and an indexed component loop; these were corrected in `8c780cc`. Current CI is running on `8c780cca33da581b5bc0ecb6dc930f383efda5d9`: Rust run [50195264071](https://github.com/maizesclanker/PlanCrawler/actions/runs/50195264071), Debian run [50195264045](https://github.com/maizesclanker/PlanCrawler/actions/runs/50195264045), and Windows run [50195263986](https://github.com/maizesclanker/PlanCrawler/actions/runs/50195263986). Do not mark this revision verified until all finish successfully.
- Manual Windows validation remains required for W start/finish cycles, Pen/revision-cloud commits, arc-only preview and committed geometry, OSNAP accuracy, assembly editor CRUD/formulas/validation, representative preset quantities, CSV output, and project save/reopen.
- A local Rust build was not run: the previous local clone attempt could not resolve `github.com` in the execution environment.

## Recommended next steps

1. Verify the three CI workflows for the assembly editor and manually exercise the latest Windows package on a representative plan set.
2. Add robust dimensional/unit-aware validation and unit semantics; decide how to share/import reusable assembly libraries across projects. Sample formula preview is implemented.
3. Expand site/concrete coverage (footings, curb variants, excavation/backfill factors, erosion control, and traffic control) based on actual estimating workflows.
4. Add detailed per-measurement CSV and a bid-ready Excel workbook with summary/detail sheets, drawing/page references, waste-adjusted quantities, and scale warnings.
5. Refine geometry precision (analytic arcs if measurement tests justify it), numeric length/angle entry, and multiple calibration zones.
6. Continue advanced plan review, revision comparison, AI proposal review, and release hardening.

## PDF renderer progress (2026-12-09)

- Implemented zoom-aware PDFium source re-rendering in the desktop canvas. After viewport layout, PlanCrawler estimates the required physical-pixel width, selects a power-of-two resolution bucket, and asks PDFium to render the original PDF again. The initial 1,600-pixel render remains the baseline; high-zoom requests are capped at 8,192 pixels per dimension and approximately 32 million pixels per page texture.
- `logical_size` remains fixed for page geometry, calibration, pointer mapping, and overlays. Only `render_size` and the render bucket change. Failed higher-resolution renders preserve the previous texture and are not retried continuously at the same bucket.
- Added a regression test for bucket selection and render memory bounds. Baseline CI for `01903dd` passed: formatting, 70 tests, Clippy, Debian 13, and Windows x64. Windows artifact `PlanCrawler-Windows-x64-v0.1.0` was available from run `48432677760` until 2027-01-08.
- Performance follow-up now uses one persistent background worker for high-resolution renders, waits 180 ms after the target bucket stabilizes, converts pixels to RGBA off the UI thread, and discards stale results for pages no longer active. The existing texture remains visible during rendering.
- Removed the page-object inventory scan from initial display rendering; it was diagnostic overhead and is not needed to paint the PDF. Snap extraction remains a separate future pipeline.
- A process-wide mutex serializes PDFium API calls from the UI and render worker. `pdfium-render`'s optional `thread_safe` feature is disabled; each `Pdfium` instance stays on its creating thread, and all native calls plus teardown are protected by the app-owned lock. The initial 1,600-pixel page render remains synchronous; only zoom-triggered high-resolution renders use the worker. CI passed on `7a76f51b`: formatting, 71 tests, and Clippy (run `48438419437`); Debian 13 package (run `48438419428`); Windows x64 package (run `48438419458`). Manual responsiveness testing remains outstanding.

- CI for `a141d345f618aa27933404e2e6459fd642386648`: Windows x64 package passed (run `48431334312`); Debian 13 x86_64 package passed (run `48431334323`); formatting and all Rust tests passed; Clippy failed only on the deprecated `TextureHandle::size()` call and two unnecessary `usize` casts in the debug assertion (run `48431334280`). The follow-up in `4981f4b` replaces this with `resolution()` and removes the casts; subsequent Rust CI, Windows, and Debian workflows passed.

- Original PDF remains the authoritative display source; PDFium renders it. PlanCrawler does not manually repaint the PDF's paths, glyphs, hatches, images, masks, or transparency.
- `TextureCache` separates `logical_size` (stable takeoff/calibration coordinate extent) from `render_size` (actual bitmap dimensions). They currently start equal to preserve the legacy capped render mapping. Higher-resolution rendering changes only `render_size`; `.plan` coordinates and calibration remain unchanged.
- Added a coordinate-mapping regression test and a debug assertion that cached render dimensions match the uploaded texture. The zoom-aware renderer is active in bounded whole-page form; viewport tiles and snap geometry remain pending.
- CI for `af32628`: Windows and Debian 13 packages passed; formatting and all tests passed; Clippy failed on one unused local binding for `render_size`. The next commit uses that value to assert texture/cache consistency and reruns CI.

## Product purpose

PlanCrawler is an open-source native desktop construction drawing review and quantity takeoff application. The intended product combines drawing review/markup workflows associated with Bluebeam and calibrated quantity takeoff workflows associated with PlanSwift. It is an early MVP, not a feature-complete replacement.

Primary use is civil/site and construction drawings. The app should keep deterministic takeoff calculations separate from presentation and AI-provider integrations.

## Workspace architecture

- `crates/plancrawler-core`: project domain model, drawing/page data, page calibration, takeoff geometry, quantity calculations, schedule aggregation, JSON project persistence. Keep this crate independent of egui, PDFium, OS dialogs, and HTTP.
- `apps/plancrawler-desktop`: native eframe/egui UI, PDF import/rendering, canvas transforms, overlays, tools, panels, project dialogs.
- `crates/plancrawler-ai`: provider trait and OpenAI Responses API adapter. AI results are typed suggestions/proposals; this crate must not mutate the project.

Measurements are stored in page-image pixel coordinates. Page calibration converts pixels to SI quantities. View zoom/pan must not change stored geometry or measurement results. The core stores/calculates SI values; UI display defaults to Imperial and can be switched to Metric.

Project files are versioned JSON `.plan` files. Source PDF files remain external and are referenced by path; they are not embedded in the project.

## Implemented functionality (verified from current docs/source history)

### Drawings and takeoff
- Multi-page PDF import and rendering through PDFium.
- Per-page engineering/architectural scale presets and custom calibration.
- Independent X/Y calibration factors.
- Linear paths, closed perimeter takeoff, area, count, and depth-based volume.
- Takeoff item definitions, colors, waste factors, and quantity rollups.
- Fit-to-page, zoom around cursor, drag-to-pan.
- Shift snapping to orthogonal and 45-degree directions in calibrated page coordinates.
- Arc-midpoint point entry: while drawing a linear path, area, or perimeter, press **A** to arm the next placed vertex as the midpoint of a circular arc between the preceding and following vertices. The next vertex completes that arc. Live and pending previews render the curved segment without straight control legs; an unfinished midpoint is reserved for the cursor-driven arc preview.
- Press **W** to finish an Area / Volume shape.
- Pen and revision-cloud markups, stored separately from calculated takeoff geometry.

### Editing and appearance
- Select and drag whole overlays; drag vector-point handles to reshape.
- Double-click a path segment to insert a vector point.
- Right-click a vector-point handle to remove it.
- Undo/redo, cut/copy/paste, delete. Undo history is session-only and is not persisted.
- Per-object solid/dashed/dotted line styles, line weight, line color/opacity, fill color/opacity for closed objects.
- Style edits persist in .plan files and participate in undo/redo.

### Panels and preferences
- Right-side Takeoff Items and Properties tab dock with draggable tab order.
- Panels can float into independent native OS windows and dock back. Headless UI tests cover panel controls and state transitions; actual OS window-manager behavior is not fully automated.
- Drawings panel has Float/Dock/Close behavior.
- Preferences include metric/imperial display, cursor type (Arrow, Crosshair, Hand, Move, Text), orthogonal crosshair toggle, crosshair color, and line weight.
- View menu controls visibility of top-toolbar groups (drawing tools, finish controls, point-edit controls, scale controls, markup controls, navigation controls).

### AI integration
- OpenAI Responses API adapter, configurable API root/model via environment.
- Sends page image/context and receives structured suggestions.
- AI output requires human review; no silent takeoff mutation.
- Do not send confidential plan images to an external provider unless the organization permits it.

## Latest feature work (2026-12-05)

User requested:
- Fix Arrow cursor option not opening in Preferences.
- Add crosshair color and line weight.
- Use A to mark a point as an arc midpoint between its neighboring points.
- Add View menu controls for toolbar visibility.
- Default units to Imperial.
- Version package filenames and update docs.

Implemented on `main`. Arc preview is expanded into curve segments, and arc input state is reset when pending geometry is cleared. Exact arc endpoints are retained during tessellation.

## Latest verified CI — recovery settings milestone 2026-12-09

All three GitHub Actions workflows completed successfully on commit `960025ffc5bc2d7054e3397b263122559633b9d2`:

- Rust CI: https://github.com/maizesclanker/PlanCrawler/actions/runs/48168425066 — success.
- Debian Linux package: https://github.com/maizesclanker/PlanCrawler/actions/runs/48168425021 — success.
- Windows package: https://github.com/maizesclanker/PlanCrawler/actions/runs/48168425080 — success.

Rust CI passed `cargo fmt --all --check`, `cargo test --workspace --all-targets`, and `cargo clippy --workspace --all-targets -- -D warnings`. The test log reports 49 tests passed, 0 failed: 4 AI, 25 core, and 20 desktop.

The Debian 13-compatible x86_64 package and Windows x64 portable package both built and uploaded successfully for this commit. This confirms CI packaging, not manual runtime behavior on a user's desktop. Debian desktop-only manual checks remain deferred because the user currently has no access to that machine.
## Regression audit

A detailed manual test matrix is maintained in [REGRESSION_TEST_PLAN.md](../docs/REGRESSION_TEST_PLAN.md). Source and automated-test review found coverage for geometry calculations, anisotropic calibration, scale/zoom independence, arc midpoint tessellation, snapping, imperial conversion, hit testing, vector-point editing, markup editing, CSV escaping, project serialization defaults, and headless dock/float/tab interactions.

The automated suite does not exercise all production menu and preference interactions, actual PDF rendering on a user machine, or native OS window-manager behavior. The Arrow cursor, crosshair settings, View toolbar visibility, arc edge cases, and full Debian package runtime still require manual verification on the target desktop. The user currently does not have access to their Debian machine, so these checks are explicitly deferred; development should continue using automated CI and code-level tests in the meantime.

The Rust CI log also contains two non-fatal Cargo manifest warnings: unused workspace dependency `tokio` and unused workspace package field `authors`. They do not fail the quality checks. GitHub Actions also emitted a Node.js 20 deprecation notice for existing actions; it did not affect the run.

## Project recovery and user settings (2026-12-09)

- Desktop autosaves a recovery snapshot after a 2-second quiet period following project-model edits.
- Recovery files are stored under the OS user state/application-data directory, not alongside the executable or source `.plan` file.
- Snapshots use atomic temporary-file replacement and are capped at five newest files.
- Preferences let users enable/disable automatic recovery snapshots and select a quiet-period interval of 2, 5, 10, 30, or 60 seconds. Defaults preserve the original behavior: enabled, 2 seconds.
- Recovery preferences are stored separately as `recovery-settings.json` in the PlanCrawler application state directory, written atomically, and validated on load. Disabling automatic snapshots does not delete existing recovery files or suppress the startup restore/discard prompt.
- Preferences display the number of available recovery snapshots and the recovery folder path to aid diagnostics.
- Startup offers explicit Restore or Discard. Restore loads into memory and preserves the original `.plan` file; a subsequent normal Save is required to update that file.
- A successful normal Save removes that project's recovery snapshot.
- Core tests cover snapshot round-trip, preservation of the original `.plan`, corrupt/unsupported schema handling, failed writes, newest-first listing, and retention. Desktop manual testing remains deferred while the user lacks Debian access.

## Drawing source repair (2026-12-08)

- Opening a project now resolves relative drawing PDF paths against the project file's directory when the referenced file exists there. This supports moving a project and its PDFs together.
- Missing drawing sources are reported in the status area and identified in the Drawings panel with a Relink PDF action.
- Relinking requires PDFium to open the selected file and requires an exact page-count match before changing the stored path. Page-indexed takeoffs and calibration therefore remain mapped to the same sheet indices.
- The repaired source path becomes durable only after the user saves the project. Recovery restore applies the same relative-path resolution.
- CI verification for this change is pending until the new commit's workflows complete.

## Project integrity validation (2026-12-08)

- Project loading now passes through a centralized schema-version gate. Current v1 is accepted unchanged; unknown older/future versions are rejected without rewrite. The dispatcher is the insertion point for explicit migrations when a new schema is defined.
- Before a project enters the desktop UI, validation checks unique IDs, drawing/page relationships, measurement and markup references, geometry-kind compatibility, finite coordinates, positive finite scales/dimensions, and appearance settings.
- Saving validates the in-memory project before creating a replacement file, so invalid state cannot overwrite a valid `.plan` file.
- Automated coverage includes valid project acceptance, orphan references, missing/unsupported versions, and preservation of an existing file on failed validation.

## Known limitations / cautions

- MVP status; see `docs/ROADMAP.md`.
- Initial project-owned takeoff assemblies and formula-driven rollups are implemented, including a visual editor for definitions, parameters, components, safe formula trees, and live sample-quantity output preview. Comprehensive dimensional/unit-aware validation and cross-project template sharing remain planned.
- Bid-ready Excel export is not implemented; CSV export exists but roadmap still includes more detailed/summary export work.
- Multiple calibration zones, OCR/symbol recognition, revision comparison, advanced layers/markups, and a built-in local vision model are planned.
- Project references external PDF files; moving a .plan file without its PDFs can break source references.
- Native float-window behavior needs manual OS-level testing beyond headless UI tests.
- Local Rust/Cargo build environment was previously unavailable in the assistant's execution environment. Do not claim an assistant-side local native build was run. CI packages are the current verified builds.


## Portable project bundles (implemented; automated verification pending; 2026-12-08)

- Added a core directory-bundle format with `project.plan`, `manifest.json`, and UUID-named PDF assets under `drawings/`.
- Export rewrites only the bundled copy to relative PDF paths; original project state and source PDFs are preserved.
- Import validates bundle version, project schema/integrity, drawing IDs/page counts/paths, expected relative asset names, file presence and byte sizes. Symlinks and unsafe paths are rejected.
- Import copies into a new project-named destination and refuses to overwrite. Partial export/import directories are cleaned up on failure.
- Desktop File menu now has Import portable bundle and Export portable bundle actions. Import prompts for bundle folder and destination parent.
- Automated tests authored for round-trip, missing PDF cleanup, destination no-overwrite, and traversal rejection. On implementation commit `f50a55653b0f279fd25c5029d482f263ae699668`, Debian and Windows packaging builds succeeded; Rust CI stopped at formatting. A one-time GitHub Actions formatter then applied canonical rustfmt output and committed it as `70fcee289079d510200475ee4c5bf1766ad4a910`. The normal Rust CI run on documentation commit `6f2d746cc2025974d62df179f4f31d32c30b4f72` passed formatting but failed compiling desktop tests because `app.rs` uses `tempfile` without declaring it as a desktop dev-dependency. Clippy was skipped. The missing dev-dependency was added in `a0c480c2434546cf8f1429db7603bc74d9e8e263`. That allowed all 33 core tests to execute; 32 passed and one bundle test exposed an error-classification bug when a source PDF is absent. Export checked symlink metadata before checking existence, so a missing file surfaced as a generic I/O error rather than `BundleError::MissingSource`. The missing-source error path was corrected in `1246c574d92324a2480b17c9380776c99f2f3c9c`. On that commit, formatting passed and all 53 workspace tests passed (4 AI, 33 core, 16 desktop), but Clippy then identified one `collapsible_if` in the newly added scale validation. That lint is being fixed before the next run.
- Bundle format is a directory, not an archive. Byte-size checks detect truncation/mismatch but are not cryptographic checksums.

## Authorship

- Project authorship declaration requested by the owner: **100% clanker-coded**. Product requirements and direction are supplied by the human owner; implementation and project documentation are authored by ChatGPT (the clanker).


## Current user feedback — 2026-12-09

- User's manual test environment is Windows (not Debian); do not mark Debian as manually tested.
- The Preferences crosshair color edit button dismisses the Preferences menu instead of allowing selection. The menu nests egui's color-picker popup; the fix replaces it with an inline palette of direct color buttons.
- User requested true full-resolution vector PDF display followed by cursor snapping to PDF vector points. Current renderer is confirmed to be raster-only: the page render function fixes target width at 1,600 pixels and the UI uploads the result as an egui texture.
- Vector-native rendering is an architectural feature, not a resolution bump. Required design: page-space object model, vector path/text rendering, image-object support, transforms/clipping/transparency, fidelity fallback for unsupported PDF features, and a separate geometry index reusable by snapping. It is not implemented in this UI-fix commit.


## PDF renderer work — 2026-12-09

- User requested replacing rasterized PDF display with full-resolution vector graphics, followed by cursor snapping to PDF vector points.
- Latest source inspected at `0d6a4ac5b158a3db026240dcebb6f338eac30f95`: `ensure_page_texture()` invokes `render_pdf_page()`, which renders a 1,600-pixel-wide bitmap and uploads it as an egui texture. This is the current raster-only canvas path.
- The pinned `pdfium-render 0.9.6` API exposes ordered page objects, path segments, text characters, and font glyph-outline paths. This supports a custom vector page-scene/painter approach; PDFium's regular page render remains bitmap output.
- Added detailed implementation contract in `docs/PDF_RENDERER_DESIGN.md`. The renderer code is not yet implemented or integrated. Next code work is PDFium object extraction into an owned immutable page scene, including paths and glyph outlines, with embedded images retained as raster resources and an explicit fallback for unsupported PDF features.
- Critical compatibility constraint: preserve the existing logical page-image coordinate extent used by .plan measurements, calibration, overlays, and hit testing. Add a reversible PDF-points-to-existing-page-coordinates mapping; do not migrate project data as part of renderer work.
- Snap geometry must be stored separately from paint commands and use the same stable page coordinate space. Cursor snapping follows renderer validation.
- User's current manual test platform is Windows; Debian has not been manually tested in this feedback cycle.


## Vector renderer code foundation — 2026-12-09

- Added `apps/plancrawler-desktop/src/pdf_vector.rs` as the owned page-space scene foundation: PDF vector point/path/command/stroke types, reversible PDF-points-to-existing-logical-page coordinate mapping, and adaptive cubic Bézier tessellation.
- The module intentionally stores no borrowed PDFium handles. This allows the renderer scene and future snap index to outlive a PDFium page borrow and remain independent of viewport zoom/pan.
- Four unit tests cover page-origin mapping, coordinate round-trip, invalid numeric inputs, and adaptive curve subdivision. PDFium page-object extraction and actual canvas painting are still pending; the current raster renderer remains active.


## PDF renderer CI follow-up — 2026-12-09

- On commit `27228306e767e89f6c0b18ef36c7440e0db83e8b`, Windows packaging passed (run `48410126980`) and Debian 13 packaging passed (run `48410127012`). Rust quality CI run `48410126996` failed only at `cargo fmt --all --check` in the new `pdf_vector.rs`; tests and Clippy were skipped by the workflow. The formatting differences are being corrected. No unit-test pass is claimed for this commit.
- The current renderer is still raster-only. Next implementation must verify the exact 0.9.6 API signatures and glyph identity mapping before adding extraction; page objects that PDFium reports as unsupported, shading, and nested forms require explicit fidelity fallback rather than omission.


## PDF object inventory milestone — 2026-12-09

- CI for formatting-fix commit `044944595a19334ed12f0a30dc17240c89707cbe` passed all three workflows: Rust formatting/tests/Clippy (run `48415373794`), Windows x64 packaging (run `48415373802`), and Debian 13 x86_64 packaging (run `48415375768`).
- Added the first live PDFium extraction-stage artifact: an owned ordered inventory of page object categories (path, text, image, shading, XObject form, unsupported), captured from `PdfPage::objects()` while the page is loaded. The reference bitmap is still rendered from the same open page and remains the canvas display.
- Inventory preserves source paint order, counts categories, and flags shading/forms/unsupported objects as requiring the current whole-page fidelity fallback. This is not vector rendering; it establishes a verified extraction boundary without dropping content or changing takeoff coordinates.
- Exact pinned crate APIs were checked against `pdfium-render 0.9.6` documentation: `PdfPageObjectsCommon::len/get`, `PdfPageObject::object_type`, and `PdfPageObjectType` categories. Glyph-to-font-outline mapping and path segment transformation still need dedicated extraction work.


## PDF display architecture decision — 2026-12-09

- The original PDF remains the authoritative drawing source. PlanCrawler should not recreate the full PDF appearance as egui vector shapes.
- PDFium's page renderer will be asked to render the original PDF at the resolution required by the current viewport/zoom. This still produces a bitmap texture for display, but it is freshly rendered from the PDF's vector instructions rather than magnifying the fixed 1,600-pixel preview.
- For large sheets, implement viewport tile rendering and cache tiles by drawing/page/source version/zoom bucket/tile coordinates, after verifying the pinned PDFium API supports clipped rendering reliably.
- Keep PDFium page-object inspection as a separate snap-geometry pipeline. Snapping data must not be used to reconstruct the visual page.
- Existing takeoff coordinates and .plan schema remain unchanged. A separate logical page coordinate extent is required so changing render resolution cannot change measurement locations or calibration.
- Latest main baseline before this decision: `29678c30b29a7f27d548243e2db73ccb235a04b4`. Rust CI on that commit failed only at rustfmt due to one extra blank line in `pdf_vector.rs`; Windows and Debian packaging succeeded. Tests and Clippy were skipped.

## Windows PDF import crash follow-up — 2026-12-09

User reported that Import PDF crashes the Windows build after the background renderer change. The likely regression was the render worker initializing a second independent Pdfium binding while the UI retained its own binding. The worker and second binding have been removed as a conservative stability mitigation. All PDFium work now uses the single UI-owned instance and existing process-wide mutex. Zoom-resolution upgrades retain debounce and memory bounds but are synchronous pending a single-owner background command architecture.

This mitigation is committed for CI verification; Windows runtime import regression testing by the user remains outstanding. Do not describe the crash as confirmed fixed until that test passes.


## Windows PDF import hang/crash investigation — 2026-12-09

- User reports that after selecting a PDF in the Windows file picker and pressing Enter, PlanCrawler hangs and eventually crashes; no drawing appears. This places the failure after dialog selection and before successful page display, but does not yet distinguish PDFium document loading, page-count access, or first-page rendering.
- The prior single-PDFium-instance mitigation (f741d47d118040968d6834735d8a57a11f9aff84) did not resolve the user's issue. It is not a confirmed root-cause fix.
- Source review found that import synchronously opened the PDF and then iterated every page to read dimensions before adding the drawing. This eager all-page metadata scan is unnecessary: page dimensions can be read lazily for the active page when needed. The import path now reads only the page count before creating the drawing.
- Added flushed-to-file stage diagnostics in the system temporary directory: PlanCrawler-pdf-import.log. It records only timestamps, operation stages, page indexes, render width, and file size (not the PDF path or drawing contents). Markers bracket PDFium document open, page-count access, page lookup, page rendering, and bitmap conversion. A native crash should leave the last completed stage in this file.
- This is a diagnostic and avoidable-work reduction, not proof that the native crash is fixed. Windows runtime import verification remains required.
- CI for prior commit f741d47d: Windows package passed (run 48441387462), Debian package passed (run 48441387357), Rust CI failed at formatting (run 48441387457; tests and Clippy skipped). The current change must restore formatting and obtain fresh CI results.


## PDF import diagnostic change — CI verification

- Latest source commit: 34547256224ec5617ed2a22f6bdba52dfcc41a10 (rustfmt correction atop the lazy-metadata and PDFium-stage-diagnostics change in f3af6ef218ee487cb8821e2b9e1c58879f223d99).
- Rust CI run 48443341133 passed formatting, all 71 workspace tests (4 AI, 35 core, 32 desktop), and Clippy.
- Debian 13 x86_64 package run 48443341208 passed.
- Windows x64 package run 48443341193 passed and uploaded PlanCrawler-Windows-x64-v0.1.0 (artifact 16352098995; expires 2027-01-09).
- These checks validate compilation, automated tests, and packaging only. They do not exercise opening the user's PDF or prove the native crash fixed.
- Windows retest target: use the artifact from run 48443341193. If import still hangs/crashes, retrieve %TEMP%\\PlanCrawler-pdf-import.log and share its contents. The last completed stage will narrow the native failure to PDF open, page-count access, page lookup, page render, or bitmap conversion.


## PDF import log analysis — 2026-12-10

- User supplied two Windows import attempts for a 45,491,858-byte PDF. Both attempts logged successful PDFium document open and successful page-count retrieval (58 pages), then stopped immediately after `page count read`. Neither attempt reached the existing first-page render checkpoint.
- In the current source, the next operation after the page-count marker is leaving the scope that owns the local PDFium document; Rust drops the document handle before the mutex guard. The next operation after that scope is title/model creation. This makes PDFium document close/destruction the leading hypothesis, but the existing log did not mark document close, so it is not yet proven.
- Commit `a97ce97cb8d03e810946bd4ee5382b0cb9d2ebac` adds explicit before/after document-drop markers, then checkpoints around Drawing model creation and insertion into the project. It also logs thumbnail requests and logs before waiting for the PDFium mutex, so the next test can distinguish close-time failure from drawing creation, thumbnail, mutex, and render failures.
- CI for `a97ce97` is running: Rust CI `48630537096`, Windows build `48630536963`, Debian build `48630537200`. No result claimed yet. A Windows runtime test is still required.


## PDFium close-stage diagnosis and runtime alignment — 2026-12-10

- User retested the diagnostic Windows package and supplied a new log. On the third attempt, PDFium again opened the 45,491,858-byte file and read its 58-page count, then logged `closing imported PDF | dropping PDFium document handle` with no following `import PDF closed` marker. This localizes the crash/hang to native document destruction, before Drawing model creation or thumbnail rendering. The exact native failure is not independently reproduced here.
- Configuration review found that the workspace declared `pdfium-render` as version `0.9.6` using Cargo's caret-compatible range and did not commit a `Cargo.lock`, allowing builds to resolve newer 0.9.x releases with different `pdfium_latest` binding levels. Both package workflows also downloaded the moving `latest` PDFium binary (8206 at the time), making the binding/runtime pairing nondeterministic.
- The follow-up pins `pdfium-render` exactly to `=0.9.6` (whose `pdfium_latest` binding level is 8125) and pins both Windows and Debian package workflows to the immutable `chromium/8125` runtime archive. This is a targeted compatibility correction and a testable hypothesis for the close-time failure, not a confirmed fix.
- Rust CI also caught formatting-only differences in the new diagnostic checkpoints; these are corrected in the same follow-up.
- Next validation: require Rust format/tests/Clippy and both package workflows to pass, then have the user test the new Windows artifact against the same PDF. Do not call the crash fixed until that runtime test passes.


## Zoom crash follow-up — 2026-12-10

- User reports that the PDF now loads but PlanCrawler crashes when zooming in. Source inspection shows zoom upgrades render a larger full-page bitmap, convert it to RGBA, then upload a separate egui texture. Although the code capped output at 32 million pixels, that can mean ~128 MiB for each RGBA-sized allocation before accounting for PDFium/GPU buffers.
- Reduced the full-page zoom render ceiling to 8 million pixels (~32 MiB per RGBA buffer) and corrected the safe-width calculation so unusual page aspect ratios cannot force the output above the pixel budget. Updated the zoom-resolution test to assert the actual pixel bound rather than requiring power-of-two output after safety clamping.
- The previous PDFium 8125 alignment commit has successful Windows build, Debian build, and Rust CI workflows (commit `5d411d3d15bc93baf251246ec08debd2de8a9eed`). The new memory-bound change requires its own CI and Windows zoom test; it is not yet confirmed fixed.


## 2026-12-11 — Zoom crash mitigation supersedes earlier zoom-render notes

- User reports that both zoom in and zoom out continue to crash after the 8 MP full-page render cap. That cap did not resolve the runtime failure.
- Inspection of the exact `main` source at `4535248b1362dc590b816dafec1a31f996c12fb0` found that `maybe_request_page_texture_resolution()` calls `render_pdf_page_at_size()` directly from the egui canvas frame after a 180 ms debounce. The current implementation is synchronous on the UI thread; it is not a background worker. This was the concrete unsafe path.
- Removed the zoom-triggered PDFium render path, its resolution-bucket/debounce state and tests. Zoom now only scales the already-loaded 1,600-pixel preview texture; it does not open the PDF, call PDFium, allocate a larger bitmap, or replace the texture.
- Expected tradeoff: zoom is stable from the code-path perspective, but fine details can soften at high magnification. This is a mitigation pending CI and the user's Windows test, not a claim that the user's runtime crash is confirmed resolved.
- Next renderer architecture: one long-lived PDFium owner for all import/thumbnail/initial/tile render commands; bounded visible-area tile rendering; no separate PDFium binding per worker; no PDFium calls from the UI frame. Preserve `logical_size` for all takeoff geometry and calibration.


## Vector-backed PDF canvas — 2026-12-11

- Replaced the active fixed-resolution page texture path with a retained SVG page scene generated by the pinned zpdf parser/interpreter and zpdf-svg-export 0.23.0.
- PDF paths and glyph outlines remain vector geometry in the cached SVG. Embedded photographs and scans remain image objects; they are not converted into vector paths.
- The canvas retains the parsed SVG vector tree and uses resvg to rasterize only the visible viewport at the current physical pixel dimensions. SVG parsing is not repeated during zoom/pan. The full page is not rendered into a large bitmap and the old 1,600-pixel preview is not stretched during zoom.
- Viewport texture dimensions are bounded to 16 million pixels and 8,192 pixels per dimension. The SVG scene is cached by drawing/page key; viewport output is refreshed when zoom, pan, viewport size, or device scale changes.
- Existing takeoff and calibration mapping remains based on a stable logical page extent derived from the SVG page aspect ratio, not the viewport texture dimensions.
- The page interpreter's completeness diagnostics are checked before a page is accepted. The SVG exporter has documented approximation limits for overprint, knockout groups, soft-mask transfer functions, and some shading/pattern content; visual fidelity must be validated on real construction plans before calling the renderer complete.
- pdfium-render 0.9.6 remains pinned for import/thumbnail compatibility paths; PDFium page bitmap rendering is no longer the active canvas display path.
- Pending: CI for the integration commit, Windows visual test on the user's multi-page plan PDF, performance profiling, and snap geometry extraction from the interpreted page scene.


## Vector viewport responsiveness — 2026-12-11

- User reports the vector-rendered page appearance is correct, but pan and zoom are too laggy.
- Root cause from source inspection: `ensure_vector_view_texture()` performed a complete resvg viewport rasterization, pixel-buffer conversion, and texture update synchronously inside the egui canvas frame whenever the view transform changed.
- Reworked viewport rendering to a dedicated background worker that owns the parsed usvg tree. The UI sends transform requests and continues drawing the last completed texture while rendering is in progress.
- Worker waits for a short quiet interval and coalesces queued requests so rapid wheel/pan movement does not build a backlog of obsolete full-scene renders. Results are tagged with the exact viewport key; stale results are discarded.
- Only the UI thread uploads a completed matching pixel buffer to egui. No PDFium instance is created or used by the vector worker.
- Still requires Rust CI, Windows/Debian packaging, and user testing. If responsiveness remains insufficient, next steps are viewport tile caching and separate interaction/settled render quality.


- Interaction preview refinement: the last completed viewport texture is now reprojected using its previous page transform while the next vector frame is pending. This keeps the drawing visually moving with pan/zoom input instead of leaving the old screenshot fixed in the viewport.


## Vector viewport tile caching — implementation committed 2026-12-11

- Replaced full-viewport rerasterization with fixed 512 px vector tiles plus a one-pixel antialiasing gutter.
- Tile keys combine page-local tile coordinates with a quantized scale bucket (1/8 octave). Existing tiles are reused when panning; nearby zoom levels may reuse a bucket with linear texture resampling.
- Background worker owns a 48 MiB RGBA tile LRU. UI retains up to 32 off-screen GPU tile textures in addition to all currently visible tiles, evicting off-screen least-recently-used entries first.
- This is source implementation; build/CI and Windows visual/performance validation are pending. Check tile seams, rapid pan, zoom transitions, and memory stability.

## PDF page-switch preview and recent-page cache — 2026-12-15

- User reported that the canvas flashes as each new PDF page loads. Source inspection found that `activate_page()` discarded the active `TextureCache`, leaving a gray canvas while the new page's first tiles rendered.
- Page navigation now keeps the outgoing page cache as a temporary backdrop. The incoming page is painted above it as tiles arrive; the backdrop is released only after all tiles intersecting the incoming visible viewport are available.
- The backdrop preserves the outgoing page's own zoom and pan transform so its cached tiles remain aligned even when the user switches away from a zoomed-in view.
- Added a two-entry LRU for recently visited inactive pages. It retains the parsed SVG scene/worker and tiles from the last visible viewport while trimming other GPU textures. Each page worker's CPU RGBA LRU is 16 MiB. The current page, transition preview, and up to two inactive pages may retain scene/worker state.
- Cache keys include drawing ID, page index, and PDF source path. New/open/recovered projects and PDF relinking clear stale page caches.
- Source commits: `f254faf` initial page-transition cache, `7cc3e4e` borrow correction, `2bd6cb3` saved preview transform, `9347b68` inactive-worker queue cancellation, `5cdf124` formatting correction, and `18f3206` restore page-specific zoom/pan after saving the outgoing view.
- CI for source `18f3206`: Rust formatting, 75 tests, and Clippy passed (run `49683249531`); Debian 13 packaging passed (run `49683249542`, artifact `PlanCrawler-Debian13-x86_64-v0.1.0`); Windows x64 packaging passed (run `49683249570`, artifact `PlanCrawler-Windows-x64-v0.1.0`). Artifacts are available until 2027-01-15. Manual Windows validation remains required for first-time page changes, rapid back-and-forth switching, zoomed-page switching, page revisits, and memory use on the user's 58-page plan set.
- PDF interpretation and SVG export still run synchronously on the UI thread during first-time page loads. This change prevents a blank/gray canvas during that load; it does not yet make initial interpretation asynchronous.

## Vector PDF object snapping — 2026-12-15

- Added a reusable snap index in `apps/plancrawler-desktop/src/pdf_snap.rs`, built from the retained SVG/usvg scene rather than from raster tiles.
- A separate background worker converts resolved path geometry into the unchanged logical page coordinate system. The page cache retains the snap-index receiver/result, including for recently cached pages.
- Initial modes: endpoint, midpoint (per SVG path primitive), intersection, nearest point on flattened line/quadratic/cubic geometry, circle/arc center, and sampled circle/arc quadrant.
- A page-space uniform grid indexes points and segments. Long segments are kept in an overflow list. Local intersection searches consider up to 128 nearby segments per query.
- The full-width bottom status strip is a compact AutoCAD-style snap bar: OSNAP master toggle, END, MID, INT, NEA, CEN, QUAD mode toggles, and index-ready/indexing status.
- Cursor markers identify the active snap type. A fixed screen-pixel tolerance is converted to page units, so zoom does not alter the intended screen snap radius. Object snapping applies to takeoff/calibration clicks and pen input; Shift angle constraints are applied before object snap evaluation.
- Scope/limitations: SVG path objects are indexed; text glyphs that the exporter emits as paths participate. Embedded image contents/bounds and independent text/image object snap modes are not included. Curve nearest/intersection uses adaptive flattening; circular centers and quadrant candidates are recognized from sampled circular contours. Needs testing on dense construction drawings.
- Source commits: `4c2d37b` initial snap index, `0911353` full-width bottom strip, `29762be` current egui `Panel` API, `aa045dc` exact bottom-panel sizing and unused import cleanup, `d328f5c` closed-edge midpoints, and `bcab51c` realistic circle-fit regression tolerance.
- Rust CI `49688841222` passed formatting, 82 workspace tests, and Clippy; Debian package `49688841045` passed; Windows package `49688841192` is still running.
- Manual Windows test plan: exercise each mode individually and together; snap to paths, rectangles, arcs, and circles; compare cursor markers and committed points; switch zoom levels; test Shift constraints; check dense hatches and rapid page changes.


## GitHub Actions and build policy — 2026-12-18

- Rust CI (formatting, workspace tests, and Clippy) runs on pushes to `main` only when Rust source, Cargo/toolchain configuration, packaging inputs, or workflow files change. Pull requests targeting `main` continue to run the full check; Rust CI is also manually dispatchable.
- Windows x64 and Debian 13 package workflows no longer run on every `main` commit. They are available by manual dispatch and run automatically for pushed tags matching `v*` (for example, `v0.1.0`).
- All three workflows use per-workflow/per-ref concurrency with cancellation, so a newer run supersedes stale work on that same ref.
- Documentation-only pushes to `main` therefore start no automatic workflow runs. A change to a workflow file itself is included in the Rust CI path filter.
- These are workflow-policy changes only; no application source was changed. Manual platform packaging remains available for test builds.
