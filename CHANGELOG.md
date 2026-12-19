## Unreleased

- Added **Export estimate workbook (Excel)** to the File menu. The `.xlsx` workbook contains an Estimate Summary, one row per drawing measurement with drawing/PDF/page references and calibrated quantities, an Assembly Component Detail sheet, and a consolidated Materials Summary grouped by component and output unit. It follows the current metric/imperial quantity preference, includes item/component waste, and flags unscaled measurements rather than inventing quantities. The existing CSV export is unchanged. Rust CI and Windows manual verification for this feature are pending.

- Added SI-backed unit conversion to takeoff assemblies. Recognized parameter values, defaults, overrides, and bounds are interpreted in the declared input unit and converted to SI before formula evaluation; recognized component results are converted from SI into the declared output unit. Added common metric/US customary length, area, volume, mass, count, density, mass-per-area, and mass-per-count units, including LF/SF/CY, gallons, pounds, and US short tons. New assemblies enable conversion by default; older serialized assemblies default to conversion off for backward compatibility. Unknown/custom unit labels remain unconverted.

- Added opt-in dimensional validation for takeoff assembly formulas. Recognized metric, imperial, and common construction labels are assigned length, area, volume, count, or dimensionless types; addition/subtraction require matching types, multiplication/division propagate dimensions, and recognized component output units are checked. New definitions and built-in templates enable validation by default. Older saved assemblies default to the previous permissive behavior and can be upgraded in the editor. Unit labels classify dimensions only; numeric values remain SI-based and are not converted.

- Added a Preferences keyboard-shortcut editor covering project, editing, navigation, takeoff, markup, and tool commands. Users can capture new keys/modifier combinations, clear bindings, and restore defaults; changes persist in the per-user application data folder. Escape now cancels pending work and activates the Pan/Selection tool by default. Dimension can be assigned a shortcut; the existing context-sensitive A behavior is retained.
- Fixed theme-aware dimension labels to read the active egui style through `Context::global_style()` (compatible with the pinned egui 0.38 API).
- Added a three-click **Dimension** markup tool with calibrated metric/imperial length labels, extension lines, arrowheads, live preview, selection, endpoint/offset handles, copy/paste, and project persistence. Uncalibrated pages show page-pixel lengths.
- Added Dark and Light appearance choices under Preferences. The bottom OSNAP bar now uses the active theme's panel surface, border, button, and text styling.
- Takeoff drawing tools (Linear, Area/Volume, Perimeter, and Count) now automatically create and select a uniquely named compatible takeoff item when the active selection is missing or the wrong kind. Annotation-only tools do not create quantity items.

- Added a universal **W** drawing command: commits pending linear/area/perimeter takeoffs and pen/revision-cloud markups; when idle, starts the drawing tool that matches the selected takeoff item.
- Added reusable takeoff assemblies with validated formula trees, per-item parameter overrides, built-in civil/site templates, component quantity schedules, and component rows in CSV export.
- Added a project-level visual Takeoff Assembly Editor with create, duplicate, rename, confirmed delete, editable parameter defaults/bounds, component add/remove/reordering, waste settings, and a recursive formula builder with a live sample-quantity preview. Draft changes are validated before applying; deleting an assembly or changing its measurement kind safely unassigns affected items.

- Fixed arc drawing previews so completed arcs render as curves without the two straight midpoint construction legs. An unfinished midpoint is treated as a control point for the live cursor preview, not a path segment.

- Added bounded vector viewport tile caching: 512 px tiles are reused while panning, scale-bucketed tiles can be reused across small zoom changes, and CPU/GPU LRU budgets bound memory use.

- Moved vector tile rasterization and pixel-buffer generation to a dedicated background worker. Requests are coalesced and reprioritized toward the newest visible tile set; cached tiles are reused during pan and at nearby zoom scales.
- Bounded renderer memory with a 32 MiB worker-side RGBA tile LRU and a GPU cache retaining up to 12 off-screen textures in addition to all currently visible tiles.

