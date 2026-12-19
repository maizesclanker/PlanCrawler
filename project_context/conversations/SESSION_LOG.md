## 2026-12-18 — Windows package job status

- Confirmed Rust CI [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) passed formatting, workspace tests, and Clippy for the workbook source.
- The workflow-trigger update commit `e14f090c4aaeae680fc87404229c9054994a4b05` passed a fresh Rust CI run [50419375312](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375312).
- Windows x64 packaging run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) is still at **Build desktop application**; PDFium download, portable ZIP assembly, and artifact upload have not completed. No Windows artifact is available yet.
- Do not mark the workbook as manually verified. The next gate is to open the Windows package, export a representative project, and reconcile its four sheets against the app and CSV.

## 2026-12-18 — Excel workbook Rust CI and Windows packaging trigger

- Confirmed Rust CI run [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) completed successfully on workbook source `33cf935cf0c6e02ac301fd57640911addf95dfc8`: formatting, all workspace tests, and Clippy passed.
- The Windows build workflow previously ran only on `v*` tags or manual dispatch. Added a filtered `main` branch push trigger for application/core/dependency/packaging and workflow changes so test packages are produced automatically for relevant development updates.
- Triggered latest-main Windows x64 packaging run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) on workflow commit `e14f090c4aaeae680fc87404229c9054994a4b05`; a fresh Rust CI run [50419375312](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375312) also started because the CI workflow watches `.github/workflows/**`.
- No Windows artifact/manual test result is confirmed yet. Once the Windows run completes, inspect artifact availability and ask the user to open the generated build and review the Excel workbook on their machine.
- Next feature priority after Windows validation: project-independent assembly template import/export, then additional civil/site assemblies.

## 2026-12-18 — Multi-sheet Excel estimate workbook

- Continued after the prior Windows build had been reported working; the next feature implemented was a bid-oriented native Excel workbook export.
- Added pinned `rust_xlsxwriter = 0.106.0`, the `xlsx_export` module, and **File → Export estimate workbook (Excel)…**. The existing CSV export is unchanged.
- The workbook contains Estimate Summary, Measurements, Component Detail, and Materials Summary. Summary/component quantities use the project's canonical schedule and assembly evaluator; individual records use the same core geometry calculator with their own drawing/page scale and depth.
- The Measurements sheet includes drawing title, source PDF name, page, geometry ID/type, note, timestamp, item waste, and scale status. Unscaled length/area/volume measurements are explicitly marked and left without a numeric quantity rather than assigning an assumed scale. Count measurements work without calibration.
- Metric/Imperial presentation follows Preferences for supported base units. Assembly component units remain their declared output units unless they are supported SI length/area/volume units converted for imperial display.
- Added tests for creating an XLSX container from a calibrated Area takeoff and from an unscaled Linear takeoff.
- Source commits: workbook module `7a756c600e8d3f055eef78ca3d3a6b50bf0cac63`; workspace dependency `345a7c2ef2148598f6c9e57f597d36d12cfd9412`; desktop dependency `0541f239b60b24cb4bd2bd7410611e3e295909cd`; module registration `c7740f0f6623ade8b11b46d7ef59252b22810f2c`; File menu integration `a4f09c179a97283f3b4330009ec2dbc9af3a5190`; cleanup/import ordering `38260c6077c5fa762a88e3479e470762ab4b5a38` and `130137be1bfbcdeef753fd37cda2f6c164ccd994`; rustfmt revision `33cf935cf0c6e02ac301fd57640911addf95dfc8`.
- Rust CI run [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) for source `33cf935cf0c6e02ac301fd57640911addf95dfc8` has passed formatting and all workspace tests; Clippy remains in progress. Windows packaging and manual Excel/LibreOffice review are not yet verified.
- The user's previous successful Windows test predates this feature; do not imply the Excel exporter was manually exercised.
- Updated README/Windows README, CHANGELOG, TAKEOFF_WORKFLOW, ROADMAP, REGRESSION_TEST_PLAN, CURRENT_STATE, BACKLOG, conversation index, and added this handoff note.
- Next: confirm Clippy, arrange a Windows test build, and manually reconcile the four workbook tabs against the app's Takeoff panel and CSV export. After verification, prioritize project-independent assembly-template import/export and civil/site assembly expansion.

## 2026-12-18 — Unit conversion formatting follow-up

- Rust CI run `50403095314` on source `2d3a42f` stopped at `cargo fmt --all --check`; workspace tests and Clippy were skipped. The formatter-only differences were applied in subsequent source commits `0871db0`, `b13d3bee`, and `f92eba8` (including the inch-symbol alias correction).
- Latest source commit is `f92eba833652468a07490668bf460209aa1c6581`; Rust CI run `50403536435` was in progress when this note was appended. Do not report the conversion feature as CI-verified until formatting, tests, and Clippy pass on the exact commit.
- The user confirmed the preceding Windows build was tested and working. This does not verify the new unit conversion feature; Windows package/manual regression is still required.

## 2026-12-18 — SI-backed assembly unit conversion

- The user confirmed the preceding Windows build was tested and working. Continued with the next recommended milestone: unit conversion for assembly inputs and outputs. This confirmation applies to the prior build, not this new conversion revision.
- Added public UnitDefinition/UnitDimension core APIs. Recognized parameter inputs (defaults, overrides, minimums, maximums) are expressed in their declared unit and converted to SI before formula evaluation. Recognized component outputs are converted from SI to their declared unit; waste is then applied to the output-unit quantity.
- Expanded dimensional algebra to length, mass, and count; area, volume, density, mass-per-area, and mass-per-count are represented by dimensional exponents. The unit catalogue includes metric/US customary units, LF/SF/SY/CY, common density labels, and per-count mass labels.
- Explicit conventions: gal = US liquid gallon; ton = US short ton. Unknown/custom labels remain unconverted. New definitions and built-in templates enable conversion; older serialized definitions default conversion off to preserve their previous SI-as-entered behavior.
- Added tests for inches-to-SI, area and volume conversion, lb/kg/short ton, US gallon/fluid ounce, density dimensions, slab output in ft³, Count × lb/ea to ton, Volume × lb/ft³ to ton, and legacy conversion-off behavior.
- Source commits: format cleanup `50fb134ba86bd66327fd507a14d0614326ed710e`; core conversion `bcb70bd658a1e3854629456515b24f8545dd8d12`; public exports `d01c8dd90b9e81c4d04cecec77dedfffefba00b6`; editor controls `17791d41ea252477de1b5d6a907d639f6e482bda`; alias correction `5521fa9ceed0ac58e2923e9aecd8c584d09afad5`; latest tests `2d3a42f286497c30d411943f6257eefc512f36a0`.
- Exact-revision Rust CI is not yet confirmed. Earlier CI failures were at formatting-only checks on earlier commits; do not infer test or Clippy status. No Windows package for the unit-conversion revision has been produced or manually tested.
- Follow-up: run Rust CI to completion, fix formatting/lint/test findings, then produce a Windows package and manually compare standard preset outputs plus inch/foot/volume/mass conversions. Next product milestone after verification is a bid-ready Excel summary/detail workbook.

## 2026-12-18 — Dimension-aware takeoff assembly formulas

- Continued from the latest main-branch state after editable keyboard shortcuts and the Dimension/theme/automatic-item milestone. Reviewed the assembly core, editor, backlog, roadmap, changelog, workflow guide, and regression plan.
- Added a unit-dimension model for length, area, volume, count, and dimensionless values. Formula addition/subtraction require matching known dimensions; multiplication/division combine exponents; recognized component output units are compared with the inferred formula dimension.
- Recognizes common metric and imperial labels plus construction abbreviations (LF, SF, CY, EA). Unknown/custom labels remain untyped, preserving custom-label flexibility but skipping dimensional guarantees for those expressions.
- Added the Validate formula dimensions control. New definitions and built-in assemblies enable checks by default. A missing serialized flag defaults to false, preserving existing .plan assemblies; users can enable checks on legacy definitions after reviewing them.
- Values remain in SI; unit labels do not convert values. Mass dimensions, explicit conversion, and custom-unit definitions are intentionally deferred.
- Added five core regression tests covering built-in preset validity, incompatible addition, output-unit mismatch, common unit aliases, and backward-compatible deserialization/upgrading of legacy assemblies.
- Source commits: 7e0f701ca17f633d3723196db7cc79a33929cb7e, 8f7c6f04509e629c35d29363d4c24fce32e55c84, 9872e966b38b5b2581feb742223a65b1d25a35e1, 5d8095aaba48141bee1bc111ffe0937181cd0a31, and latest source commit 1719547137dfce9014c2a459cab24653ffe41f9c.
- Rust CI run 50400164218 was in progress when this note was written. Local Cargo build was unavailable because the container could not resolve github.com. The Windows package workflow is manual/tag-triggered under the current policy; no exact-revision Windows runtime result is available.
- Manual Windows regression should cover built-in outputs, failed Apply for incompatible formulas, legacy-project loading, toggling validation, save/reopen persistence, and unknown custom unit labels. See docs/REGRESSION_TEST_PLAN.md.

