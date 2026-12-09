# Roadmap

The roadmap is directional; milestones will change as users test the application on real drawing sets.

## Foundation — 0.1.x

- [x] Rust workspace and separated core / desktop / AI crates.
- [x] PDF page import and rendering through PDFium.
- [x] Per-page manual scale calibration.
- [x] Linear, area, and count tools in the desktop app.
- [x] Core geometry for polyline and volume calculations.
- [x] Color-coded takeoff items, waste factors, and quantity rollups.
- [x] Versioned JSON project persistence.
- [x] OpenAI Responses provider interface and structured proposal output.
- [x] CI, architecture notes, user workflow, AI integration notes, and changelog.

## Drawing review and takeoff — 0.2.x

- [x] Pan, zoom, and fit-to-page controls.
- [x] Multi-segment linear paths and closed perimeter takeoff.
- [x] Measurement selection, deletion, undo, and redo.
- [x] Metric and imperial quantity display.
- [x] Volume item depth editor in the desktop UI.
- [x] Toggleable PDF page list with page renaming and page-level markup copy/paste.
- [x] Preferences menu for metric/imperial quantity display.
- [x] New-project confirmation dialog.
- [x] Windows release builds use the GUI subsystem (no blank console window).
- [x] Page thumbnails in the drawing page list.
- [x] Keyboard shortcuts for project commands, measurement editing, page navigation, and tool selection.
- [x] Standard engineering and architectural page-scale presets (engineering 1" = 5' through 200'; architectural 1/16" through 3") calculated from the PDF page dimensions.
- [x] Custom scale calibration from a user-drawn reference length, with X-axis, Y-axis, or both-axis selection (both enabled by default).
- [x] Independent X/Y scale factors in geometry calculations, including line, perimeter, area, and volume measurements.
- [x] Basic freehand pen and rectangular revision-cloud markups with selectable colors.
- [x] Drawing annotations persist separately from quantity takeoff geometry and are included in page markup copy/paste, clear, undo, and redo.
- [x] Per-object line and fill styling with persisted appearance settings and undo/redo.
- [ ] Multiple calibration zones per page, named scale regions, and scale carryover controls.
- [ ] Takeoff assemblies for concrete slabs, sidewalks, curb, footings, aggregate base, excavation, and other civil/site scopes.
- [ ] Assembly components, editable thickness/depth, waste factors, and formula-driven quantity rollups.
- [ ] CSV export for summary schedules and detailed per-measurement takeoff data.
- [ ] Excel (.xlsx) workbook export with a bid summary sheet, detailed measurement sheet(s), drawing/page references, units, waste-adjusted totals, and unscaled-item warnings.
- [ ] Export options for metric/imperial presentation, selected takeoff items, and drawing/page grouping.
- [ ] Portable project asset packaging and missing-file repair.

## Plan review — 0.3.x

- [ ] Text search, text selection, and drawing metadata extraction.
- [ ] Annotation layers, visibility controls, comments, callouts, stamps, arrows, and text boxes.
- [ ] Markup selection, move/resize, and richer cloud/shape tools.
- [ ] Snapping, orthogonal constraints, and precision input.
- [ ] Revision overlay and drawing comparison.
- [ ] Bookmarks, hyperlinks, and sheet sets.

## AI-assisted takeoff — 0.4.x

- [ ] Desktop proposal review and point editing before approval.
- [ ] Image tiling and region-specific model prompts.
- [ ] OCR and schedule/legend extraction.
- [ ] Symbol detection and repeated-count assistance.
- [ ] Drawing classification and cross-sheet context.
- [ ] Local model adapter and documented provider capability contract.
- [ ] Human-verified evaluation set and regression metrics.

## Delivery priority

0. Replace fixed-resolution PDF page textures with the vector/hybrid page-scene renderer defined in [PDF_RENDERER_DESIGN.md](PDF_RENDERER_DESIGN.md); preserve existing .plan coordinates and use the scene geometry for the subsequent PDF snap feature.

0. Replace the fixed 1,600-pixel raster PDF page display with a vector-native PDF renderer that preserves source page coordinates and object geometry; then build PDF vector-point snapping on that shared geometry model.

1. Complete and field-test page scaling and basic markup tools on real civil/site plan sets.
2. Implement takeoff assemblies for concrete, curb, aggregate base, footings, and excavation.
3. Deliver bid-ready Excel and CSV exports, including both summary and detailed measurement schedules.
4. Add precision tools, advanced review/markup capabilities, and revision comparison.
5. Complete portability, stability, packaging, and release readiness.

## Production readiness — 1.0

- [x] Stable project format gate and integrity validation for the current schema; explicit migration dispatcher is in place.
- [x] Portable project bundle directory format with PDF asset packaging and validated import/export.
- [ ] Signed Windows/macOS installers and Linux packages.
- [x] Initial crash recovery snapshots: debounced autosave, explicit startup restore/discard, atomic writes, five-snapshot retention, and separation from primary `.plan` files.
- [x] Add configurable recovery autosave intervals, enable/disable control, and basic diagnostics.
- [ ] Add manual backup/export controls, richer recovery diagnostics, and recovery snapshot browsing.
- [ ] Accessibility and keyboard-first workflows.
- [ ] Performance testing on large multi-sheet plan sets.
- [ ] Security and privacy review for AI providers and project storage.
- [ ] User documentation and contribution/release process.