- Replaced the active fixed-resolution PDF page preview with a vector-backed page scene. PlanCrawler now interprets PDF content into SVG paths and glyph outlines, keeps embedded raster images as images, and rasterizes only the visible viewport at the current physical display resolution. Zoom and pan no longer enlarge the fixed 1,600-pixel page bitmap. The existing logical page extent remains stable for saved takeoffs and calibration; PDFium remains available for thumbnail/compatibility tasks.


- Removed diagnostic page-object scanning from initial PDF display and serialized PDFium native calls with an app-owned mutex. Zoom-triggered rendering is currently disabled after repeatable crashes; zoom scales the cached page texture.

- Added zoom-aware PDFium re-rendering from the original PDF with bounded resolution buckets, a page-texture memory ceiling, and stable logical coordinates.

- Added bounded zoom-aware PDFium re-rendering from the original PDF, with stable logical page coordinates, power-of-two resolution buckets, and a render memory ceiling.

- Corrected the PDF texture-dimension consistency assertion to use egui's current `resolution()` API without redundant casts.

- Added a stable logical page coordinate extent separate from PDF render bitmap dimensions, protecting takeoff/calibration mapping as higher-resolution PDF rendering is introduced.

- Separated stable logical page coordinates from PDF render bitmap dimensions in the desktop texture cache, with a regression test to protect takeoff/calibration alignment as higher-resolution rendering is introduced.
- Removed an obsolete PDF rendering helper identified by Clippy.

- Added Preferences controls for recovery autosave enable/disable and quiet-period intervals (2, 5, 10, 30, or 60 seconds).
- Persisted recovery preferences separately from projects using atomic writes; invalid settings are rejected and defaults are used with a visible status warning.
- Added recovery snapshot count and storage-folder diagnostics.

## [Unreleased]

### Added
- Centralized project schema-version gate and integrity validation before load/save, rejecting invalid references, geometry, scales, and style data without overwriting valid project files.
- Drawing-source repair: resolve relative PDF references beside a moved project file and relink missing PDFs after validating the replacement page count.
- Debounced recovery snapshots stored separately from `.plan` files, with atomic writes, five-snapshot retention, and an explicit startup restore/discard prompt. Restoring never overwrites the primary project file.
- Automated tests for recovery restoration, primary-file preservation, corrupt and unsupported project data, failed writes, and snapshot retention.
- Arc-midpoint drawing input using the **A** key for curved path, area, and perimeter segments.
- View menu controls for showing or hiding toolbar groups.
- Crosshair color and line-weight preferences; cursor choices are shown directly in Preferences.
- Versioned Linux and Windows package filenames derived from the workspace version.
- Combined Takeoff Items and Properties in a single resizable right-side tab dock, with draggable tab reordering and independent native OS-level float/redock windows.
- Per-object appearance controls in the right panel: solid/dashed/dotted line type, line weight, line color and opacity, plus fill color and opacity for closed shapes; edits persist and support undo/redo.
- Optimized takeoff schedule aggregation to index page scales and group measurements once per schedule calculation, avoiding repeated nested drawing/measurement scans.
- Reduced per-frame measurement rendering lookup work by indexing takeoff item colors once per canvas paint.
- Windows x64 desktop packaging workflow that builds the native app and bundles the matching PDFium runtime.
- Windows test-build instructions and packaging notes.
- Drawing canvas fit, zoom, and drag-to-pan controls.
- Multi-segment linear paths, closed perimeter takeoff, and volume depth entry.
- Measurement selection, deletion, undo, and redo.
- Metric and imperial quantity display with SI-based stored calculations.
- Geometry and UI-helper regression tests.
- A toggleable PDF page list with page renaming, takeoff-markup copy/paste, and clearing.
- A top-level Preferences menu for metric/imperial quantity display.
- A confirmation dialog before creating a new project.
- Windows release builds without an attached console window.
- Calibration distance input and calibration status now follow the Metric/Imperial preference while storing scale values in meters.
- Cached low-resolution PDF page thumbnails in the drawing list.
- Keyboard shortcuts for project commands, takeoff editing, page navigation, and tool selection.
- Middle-mouse drag to pan and mouse-wheel zoom around the cursor in all tool modes.
- Standard engineering and architectural page-scale presets based on PDF page dimensions.
- Custom drawn-length calibration with X-axis, Y-axis, or both-axis selection.
- Independent horizontal and vertical scale calculations for linear, perimeter, area, and volume takeoff.
- Freehand pen and revision-cloud drawing markups with selectable colors, persistent storage, page copy/paste, and undo/redo.
- Live revision-cloud size preview, live custom-scale calibration line and dimension preview, and cursor previews for takeoff drawing tools.
- Unified selection for takeoff and annotation overlays, including whole-element dragging, draggable point handles, point insertion/removal, and revision-cloud corner resizing.
- Shift angle snapping to orthogonal and 45-degree directions, calculated in calibrated page coordinates and honoring independent X/Y scale.
- Double-click vector insertion and right-click vector-point removal through the canvas context menu.
- Top-level File and Edit menus, selected-object cut/copy/paste shortcuts, and takeoff schedule CSV export.
- Undo/redo support for moved elements and vector-point edits.
- Excel (.xlsx) summary and detailed takeoff workbooks, plus CSV export, added to the roadmap with bid-ready column and quantity requirements.