## 2026-12-09 — Configurable recovery preferences

- User confirmed Debian desktop access is available again and can run a quick manual test while implementation continues.
- Verified all workflows on latest pre-change main commit ababd05e5e112388bb7be55c5df0eaf2eb63b5c1: Rust CI 48199316051, Windows package 48199316079, Debian package 48199315976; all completed successfully.
- Implemented configurable recovery preferences: autosave enabled/disabled, quiet-period interval choices of 2/5/10/30/60 seconds, separate atomically persisted recovery-settings.json, validation and safe defaults, snapshot count and recovery folder diagnostics.
- Existing behavior remains the default (enabled, 2 seconds); disabling autosave does not remove existing recovery snapshots or suppress startup restore/discard.
- Added core tests for missing-file defaults, settings round-trip, invalid interval rejection, and preserving existing settings on invalid writes.
- Updated project context docs. Await CI results for this feature commit before claiming test/build success.

## 2026-12-09 — Windows feedback: crosshair control and vector PDF rendering

- User clarified that the manual test was performed on Windows, not Debian.
- Inspected app.rs: Preferences is an egui menu_button; the crosshair color control used color_edit_button_srgba(), which opens a nested popup and causes the parent Preferences menu to close on Windows.
- Replaced the nested popup with an inline nine-color palette. Each color is selected directly in the Preferences menu and the active color is visibly outlined.
- Confirmed the current PDF path is raster-only: PDFium renders each page at a fixed 1,600-pixel target width, then the app uploads the bitmap as an egui texture. This is not full-resolution vector display.
- Recorded a vector-native renderer as the next architectural priority. It must preserve page-space PDF object geometry and render paths/text at display scale, retain embedded images, handle transforms/clipping/transparency, and expose geometry independently for subsequent cursor snapping. A higher-DPI bitmap/tile cache is explicitly not considered a vector-rendering implementation.
- Commit: pending; CI and Windows package validation pending.


## 2026-12-09 — Vector PDF renderer implementation design

- Continued the user's request to replace rasterized PDF display with full-resolution vector rendering, with cursor snapping as the following feature.
- Inspected the active renderer in `app.rs`: PDFium renders each active page to a bitmap with a fixed 1,600-pixel target width; the UI displays that bitmap as an egui texture. The existing page-image coordinate extent is also used by measurement geometry, calibration, overlays, and hit testing.
- Confirmed the pinned `pdfium-render 0.9.6` API exposes page-object collections, vector path segments, text characters, and font glyph-outline paths. This is the foundation for a custom owned page-scene and egui vector painter. PDFium's standard page-render function itself remains bitmap based.
- Added `docs/PDF_RENDERER_DESIGN.md` specifying ordered page-object extraction, path and glyph outline painting, raster image resource handling, unsupported-feature fallback, coordinate compatibility, caching, fidelity checks, and the later snap-ready geometry index.
- No renderer code has been changed yet. The design explicitly requires an owned immutable scene, preserving PDF source order and the existing .plan coordinate model; incomplete feature coverage must use a visible/documented fallback rather than silently dropping PDF content.
- Source baseline: `0d6a4ac5b158a3db026240dcebb6f338eac30f95`. Documentation commit pending. Tests not run because this is design/documentation only.


## 2026-12-09 — Vector page-space model foundation

- Added `apps/plancrawler-desktop/src/pdf_vector.rs` and registered the module in `main.rs`.
- Introduced owned vector point/path command/stroke models, a reversible mapping from PDF page points (bottom-left origin) into the existing logical page-image coordinate space (top-left origin), and adaptive cubic Bézier tessellation.
- The model intentionally contains no borrowed PDFium handles, making it suitable for caching and reuse by a future snap index.
- Added four unit tests: PDF-to-logical corner mapping, round-trip coordinate conversion, rejection of invalid dimensions/non-finite points, and adaptive curve tessellation retaining exact endpoints.
- Renderer extraction and UI painting are not yet integrated; the existing fixed-width bitmap renderer remains active until the object extraction and fidelity fallback work is complete.
- Source parent: `84cc79629fbf8b3d39b49eb0a78289176dbfb04d`; code commit pending. CI not yet run.


## 2026-12-09 — Renderer foundation CI review

- Checked CI for `27228306e767e89f6c0b18ef36c7440e0db83e8b`: Windows x64 package succeeded (run `48410126980`); Debian 13 x86_64 package succeeded (run `48410127012`). Rust CI run `48410126996` failed at `cargo fmt --all --check` due to formatting in `pdf_vector.rs`; tests and Clippy were skipped. Applying the exact rustfmt changes and rerunning CI.
- Confirmed the new page-space model is registered in `main.rs`, but not yet connected to PDFium extraction or canvas painting. Existing renderer remains fixed-width raster. No claim of vector rendering or passing unit tests until the next CI run completes.
- API research reaffirmed the important object coverage: PDFium distinguishes path, text, image, shading, XObject form, and unsupported page objects. Shading/forms/unsupported content need faithful handling or a clearly visible fallback. Text extraction also needs exact font/glyph correspondence; Unicode character extraction alone is not sufficient to synthesize outlines safely.


## 2026-12-09 — Ordered PDF object inventory

- Confirmed `044944595a19334ed12f0a30dc17240c89707cbe` passes Rust CI (formatting, tests, Clippy), Windows x64 packaging, and Debian 13 x86_64 packaging.
- Implemented a real PDFium page-object inventory in the desktop renderer path. Each page load now walks `page.objects()` by index and captures each object's kind in source order, then renders the existing PDFium bitmap from that same page. The inventory is owned and survives the PDFium page borrow.
- Added pure unit tests for paint-order retention, per-kind counts, empty pages, and fallback classification. Shading, nested XObject forms, and unsupported objects are explicitly marked as requiring page-level fallback. The UI status explicitly notes that raster display remains active.
- No vector path geometry, text outlines, or viewport vector painting are integrated yet. No snap behavior or `.plan` coordinate changes were introduced. CI for this inventory commit is pending.


## 2026-12-09 — PDF source rendering architecture refinement

- User suggested referencing the existing PDF rather than manually redrawing it. Adopted this as the preferred architecture.
- Decision: PDFium remains the PDF interpreter and display renderer. PlanCrawler requests fresh renders of the original PDF at the resolution needed by the current viewport/zoom. Although PDFium returns a bitmap texture for the GPU, vector source instructions are re-rendered at the new resolution; the application does not enlarge its fixed 1,600-pixel preview.
- Large-sheet optimization: investigate clipped page rendering and viewport tiles with bounded caching. Do not assume the pinned PDFium API supports a clip rectangle until verified.
- Keep page-object inventory/extraction separate for cursor snapping. It must not become a second PDF painter and must not alter the visual source.
- Critical compatibility requirement: decouple stable logical page coordinates (used by existing .plan takeoffs and calibration) from the actual render bitmap dimensions before changing render resolution. Existing measurements and calibration must remain unchanged.
- CI review of main commit `29678c30b29a7f27d548243e2db73ccb235a04b4`: Windows package passed (run `48420537757`), Debian package passed (run `48420537823`), Rust CI failed only on one extra blank line in `pdf_vector.rs` (run `48420537845`); tests and Clippy were skipped.

## 2026-12-09 — Stable PDF page coordinates and renderer lint cleanup

- Checked CI for `de712edd4c159d3af1475aca6ab592bbb7904bf7`: Windows package and Debian 13 package passed; all 29 Rust tests and formatting passed. Clippy failed because the old `render_pdf_page` wrapper became unused after PDFium rendering was consolidated in the inventory-aware function.
- Removed the obsolete wrapper rather than suppressing dead-code lint.
- Split the texture cache dimensions into `logical_size` and `render_size`. They intentionally remain equal at the current legacy render resolution; calibration, pointer conversion, canvas sizing, and all takeoff/markup overlays now explicitly use `logical_size`. Actual bitmap dimensions are retained separately for the upcoming zoom-aware renderer.
- Added a regression test asserting that changing the bitmap render resolution does not change page-to-screen or screen-to-page mapping when the logical page extent is held constant.
- Updated PDF renderer design and project state. No zoom-aware rendering has been enabled yet; no `.plan` schema or stored geometry changed.
- Current branch remains `main`; CI for this follow-up is pending.


## 2026-12-09 — PDF coordinate refactor formatting correction

- CI for `fcbf82907279db9a1964b68384d041442b1db22c` stopped at `cargo fmt --all --check`; the only reported difference was rustfmt's preferred line wrapping for the Y-axis scale calculation after renaming the coordinate variable.
- Applied the exact rustfmt layout. Test and Clippy steps were skipped in that run; Windows and Debian package builds were still in progress at the time of this correction.


## 2026-12-09 — Render cache consistency and documentation verification

- Reviewed the current `main` documentation files: `docs/PDF_RENDERER_DESIGN.md`, `project_context/CURRENT_STATE.md`, `project_context/BACKLOG.md`, `project_context/conversations/SESSION_LOG.md`, `project_context/CONVERSATION_INDEX.md`, and `CHANGELOG.md` contain the renderer architecture and coordinate-separation work. Updated the backlog to mark logical/render coordinate separation complete and retain zoom-aware rendering, tiling, and snapping as pending.
- CI for `af32628976814e380d6ee45d3266f2777874b350`: Windows and Debian 13 package workflows passed; formatting and tests passed; Clippy failed because the local `render_size` was read but not yet used. Added a debug assertion that the cached render dimensions equal the uploaded texture dimensions; rerun CI pending.
- Current renderer still uses the legacy render resolution. Zoom-aware PDFium re-rendering and viewport tiles are not implemented. Original PDF remains the source of truth; logical coordinates remain unchanged.


## 2026-12-09 — PDF renderer CI correction and next implementation phase

- Checked CI for `a141d345f618aa27933404e2e6459fd642386648`: Windows package (run `48431334312`) and Debian 13 package (run `48431334323`) passed; Rust formatting and tests passed; Clippy (run `48431334280`) failed on use of deprecated `TextureHandle::size()` and two unnecessary casts in the new texture-dimension assertion.
- Corrected the assertion to use `TextureHandle::resolution()` and compare the `[usize; 2]` values directly. Follow-up CI is pending; no claim of Clippy success until that run completes.
- Next implementation phase: render the original PDF with PDFium at zoom-aware resolution buckets while preserving `logical_size` for all page geometry, calibration, pointer mapping, and overlays. Bound memory and invalidate cache on page/source changes. Defer tiles until the pinned PDFium clipping API is verified. Keep vector snapping as a separate page-object geometry pipeline.


## 2026-12-09 — Initial zoom-aware PDFium source rendering

- Added a canvas-resolution check after viewport layout. It derives a desired render width from logical page dimensions, available viewport size, view zoom, and egui physical-pixel scale.
- Added power-of-two render buckets with a 1,600-pixel baseline, 8,192-pixel dimension ceiling, and 32-million-pixel budget. Higher-resolution renders reopen and render the original PDF with PDFium; they do not enlarge the existing preview.
- `logical_size` is unchanged. Only `render_size` and the texture's render bucket change, so takeoff/calibration and overlays retain their existing page coordinate mapping.
- The previous texture is retained on render failure, and the failed bucket is remembered to avoid retrying on every frame. Added a pure test for bucket growth and memory bounds.
- This initial implementation is synchronous and whole-page. CI and Windows manual verification are pending; viewport tiles, asynchronous rendering, and vector snap candidates remain future work.


## 2026-12-09 — Zoom-aware PDF renderer CI verification and tile API research

- Final source commit: `01903dd2ed7587c6edae9ed766014c52a93d6e17` (`Track actual initial PDF texture width`). It follows the zoom-aware renderer implementation (`f1d1be13`) and fixes discovered bucket-selection, regression-test, formatting, and initial texture-width edge cases.
- CI passed on the final source commit: Rust formatting, 70 tests (4 AI, 35 core, 31 desktop), and Clippy (run `48432677665`); Debian 13 x86_64 package (run `48432677722`); Windows x64 package (run `48432677760`).
- Windows test package artifact: `PlanCrawler-Windows-x64-v0.1.0`, artifact ID `16349031060`, available from the Windows Actions run until 2027-01-08.
- The zoom-aware implementation derives physical render width from viewport size, zoom, and pixels-per-point; uses a 1,600-pixel baseline and bounded resolution buckets; caps dimensions at 8,192 and page textures at approximately 32 million pixels; preserves logical page coordinates; and retains the previous texture if an enhanced render fails. It is synchronous and whole-page, with one active texture.
- Confirmed the pinned `pdfium-render 0.9.6` APIs needed for viewport tiles: `PdfBitmap::empty()`, `PdfRenderConfig::set_origin()`, and `PdfPage::render_into_bitmap_with_config()`. A strip-sized bitmap can receive the corresponding clipped region. Next step is a pixel comparison between stitched strips and a full-page render, then visible-tile caching. Do not assume fidelity until that comparison passes.
- Manual Windows testing is still required for zoom sharpness, text/line fidelity, overlay alignment, calibration, pan/fit, and page switching. No manual runtime test has been performed by the assistant.


## 2026-12-09 — PDF renderer responsiveness work

- User reported that the zoom-aware PDF renderer worked but became laggy at times. Inspection identified synchronous whole-page high-resolution rendering in the egui frame loop and a page-object inventory scan performed during initial display rendering.
- Replaced synchronous zoom renders with a persistent background worker. Requests are debounced for 180 ms after the target resolution bucket settles; only one request is in flight; current texture remains visible; stale drawing/page results are ignored; worker signals egui to repaint when complete.
- Pixel conversion to RGBA now happens on the worker. GPU texture creation remains on the UI thread.
- Removed diagnostic page-object inventory traversal from the initial PDF display path. Snapping extraction will remain separate.
- Added an app-owned process-wide mutex around PDFium initialization, all document/page/render calls, and teardown. Each Pdfium instance is created and used on its own thread. Disabled pdfium-render's optional `thread_safe` feature rather than relying on its Send/Sync wrapper; native calls remain explicitly serialized by the app.
- Added a deterministic unit test for the zoom-settle debounce.
- Final source commit: `7a76f51bdf0dd92ccaf37d25da029bf2de39eea4`. CI passed: formatting, 71 tests (4 AI, 35 core, 32 desktop), Clippy (run `48438419437`); Debian 13 package (run `48438419428`); Windows x64 package (run `48438419458`). Windows artifact `PlanCrawler-Windows-x64-v0.1.0`, artifact ID `16350448950`, expires 2027-01-09. No manual responsiveness test has yet been performed.



## 2026-12-09 — Windows Import PDF crash mitigation

- User reported that Import PDF crashes the program on Windows after the background renderer was introduced.
- Code inspection found the UI initializes one Pdfium binding and the persistent render worker initializes a second independent binding. The app mutex serialized API calls, but did not remove the risk of overlapping PDFium binding/library lifetimes.
- Removed the render worker, its second Pdfium binding, request/result channels, and result polling. Restored zoom-resolution upgrades to the single UI-owned Pdfium instance. The 180 ms debounce, bounded resolution buckets, vector-source rendering, and PDFium API mutex remain.
- This is a conservative mitigation based on code-path analysis, not a reproduced crash diagnosis. CI and a Windows runtime Import PDF test are required before calling it fixed.
- Next architecture: a single PDFium owner that handles all PDFium commands asynchronously; do not create a second binding for rendering.


## 2026-12-09 — Windows PDF import hang/crash follow-up