### Changed
- Imperial units are now the default quantity and calibration input system.
- The main branch is the active development branch; the 0.1.0 foundation is merged.
- Linear takeoff now accepts both open paths and closed polygon perimeters.


All notable changes to PlanCrawler are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0), and this project follows semantic versioning once public releases begin.

## [Unreleased]

### Added
- Portable project bundle export/import: self-contained project folder, referenced PDF copies, manifest validation, safe relative paths, and no-overwrite import behavior.
- Explicit project authorship statement: 100% clanker-coded.

### Security
- Bundle import rejects symbolic links, path traversal, mismatched drawing metadata, missing assets, and unexpected PDF sizes.

## [0.1.0] - 2026-12-01

### Added
- Rust workspace with independent core, AI-provider, and native desktop crates.
- Project, drawing, page, takeoff item, measurement, and page-scale domain types.
- Linear, polyline, polygon-area, count, and volume quantity calculations in the core geometry module.
- JSON project persistence with schema versioning and temporary-file replacement.
- Native PDF import and page rendering through PDFium.
- Per-page scale calibration and on-page line, area, and count tools.
- Color-coded measurement overlays, takeoff item waste factors, and quantity rollups.
- Provider interface and OpenAI Responses API integration using image input and strict JSON-schema output.
- Architecture, takeoff workflow, AI integration, roadmap, contribution, and setup documentation.
- GitHub Actions workflow for formatting, tests, and Clippy.

### Notes
- The first desktop workflow currently uses metric quantities.
- PDFium is a separate native runtime dependency and must be installed or packaged with the desktop application.
- AI-generated measurements are not automatically committed to a project; human review is required.

- Added a **Float** control to the Drawings panel, allowing it to detach into an independent native OS window and dock back into the main workspace.

- Reduced synchronous PDF import work by deferring per-page dimension reads until needed, and added non-sensitive PDFium stage diagnostics to the OS temporary directory to isolate native import/render failures.

## Unreleased

- Reduced the maximum full-page PDF zoom render to 8 million pixels to lower peak memory use during PDFium bitmap rendering and egui texture upload.
- Kept zoom render dimensions within both pixel and maximum-dimension bounds, including unusually tall PDF pages.


- Disabled zoom-triggered PDFium rendering after repeated Windows zoom-in/zoom-out crashes. Zoom now scales the already-loaded 1,600-pixel preview without reopening or rerendering the PDF; high-zoom sharpness is temporarily reduced pending a single-owner tiled renderer.