- User clarified the failure sequence: after selecting the PDF and pressing Enter in the file picker, PlanCrawler hangs and eventually crashes; no drawing appears. The failure is therefore in the post-dialog import/display pipeline, before a successful page is shown.
- Re-inspected current main at f741d47d118040968d6834735d8a57a11f9aff84. The previous mitigation removed the second PDFium binding but did not fix the user's crash; no root cause is established.
- Found avoidable synchronous work in import_pdf(): after reading page count, it iterated every page and opened each page object to fetch width/height before creating the drawing. Removed that eager scan; page dimensions are read lazily by the existing active-page helper when needed.
- Added stage-by-stage append-only diagnostics to %TEMP%\\PlanCrawler-pdf-import.log (Windows) / the OS temporary directory on other platforms. Stages bracket PDFium open, page-count read, first-page open, page lookup, render, and bitmap conversion. Only operation names and non-sensitive numeric details are recorded; no file path or PDF content is logged.
- Rust formatting must be corrected as part of this commit. Prior f741d47d CI: Windows package succeeded (run 48441387462), Debian package succeeded (run 48441387357), Rust CI failed at cargo fmt --all --check (run 48441387457), so tests and Clippy were skipped.
- Current change is intended to remove unnecessary import work and produce actionable crash-stage evidence; it is not a verified fix. Windows runtime test remains outstanding. If it still crashes, the final log entry identifies the last PDFium operation reached.


### CI and package verification for the PDF import diagnostic change

- Final code commit: 34547256224ec5617ed2a22f6bdba52dfcc41a10. The first code commit f3af6ef218ee487cb8821e2b9e1c58879f223d99 removed the eager all-page dimension scan and added stage logging; commit 3454725 applied rustfmt output after CI caught formatting-only differences.
- Rust CI run 48443341133 passed cargo fmt --all --check, 71 tests (4 AI, 35 core, 32 desktop), and Clippy.
- Debian 13 package run 48443341208 passed.
- Windows x64 package run 48443341193 passed; artifact PlanCrawler-Windows-x64-v0.1.0, artifact ID 16352098995, expires 2027-01-09.
- The user's PDF has not been tested in the assistant environment. The change is not marked as a confirmed runtime fix. User should test the new Windows package; if the crash persists, share %TEMP%\\PlanCrawler-pdf-import.log. Do not share the PDF itself unless they choose to.


## 2026-12-10 — Analysis of user's repeated Windows PDF import crash

- User uploaded `PlanCrawler-pdf-import.log`. Both attempts were for a 45,491,858-byte PDF. Attempt 1 at 00:53:11 UTC and attempt 2 at 00:54:20 UTC each logged: import started, opening PDF, PDF opened, reading page count, page count read (58 pages). The log contains no later line. Source-derived evidence: the PDFium load and page-count call both returned successfully in both attempts.
- The existing import code next leaves a scope containing the `PdfDocument`; its destructor runs before drawing title/model creation. The first suspected native operation is therefore document close/destruction, but this remains a hypothesis because the old log did not bracket the drop.
- Added explicit log markers immediately before and after `drop(document)`, after import metadata completion, around Drawing model construction and project insertion, at thumbnail request, and before waiting for the PDFium mutex. Commit: `a97ce97cb8d03e810946bd4ee5382b0cb9d2ebac`.
- CI for that commit is pending at time of this note: Rust CI run `48630537096`, Windows package `48630536963`, Debian package `48630537200`. Do not claim a fix until CI and a Windows runtime import test pass.
- Next user test should use the Windows artifact from run `48630536963` once it completes. If it still crashes, share the newly generated `%TEMP%\\PlanCrawler-pdf-import.log`; its last line should isolate close/drop, drawing creation, thumbnail request, mutex wait, or render.


## 2026-12-10 — PDFium close-stage diagnosis and deterministic runtime pin

- User supplied a new Windows log after testing the build with explicit import-stage checkpoints. The latest attempt records PDF open, page-count read (58 pages), and `closing imported PDF | dropping PDFium document handle`; it contains no `import PDF closed` marker. The crash/hang is therefore localized to PDFium document destruction, before Drawing creation or thumbnail rendering.
- Rechecked dependency and packaging configuration. The workspace declared `pdfium-render 0.9.6` with Cargo's caret-compatible range and had no committed `Cargo.lock`, allowing newer compatible 0.9.x releases to resolve with different `pdfium_latest` binding levels. The Windows and Debian workflows also downloaded the moving `releases/latest` PDFium runtime (8206 at the time), so the binding/runtime pairing was nondeterministic.
- Updated the workspace dependency to exact `=0.9.6` (binding level 8125), pinned both package workflows to the immutable `chromium/8125` runtime archives, corrected rustfmt differences in `app.rs`, and updated Windows/Debian runtime notes and project handoff docs.
- This is a concrete compatibility correction based on source/config inspection, but it is not yet a confirmed fix for the native close crash. Require Rust formatting/tests/Clippy and both package workflows to pass, then ask the user to test the new Windows artifact against the same PDF. No Debian manual test has been performed.


## 2026-12-10 — PDF zoom crash and render memory ceiling

- User reports the PDF now imports/displays successfully, but the application crashes when zooming in.
- Reviewed `desired_pdf_render_width` and `maybe_request_page_texture_resolution` in `apps/plancrawler-desktop/src/app.rs`. Zoom causes a larger full-page PDFium bitmap to be rendered, converted to RGBA, and uploaded as an egui texture. The previous 32-million-pixel cap allowed about 128 MiB per RGBA-sized buffer, before counting the PDFium bitmap and GPU copy.
- Reduced the full-page zoom render budget to 8 million pixels (~32 MiB per RGBA buffer), retained the 8,192-pixel dimension ceiling, and removed the minimum-width fallback that could exceed the computed safe budget for unusual page aspect ratios. Adjusted the unit test to check the final pixel bound.
- The prior runtime-alignment commit `5d411d3d15bc93baf251246ec08debd2de8a9eed` passed Windows build, Debian build, and Rust CI. The zoom-memory change still needs its own CI run and user Windows test. Do not claim resolution until zoom is stable in the user's environment.


## 2026-12-11 — Disable PDFium rendering during zoom after repeated crashes

- User reports the program still crashes on both zoom in and zoom out after the prior 8-million-pixel cap. The cap therefore did not resolve the issue.
- Inspected the exact `main` implementation. Contrary to an earlier changelog/status claim, `maybe_request_page_texture_resolution()` synchronously invokes `render_pdf_page_at_size()` directly from the egui canvas frame after a debounce. This means every sufficiently large zoom bucket can reopen the PDF, render a full-page PDFium bitmap, convert it to RGBA, and upload a new texture on the UI thread.
- Removed the entire zoom-resolution request method, width-bucket calculation, debounce helper, zoom render cache fields, and associated unit tests. Zoom now only changes the existing page-to-screen transform and scales the current 1,600-pixel page texture. No PDFium operation occurs in response to zoom in/out.
- This is a deliberate stability fallback. It can make fine PDF details softer at high magnification. It is not yet confirmed fixed in the user's Windows runtime; CI and manual testing are required.
- Future fix: implement a single-owner PDFium command service for import, thumbnails, initial render, and visible-area tile renders. Do not initialize a second Pdfium binding or run native PDFium work inside the UI frame.


## 2026-12-11 — Vector-backed PDF viewport renderer

- User confirmed to proceed with replacing the fixed-resolution PDF preview with vector-backed PDF display.
- Rechecked main at baseline commit 07182cd4f8aab4c83b04dada4307c68571a549af. The active canvas still displayed a 1,600-pixel PDFium bitmap; the previous pdf_vector.rs module was only geometry foundations.
- Verified a limitation in the pinned pdfium-render 0.9.6 path-segment interface: it exposes segment types and destination points but not all cubic Bézier control points needed for faithful reconstruction. Do not approximate arbitrary curves from endpoints.
- Evaluated the pure-Rust zpdf pipeline. Its PdfDocument / interpret_page API produces an ordered display list, and zpdf-svg-export converts paths and glyph outlines to SVG while retaining embedded images as image elements. The exporter documents specific approximations for overprint, knockout groups, and soft-mask transfer functions; some shadings/patterns may be represented as images.
- Implemented in the desktop app: pinned zpdf = 0.23.0, zpdf-svg-export = 0.23.0, and resvg = 0.50.0; active page cache now retains SVG scene; canvas rasterizes only the visible viewport at device-pixel scale, bounded to 16 MP / 8,192 px per dimension; fixed 1,600-pixel texture is no longer the active canvas representation.
- Preserved the existing logical page extent independently of viewport texture dimensions so saved takeoffs and calibration continue using the same page-to-screen mapping.
- Added/updated renderer design, changelog, current state, backlog, and durable decisions. CI has not yet been run on the integration commit; manual Windows visual testing is still required. Do not claim renderer fidelity is validated until the user's real plan PDF is checked.


- Renderer follow-up: retained the parsed usvg vector tree in the page cache so pan/zoom rerenders do not reparse the SVG. Switched to the exporter's default white page background while leaving the area outside the PDF page transparent.


## 2026-12-11 — Move vector viewport rasterization off the UI thread

- User reports that the vector-rendered page appearance is now correct, but zooming and panning are too laggy.
- Inspected the active canvas path at commit `62c9916fb4cdd5eb7d628fa6fa6e17118734126c`. `ensure_vector_view_texture()` synchronously rasterized the complete SVG viewport, converted the pixmap to an RGBA image, and updated the egui texture inside the UI frame for each changed pan/zoom transform.
- Added a dedicated background worker that takes ownership of the parsed usvg tree. UI code submits viewport dimensions and transforms; the worker performs resvg rasterization and pixel-buffer creation.
- Added an 18 ms quiet-period coalescer that drains superseded transforms and renders only the latest queued view. Each result carries its VectorViewKey; results that no longer match the current view are discarded.
- The UI continues to show the last completed texture while a new view is being rendered. Only the UI thread updates egui textures. The vector worker does not create or call PDFium.
- A follow-up correctness adjustment clears the outstanding-request key when its result arrives even if the user has already navigated back to a previously displayed view.
- This implementation has not yet been built or tested by CI at the time of this log. It requires format, workspace tests, Clippy, Windows package, Debian package, and user Windows performance validation.
- If the app remains sluggish, profile the renderer and add viewport tile caching or an interaction-quality preview/settled-quality render strategy.


- Interaction preview refinement: store the viewport and page rectangles associated with each completed texture. While a new transform is rendering, reproject the previous texture through the current page transform, so the displayed drawing follows pan/zoom immediately and is replaced by the crisp matching vector frame when ready.


## 2026-12-11 — Reduce vector viewport CPU and memory pressure

- User feedback: background rendering improved pan/zoom responsiveness, but interaction remains somewhat laggy and the app appears resource-intensive.
- Source review found the worker's 18 ms quiet interval allowed relatively frequent full-viewport renders after short pauses. The viewport could allocate up to 16 MP (about 64 MiB for one RGBA buffer), with additional transfer/GPU storage, and pending-result polling requested repaint every 16 ms.
- Increased the worker quiet interval to 80 ms so continuous navigation mostly reprojects the previous completed texture and rasterizes after the view settles. Reduced the viewport budget to 8 MP / 6,144 px per dimension and throttled pending-result polling to 40 ms.
- This preserves the vector scene, crisp settled rendering, and stable takeoff coordinate mapping. It may trade a slightly longer settle delay and modest downsampling on very large/high-DPI viewports for lower CPU/memory pressure.
- The user has not yet tested this adjustment. If dense sheets still consume too many resources, implement bounded LRU viewport tiles with explicit memory eviction rather than lowering the page to a fixed-resolution bitmap.


## 2026-12-11 — Implement vector viewport tile caching

- User requested tile caching after reporting the background viewport renderer remained laggy and resource intensive.
- Replaced the full viewport render request/result pipeline with fixed 512 × 512 pixel vector tiles plus a one-pixel antialiasing gutter.
- Tile keys use page-local coordinates and a 1/8-octave quantized scale bucket. The worker owns a 32 MiB LRU of rendered RGBA tile buffers; the UI retains up to 32 off-screen GPU tile textures in addition to all currently visible tiles and evicts least-recently-used off-screen tiles first.
- Pan requests include only visible tiles not already uploaded or in flight. Cached tiles are reused when revisiting a region; nearby zoom levels can reuse a bucket with linear resampling.
- Kept the retained SVG tree, worker thread, 80 ms request coalescing, and logical page coordinate system unchanged. No PDFium calls were added to the worker.
- Validation status at commit time: source changes and documentation updated; CI compilation/tests and Windows visual/performance testing are pending. In particular, verify tile seams, edge clipping, rapid pan, zoom transitions, and cache memory behavior.


## 2026-12-11 — Vector tile cache CI verification and final tuning

- Final source commit: `1952c9362020096007860eaeb03bc284777c61c9` on `main`.
- Rust CI passed formatting, all workspace tests, and Clippy: run [48898494567](https://github.com/maizesclanker/PlanCrawler/actions/runs/48898494567).
- Windows x64 build/package passed: run [48898494462](https://github.com/maizesclanker/PlanCrawler/actions/runs/48898494462), artifact `PlanCrawler-Windows-x64-v0.1.0`.
- Debian 13 build/package passed: run [48898494507](https://github.com/maizesclanker/PlanCrawler/actions/runs/48898494507).
- Final cache tuning: worker-side RGBA LRU reduced to 32 MiB; GPU cache retains up to 12 off-screen tiles plus all tiles currently visible. New viewport tile requests are reprioritized ahead of stale off-screen work even while a batch is rendering.
- The Windows artifact is ready for manual testing. User validation is still required for dense-sheet pan/zoom responsiveness, CPU/RAM usage, tile seams, and page-edge clipping; automated build success does not establish runtime performance.


## 2026-12-15 — Visible-only PDF tile scheduling and zoom responsiveness

User reported that vector PDF rendering remained sluggish and asked whether rendering could be made faster or broken into smaller chunks limited to visible content.

Source inspection confirmed that the canvas already requests only 512 × 512 device-pixel tiles intersecting the visible viewport. However, the worker kept obsolete queued tiles from older zoom/pan requests after newer viewports arrived. It also traversed requests in row-major order, delaying the central area, and one-eighth-octave scale buckets caused frequent rerendering during wheel zoom.

Implemented on main:
- New complete viewport requests replace the worker's pending queue. A tile already rasterizing is allowed to finish, while pending work for abandoned viewports is discarded.
- Empty viewport requests cancel pending jobs when the page moves outside the visible canvas.
- Visible tile requests are sorted by distance to the viewport center, improving time-to-sharpness for the user's main viewing area.
- Scale bucketing changed from one-eighth octave to quarter octave, reducing new tile generations on small zoom changes; cached tiles remain linearly resampled between bucket boundaries.
- A set-based viewport comparison avoids needless queue submissions when tile priority order changes but the visible tile set is unchanged.
- Added unit tests for scale bucket reuse, latest-request replacement/deduplication, center-first ordering, and order-independent visible-set comparison.
- The previous complete viewport remains protected as a fallback preview while new tiles arrive; CPU cache remains 32 MiB and GPU cache retains up to 12 off-screen textures in addition to current/fallback visible tiles.

Commits:
- 429e6910ab606302c792284d649a0591043bc3d6 — latest-request scheduling, center-first priority, coarser scale buckets, and tests.
- 0177d161d18c7ce25de15b34a1b0d216bdac1f86 — cancel pending work when the page moves fully outside the viewport and compare fallback sets independent of ordering.

CI is running for the latest commit:
- Rust CI: https://github.com/maizesclanker/PlanCrawler/actions/runs/49673644775
- Windows x64 package: https://github.com/maizesclanker/PlanCrawler/actions/runs/49673644624
- Debian 13 package: https://github.com/maizesclanker/PlanCrawler/actions/runs/49673644640

Known next optimization candidate: each tile currently invokes resvg on the full retained SVG tree, with output clipped to the tile-sized pixmap. A page-space bounding-box index and scene culling could avoid visiting irrelevant objects for each tile, but this requires profiling and careful preservation of PDF paint order, clipping, masks, forms, and transparency. Do not claim the current tile implementation skips SVG node traversal outside each tile.


- Follow-up commit `d960a1dd4dc9a9b9d630c2162b013ff1da98aa3b` applies the rustfmt changes identified by the first CI run. Fresh checks for this commit are in progress: Rust CI run 49674029081, Windows build 49674028935, Debian build 49674029011.


## 2026-12-15 — Page-space SVG spatial culling for PDF tiles

User asked to continue with the recommendation to improve PDF rendering performance by indexing PDF objects and culling content outside each visible tile.

Implemented on `main`:
- Added `VectorSceneIndex`, constructed once on the background tile worker from the retained usvg tree.
- Uses a 256-unit page-space uniform grid. Each node is indexed using conservative layer and stroke bounds. Unknown or very large items use an overflow list and are checked conservatively.
- Stores stable child-index paths rather than raw pointers or cloned nodes. Tile queries gather candidate items, deduplicate them, and restore their original depth-first SVG paint order.
- Descends through transform-only groups to index child paths/images/text individually. Groups with opacity, clip paths, masks, filters, isolation, or non-normal blend modes stay intact as render units so resvg retains their compositing behavior.
- Each tile is rasterized by resvg from only its intersecting candidate nodes, rather than walking the full root SVG tree. The page-space coordinate system, PDFium import path, 512-pixel tile size, fallback preview, latest-request scheduler, and bounded tile caches remain in place.
- Preserved the 32 MiB worker CPU cache accounting.
- Added byte-for-byte pixel-equivalence tests against full-tree rendering on adjacent tiles. The fixture includes transformed paths, opacity groups, clipping groups, and a page background. Added a separate test that checks distant objects are excluded by spatial queries.

Commits:
- `b38511a38104d2dbae2f18680c651c2185336b93` — initial page-space spatial index and tile culling.
- `afb4976b6b70584278601ff7673013470164c8de` — bounded cache accounting, i64 cell-range arithmetic, and SVG test fixture delimiters.
- `051646707d8b6a305d569ab7880e24bbe88ede6f` — rustfmt correction.

CI for `051646707d8b6a305d569ab7880e24bbe88ede6f`:
- Rust CI (formatting, tests, Clippy): passed — https://github.com/maizesclanker/PlanCrawler/actions/runs/49678654237
- Debian 13 package: passed — https://github.com/maizesclanker/PlanCrawler/actions/runs/49678654227
- Windows x64 package: still running at the time of this note — https://github.com/maizesclanker/PlanCrawler/actions/runs/49678654175

The pixel-equivalence fixture passes in CI, but this is not a benchmark on the user's full construction PDF. Manual Windows testing remains required for performance, page fidelity, clipping, masks, filters, tile seams, and memory. The next measured step is to profile candidate counts and raster time on a dense plan set; then tune the grid size rather than guessing.

## 2026-12-15 — Eliminate PDF page-switch flashing

- User reported that the canvas visibly flashes as each new PDF page loads and asked about retaining cached pages.
- Root cause: `activate_page()` immediately set `page_texture = None`. The next canvas frame then painted the gray viewport while the new page's first vector tiles were still being produced.
- Added a transition preview: the outgoing page's cached tiles remain visible beneath the incoming page. Newly available tiles for the selected page are painted over the preview. The preview is released only after every tile intersecting the incoming visible viewport has arrived.
- Preserved the outgoing page's zoom and pan values with its cache, so the transition backdrop remains positioned correctly when switching away from a zoomed-in drawing.
- Added a two-entry LRU for recently visited inactive pages. Each cached page retains its parsed SVG scene/worker and last-visible viewport tiles; other inactive GPU tile textures are trimmed. The per-page worker RGBA LRU was reduced from 32 MiB to 16 MiB to bound the additional retained worker memory. Cache keys include drawing ID, page index, and source path.
- New/open/recovered project transitions and PDF relinking clear the page caches to avoid reusing stale scenes. The page interpreter and SVG export still execute synchronously on first load; asynchronous page interpretation remains a separate performance task.
- Commits: `f254fafeb240a2d2e32ed3cdaa098b9858b583eb` (initial cache implementation), `7cc3e4eaedb84197add3a685966e9b37f3eb8c48` (borrow/format adjustment), and `2bd6cb321146defc86258bcfe6846a129cd89e6c` (preserve preview view transform).
- CI for the latest source commit is pending. Manual Windows checks should cover switching to a never-visited page, rapid page changes while tiles are pending, revisiting cached pages, switching away from a zoomed view, and memory usage on a large multi-page plan set.

### Follow-up source revisions — 2026-12-15

- Added a page-cache queue-cancellation path: an inactive worker receives an empty tile request, its inactive GPU tile set is trimmed to the last visible viewport, and stale visible/request tracking is cleared so a revisit requests only the tiles it needs.
- A review found that cache hits also needed to restore each page's zoom and pan. The outgoing page's live transform is now saved before defaulting the incoming page to its initial fit view; a cached destination then restores its own saved transform.
- Latest source commit: `18f32062342caeb3ad60503e7f074a369e778b53`.
- Latest source CI runs: Rust `49683249531` passed formatting, all 75 tests, and Clippy; Debian `49683249542` built and uploaded `PlanCrawler-Debian13-x86_64-v0.1.0`; Windows `49683249570` built and uploaded `PlanCrawler-Windows-x64-v0.1.0`. Both artifacts expire 2027-01-15. Manual Windows runtime testing has not yet been performed.

## 2026-12-15 — Vector PDF object snapping and AutoCAD-style snap toolbar

- User asked to proceed with the first snapping milestone and put all snap controls in a small bar at the bottom of the screen, AutoCAD-style.
- Added `apps/plancrawler-desktop/src/pdf_snap.rs` with a reusable snap index built from retained SVG path geometry. The snap index is built on a separate worker and cached in the per-page texture cache.
- Resolved path transforms are applied before converting into the existing logical page coordinate extent, so object snapping does not depend on render tile resolution or zoom.
- Initial modes: endpoint; midpoint of line/quadratic/cubic path primitives; nearest point on adaptively flattened line/quadratic/cubic geometry; segment intersection; inferred center of circular contours; and quadrant points that occur on circular contours.
- The page-space point/segment index uses 128-unit uniform-grid cells, with a conservative overflow list for long segments. Intersection processing caps its nearby candidate list at 128 segments.
- Added a compact bottom bar with OSNAP master, END, MID, INT, NEA, CEN, QUAD toggles, plus index building/ready status. Cursor snap markers use different geometric symbols and a short mode label.
- Object snaps are used for takeoff/calibration clicks and pen input. Screen-pixel tolerance is converted to logical page units, so zoom does not change the snap radius. Existing Shift 45-degree constraints are applied before object-snap resolution.
- Tests added for endpoint/midpoint, transformed coordinates/logical scaling, intersection, nearest curve, circle center/quadrant recognition, and toggling. First CI run on `52b1f25` failed only at rustfmt; exact formatter adjustments and one unused helper removal were applied in `4c2d37b`.
- Current verification on `4c2d37b`: Rust CI `49686551300`, Windows package `49686551238`, and Debian package `49686551209` are running.
- Known initial-scope limits: no snapping to image contents or image bounds. Text glyphs emitted as vector paths are covered. Curve/arc nearest and intersections use an adaptive polyline approximation; circle centers/quadrants are identified from sampled circular contours.
- Manual Windows testing should cover each mode individually/together, dense linework and hatches, rotated/transformed objects, circles/arcs, multiple zoom values, Shift constraints, and page navigation.

### Final snap CI and layout corrections — 2026-12-15

- The snap strip is a full-width 30-point bottom panel, declared after the top bar but before the left/right docks. It uses the current egui `Panel::bottom(...).exact_size(30.0)` API.
- Fixed CI-discovered API issues (`TopBottomPanel` and `exact_height` are not part of this egui `Panel` version) and removed the unused `HashSet` import.
- Added midpoint candidates to the closing edge emitted by `PathSegment::Close`, with a dedicated closed-shape midpoint test.
- Circle center/quadrant candidate detection uses a sampled curve fit, so its regression test allows 0.5 logical page units of fitting error. This is well within the fixed 10-screen-point snap radius.
- Latest source commit: `bcab51cb6ee235fbecd38d948bc4860d5ffa862e`. Rust CI `49688841222` passed formatting, 82 tests, and Clippy; Debian package `49688841045` passed; Windows package `49688841192` is still running.


## 2026-12-17 — Arc drawing preview hides midpoint construction legs

- User confirmed the vector object snapping behavior works and requested that arc drawing show only the arc, rather than the two straight lines connecting its endpoints with the selected midpoint.
- Source inspection found the root cause: the cursor preview already expanded the three-point input into an arc, but the separate pending-overlay renderer drew the original click points as a straight polyline on top of it.
- Updated the pending overlay to use expanded arc geometry for completed arcs. A trailing midpoint without its following endpoint is treated as a control point and omitted from the static pending path; the cursor-driven preview continues to render the curve through it.
- Added desktop regression tests for completed arcs (no direct endpoint-to-midpoint legs) and incomplete midpoint input (no visible straight control leg).
- Source commit: `037a2d08a6292901433633897e89176da7131786`.
- Added the behavior to CHANGELOG, TAKEOFF_WORKFLOW, and the manual regression checklist.
- CI passed on source commit `037a2d08a6292901433633897e89176da7131786`: Rust formatting, all 84 workspace tests (4 AI, 35 core, 45 desktop), and Clippy passed; Windows x64 and Debian 13 package workflows both passed and uploaded v0.1.0 artifacts. Manual Windows verification remains required for linear arcs and arcs within area/perimeter shapes.


## 2026-12-17 — Roadmap review after snapping and arc-preview verification

- User asked for next-step recommendations and documentation updates.
- Checked the latest arc-preview source commit `037a2d08a6292901433633897e89176da7131786`: Rust CI passed formatting, 84 tests (4 AI, 35 core, 45 desktop), and Clippy. Windows x64 packaging passed (run 50164293521; artifact `PlanCrawler-Windows-x64-v0.1.0`); Debian 13 packaging passed (run 50164293501; artifact `PlanCrawler-Debian13-x86_64-v0.1.0`). Both artifacts expire 2027-01-16.
- The user has confirmed that initial PDF vector snapping works. The next validation gate is manual Windows testing on representative real construction drawings: arc-only preview and committed geometry, all snap modes, Shift constraints, PDF fidelity/zoom/page switching, scale alignment, and save/reopen.
- Recommended implementation order after field validation: (1) reusable, user-editable civil/site takeoff assemblies and formulas; (2) bid-ready CSV plus Excel summary/detail exports; (3) exact arc measurement/numeric precision tools if validation indicates the sampled geometry needs greater accuracy; (4) named multi-zone calibration/scale carryover; (5) advanced review and AI proposal workflows; (6) large-plan/release/accessibility/privacy hardening.
- Updated README, changelog, roadmap, manual regression plan, PDF renderer design, current state, backlog, decisions, and this session log. Removed stale references that described initial snapping/portable bundles as not yet implemented and updated CI state.


## 2026-12-17 — Universal W start/finish command and initial takeoff assemblies

- User requested that W commit each active takeoff/markup action and, when idle with a takeoff item selected, start a new drawing/linework action for that selected item.
- Added context-aware W routing: finish Linear, Area/Volume, and Perimeter measurements; commit Pen and revision-cloud markups; start the matching drawing tool from the selected item when idle. W does not prematurely finish two-point calibration. Pen input is suppressed until mouse-up after keyboard commit to avoid a duplicate second stroke.
- Added four shortcut-routing tests covering pending takeoff paths, pending markup actions, idle start behavior, and calibration protection.
- Proceeded with the previously recommended takeoff assembly milestone. Added `crates/plancrawler-core/src/assembly.rs` with a serializable formula AST (quantity, constants, parameters, arithmetic), validated parameter definitions/ranges, component units/waste, safe evaluation, and built-in templates for concrete slab, sidewalk, aggregate base, excavation, backfill, and curb/gutter.
- Project persistence now stores assembly definitions, item-to-assembly links, and per-item parameter overrides. Existing version-1 project JSON remains compatible via defaults; legacy projects can load with an empty template list.
- Added `Project::assembly_schedule()`, producing component-level base and waste-adjusted quantities from the existing calibrated schedule. Added tests for slab calculations, parameter overrides, invalid formulas, kind mismatch, and old project JSON.
- Desktop Takeoff panel now lets users select a compatible assembly for new or existing items, edit parameter overrides, and view component quantities. CSV export includes the base schedule plus assembly component rows. UI and export now surface formula calculation errors instead of silently omitting outputs.
- Source commits: W behavior `8c464c4`; assembly engine `672f13e`; model/persistence `0431d6a`; exports `6669d18`; model tests `cf9f38a`; desktop UI/export integration `c16fa44`; template cleanup `92d4b4a`; error reporting `9d92b54`.
- Latest source CI on `9d92b54` is pending: Rust run 50175191941, Windows run 50175191940, Debian run 50175191988. Do not claim passed until retrieved results confirm.
- Documentation updated: README, CHANGELOG, TAKEOFF_WORKFLOW, ROADMAP, REGRESSION_TEST_PLAN, CURRENT_STATE, BACKLOG, DECISIONS, and this conversation index/session log.
- Manual Windows validation should test W across all modes, repeated finish/start cycles, pen drag suppression, revision cloud cursor bounds, assembly presets/inputs, CSV exports, and save/reopen. The full formula editor and bid-ready Excel export remain planned.


### CI follow-up for W and takeoff assembly source — 2026-12-17

- Added explicit takeoff-kind-to-drawing-tool mapping tests for W: Linear -> Length, Area/Volume -> Area, Count -> Count (commit `90b1a18`).
- Rust CI on `90b1a180c4d027da86f027d1d6fb43888e92add8` passed formatting, Clippy, and 96 workspace tests (4 AI, 42 core, 50 desktop): https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116472
- Debian 13 x86_64 packaging passed and uploaded `PlanCrawler-Debian13-x86_64-v0.1.0` (run 50176116461; artifact expires 2027-01-16): https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116461
- Windows x64 package run 50176116459 is still running at the time of this note: https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116459
- Manual Windows tests remain outstanding for W repeated finish/start cycles, Pen stroke commit while held, revision-cloud completion, all assembly inputs/component quantities, and save/reopen.


### Repository continuation and CI verification — 2026-12-17

- Resumed from the latest `main` branch and reviewed the repository state, roadmap, current-state notes, backlog, arc-preview handoff, and assembly implementation.
- Confirmed the latest feature source commit `90b1a180c4d027da86f027d1d6fb43888e92add8` passed Rust formatting, Clippy, and all 96 workspace tests (4 AI, 42 core, 50 desktop): [Rust CI 50176116472](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116472).
- Confirmed both native packages completed successfully: [Windows x64 50176116459](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116459) and [Debian 13 x86_64 50176116461](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116461). Both artifacts are versioned `0.1.0` packages and expire 2027-01-16.
- Updated the regression plan, current-state summary, and backlog so they no longer describe the Windows build as pending.
- Manual Windows validation remains outstanding: context-aware W behavior, repeated finish/start, Pen and revision-cloud commits, assembly preset calculations/overrides, arc-only preview and committed geometry, OSNAP accuracy, and save/reopen.
- Next implementation milestone after field validation: a project-owned visual assembly-definition editor (create/copy/rename/delete templates; add/reorder components and parameters; configure safe formula trees, units, defaults, and bounds; validate and preview outputs). Then expand detailed CSV and Excel bid exports.
- Local source checkout/build was not available in this execution environment because outbound DNS resolution for `github.com` failed. No source-code change or local-build claim is made in this continuation; CI results above are the verified build evidence.


### Visual takeoff assembly editor — 2026-12-17

- Continued the PlanCrawler work from the current `main` branch and reviewed the existing assembly model, project persistence, takeoff UI, roadmap, and handoff notes.
- Added a project-level **Takeoff Assembly Editor**, opened from **Manage assemblies…** in the Takeoff Items panel.
- Added create actions for Linear, Area, Count, and Volume definitions; duplicate; inline rename; confirmed delete; editable geometry kind; parameter add/remove with label, unit, default, and optional bounds; component add/remove/reorder; component name/output-unit/waste settings; and a recursive formula builder for measured quantity, constants, parameter references, and arithmetic nodes.
- Assembly edits are staged in a draft and applied only after validation. Formula references and parameter bounds are validated, duplicate names are blocked, and existing per-item overrides are checked before applying. Deleting an assembly clears affected item links/overrides. Changing its measurement kind also unassigns incompatible linked items.
- The formula model remains the safe serializable AST in `plancrawler-core`; the UI does not execute user scripts. Parameter/output unit strings are labels and SI values remain the calculation basis. Formula preview, full dimensional algebra, unit conversion, and cross-project shared templates remain future work.
- Code commits: editor implementation `c2459054f49a09aa97de96dcfe6ae87bc4cd89ee`; component reorder boundary correction `d28b3c70bb9b7a338b44b956467436707ccf8185`; rustfmt correction `630bce961d34e686a5b7e5e74b17768179235121`.
- Initial Rust CI on the implementation commit reported rustfmt differences; tests and Clippy were skipped in that run. The formatter output was applied in the follow-up commit. The latest CI checks for `630bce9` are in progress: Rust 50194623502, Debian 50194623488, Windows 50194623406. Do not treat the editor as CI-verified until all three complete successfully.
- The local clone/build path remains unavailable in this execution environment because outbound DNS lookup for `github.com` failed previously. No local cargo build is claimed.
- Manual Windows validation to add: create/duplicate/rename/delete all supported assembly kinds; edit parameters/ranges; build nested formulas; add/remove/reorder components; confirm invalid formula and linked-override errors block Apply; verify delete/type-change detach behavior; save/reopen and verify component schedules/CSV.
- Next implementation focus after validation: formula sample preview and dimensional/unit-aware validation, then shared template-library exchange. Bid-ready per-measurement CSV and Excel workbook remain after that.



### Assembly formula preview and CI lint follow-up — 2026-12-17

- Added a live sample-quantity control to the Takeoff Assembly Editor. The preview evaluates every component formula using the sample measured quantity and assembly parameter defaults, and displays both base and waste-adjusted component quantities.
- Rust CI on the previous formatted editor revision `630bce961d34e686a5b7e5e74b17768179235121` passed rustfmt and the workspace test suite; Clippy then identified deprecated egui Id constructors, a collapsible conditional, and a needless indexed range loop. These were corrected in `8c780cca33da581b5bc0ecb6dc930f383efda5d9`.
- Latest commit workflows are running: Rust `50195264071`, Debian `50195264045`, Windows `50195263986`. The newest source revision is not yet marked fully verified.
- The formula preview uses default parameter values. Formula unit strings remain labels rather than conversion metadata; comprehensive dimensional validation and unit conversion are still planned.


## 2026-12-18 — Reduce GitHub Actions usage

- User asked to reduce the high Actions usage caused by the three workflows running on every push to `main`, including documentation-only commits.
- Updated Rust CI so pushes to `main` run formatting, workspace tests, and Clippy only when source/build/packaging/workflow paths change. Pull-request checks remain enabled without path filtering to avoid leaving required checks pending on documentation-only PRs. Added manual dispatch for Rust CI.
- Changed Windows x64 and Debian 13 package workflows from every-`main`-push triggers to manual dispatch plus pushed version tags matching `v*`.
- Added per-workflow/per-ref concurrency cancellation to all three workflows so superseded runs do not continue consuming runner time.
- Updated durable engineering decisions and current-state handoff notes. The three workflows and documentation were committed together atomically to avoid creating extra push-triggered workflow runs.
- Expected ongoing behavior: zero automatic runs for docs-only pushes; one Rust CI workflow for qualifying source/build pushes; platform packages only on demand or version tags. No application code changed.


## 2026-12-18 — Dimension tool, appearance themes, and automatic takeoff items

- User requested a Dimension tool, Dark/Light appearance switch under Preferences, matching bottom OSNAP colors, and automatic creation of a compatible takeoff item when a takeoff drawing tool is used without a valid active selection.
- Added persistent `PageMarkupGeometry::Dimension` with two page-space endpoints and an offset vector. The three-click tool captures first endpoint, second endpoint, then dimension-line position; it has a live preview, extension lines, arrowheads, and a calibrated value label. Independent X/Y calibration and Metric/Imperial display settings are honored. Uncalibrated pages clearly show page pixels.
- Dimensions have endpoint/offset edit handles and support selection, whole-object movement, translation, copy/paste, undo/redo, and project persistence. Core validation rejects non-finite or degenerate dimension geometry; old markup types remain compatible.
- Added Dark/Light theme choices and applies egui visuals from Preferences. Bottom OSNAP panel background/border and dimension label text/background follow the active theme.
- Added centralized tool-kind mapping and a unique-name generator. Linear/Perimeter use Linear, Area accepts Area/Volume, and Count uses Count. Missing or incompatible selections create/select a compatible item when a tool is activated and are checked again at first click. Pen, Rev cloud, and Dimension remain annotation-only.
- Added automated tests for tool mappings, unique item names, signed perpendicular offsets, dimension hit-testing/handles, and translation. Updated README, changelog, workflow documentation, manual regression plan, roadmap, current state, backlog, and decisions. Rust CI and Windows UI validation remain pending.


## 2026-12-18 — Fix theme-aware dimension label compile error

- User reported that Rust CI failed again after the formatting correction.
- Inspected Rust CI run [50369918967](https://github.com/maizesclanker/PlanCrawler/actions/runs/50369918967): formatting passed; workspace tests stopped during compilation; Clippy was skipped.
- Root cause: `painter.ctx().style()` no longer exists in the pinned egui 0.38.1 API. The compiler reports E0599 at `apps/plancrawler-desktop/src/app.rs:6420`.
- Replaced it with `painter.ctx().global_style().visuals.clone()`, which reads visuals from the currently active style and preserves Light/Dark label contrast.
- Updated CHANGELOG and CURRENT_STATE. The replacement CI run is the verification gate; no tests or Clippy result is claimed until it completes.


## 2026-12-18 — Editable keyboard shortcuts and Escape-to-Select behavior

- User requested Escape default to Pan/Selection, plus a Preferences key-binding editor allowing any existing binding to be redefined; asked for regression review and next-step recommendations.
- Replaced hard-coded keyboard checks with a centralized `ShortcutAction` and per-user `KeyBinding` registry. Included project, edit, page-navigation, fit-page, tool, W, and A actions; added Dimension as optionally bindable.
- Added Preferences → Keyboard shortcuts window. Each action can capture a new key/modifier combination, be cleared/unbound, or restored to defaults. Ctrl/Cmd, Shift, and Alt are supported; capture suspends normal shortcuts. Conflicting bindings are rejected, except Area and arc midpoint which deliberately share A with mutually exclusive context rules.
- Bindings persist to `keyboard-shortcuts.tsv` in the per-user PlanCrawler application-data folder. Existing projects and recovery snapshots are unaffected.
- Escape now cancels active pending geometry/editing, clears current selection, and sets the tool to Select/Pan. The previous V Select shortcut remains.
- Added regression tests for Escape default, stable action IDs, saving/loading custom and cleared bindings, and conflict behavior. Added detailed manual checks for active drawing, input focus, capture/reassignment, collisions, reset, and restart persistence.
- Implementation commit pending Rust formatting/tests/Clippy and packaged Windows validation.


## 2026-12-18 — Keyboard shortcuts CI verification and Windows package

- Final application-source revision for the editable shortcut feature is `f9a531c5ff68633bd7cabfe54a2086094637ec63`. Follow-up safety guard: the keyboard shortcut editor window suppresses all underlying application shortcuts while it is open, so captured keys cannot accidentally invoke canvas commands.
- Rust CI run [50385254253](https://github.com/maizesclanker/PlanCrawler/actions/runs/50385254253) completed successfully: formatting passed, all 105 workspace tests passed (4 AI, 42 core, 59 desktop), and Clippy passed with warnings denied.
- The first run of this implementation stopped at formatting only; rustfmt corrections were applied before the final successful run. The intermediate run was cancelled when the focus guard was added.
- A Windows-only package build has been triggered from the same application source on temporary branch `build/windows-keybindings-2026-12-18`; run [50385746468](https://github.com/maizesclanker/PlanCrawler/actions/runs/50385746468). Only the workflow trigger differs on that branch. It does not modify `main` or start Debian packaging.
- Windows package build and manual interaction testing remain pending. Use the regression plan to test Escape, key capture, conflicts, modifiers, persistence, reset, and focus guards.
