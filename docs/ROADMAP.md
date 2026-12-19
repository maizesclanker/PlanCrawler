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
- [x] Keyboard shortcuts for project commands, measurement editing, page navigation, and tool selection; Preferences now supports per-user rebinding, clearing, reset-to-defaults, and optional Dimension assignment, with Escape returning to Pan/Selection.
- [x] Context-aware **W** command: commit pending takeoff/markup actions; when idle, start the drawing tool matching the selected takeoff item.
- [x] Standard engineering and architectural page-scale presets (engineering 1" = 5' through 200'; architectural 1/16" through 3") calculated from the PDF page dimensions.
- [x] Custom scale calibration from a user-drawn reference length, with X-axis, Y-axis, or both-axis selection (both enabled by default).
- [x] Independent X/Y scale factors in geometry calculations, including line, perimeter, area, and volume measurements.
- [x] Basic freehand pen and rectangular revision-cloud markups with selectable colors.
- [x] Calibrated Dimension annotation tool with metric/imperial labels, live placement preview, editable endpoints/offset, and persistence.
- [x] Dark/Light appearance preference; bottom OSNAP toolbar follows the active theme.
- [x] Linear, Area/Volume, Perimeter, and Count tools automatically create a compatible takeoff item when selection is missing or incompatible.
- [x] Drawing annotations persist separately from quantity takeoff geometry and are included in page markup copy/paste, clear, undo, and redo.
- [x] Per-object line and fill styling with persisted appearance settings and undo/redo.
- [ ] Multiple calibration zones per page, named scale regions, and scale carryover controls.
- [x] Initial reusable takeoff assembly model in `plancrawler-core`, with validated formula trees, parameter definitions/defaults, per-item overrides, and component outputs.
- [x] First civil/site assembly presets: concrete slab, sidewalk, curb/gutter, aggregate base, excavation, and backfill; component waste and SI-unit quantity rollups appear in the takeoff panel and CSV export.
- [x] Project-level visual assembly editor: create, duplicate, rename, and delete definitions; manage parameter defaults/bounds; add, edit, remove, and reorder output components; build validated recursive formulas from quantities, constants, parameters, and arithmetic.
- [x] Live sample-quantity formula preview showing component base and waste-adjusted outputs using default parameter values.
- [x] Initial dimensional validation for recognized length, area, volume, mass, count, and dimensionless labels: addition/subtraction compatibility, multiplication/division propagation, and component-output checks. New definitions and built-in templates enable checks by default; older saved definitions remain compatible until upgraded.
- [x] Initial SI-backed conversion for recognized metric/US customary units, construction estimating aliases, common density units, and mass-per-count inputs; parameters convert to SI and outputs convert to their declared units.
- [ ] Expand unit coverage, custom unit definitions, and conversion testing; build a shared assembly template library that can be reused across projects.
- [ ] Expand assembly coverage (curb variants, footings, granular excavation/backfill factors, erosion-control and traffic-control bid items) and add more formula operators/input types where required by validated use cases.
- [x] CSV export includes base takeoff schedule rows and assigned assembly component quantities.
- [ ] CSV export for detailed per-measurement takeoff data, drawing/page references, configurable grouping, and richer estimate fields.
- [x] Excel (.xlsx) estimate workbook export: Estimate Summary, per-measurement drawing/page detail, assembly component detail, and consolidated Materials Summary. Uses the active metric/imperial preference, waste-adjusted totals, and explicit unscaled-measurement warnings.
- [ ] Export options for metric/imperial presentation, selected takeoff items, and drawing/page grouping.
- [x] Portable project asset packaging and missing-file repair (validated project bundle import/export and PDF relinking).

## Plan review — 0.3.x

- [ ] Text search, text selection, and drawing metadata extraction.
- [ ] Annotation layers, visibility controls, comments, callouts, stamps, arrows, and text boxes.
- [ ] Markup selection, move/resize, and richer cloud/shape tools.
- [x] Initial PDF-vector object snapping (endpoint, midpoint, intersection, nearest, circle/arc center, quadrant) and Shift orthogonal/45-degree constraints.
- [ ] Numeric/dimension-aware precision input, offsets, and more advanced geometry constraints.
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

## Recommended development sequence — reviewed 2026-12-17

1. **Field validation of the current drawing/takeoff foundation.** Use the latest Windows build on representative civil/site plans. Verify PDF visual fidelity and navigation, each OSNAP mode, Shift constraints, arc-only preview/committed geometry, scale alignment, and save/reopen. Capture reproducible failures before extending the geometry engine.
2. **Strengthen takeoff assemblies.** The core formula engine, first six civil/site presets, per-item parameters, component schedules, CSV component rows, visual editor, dimensional checks, and initial SI-backed unit conversion are implemented. Next expand custom-unit workflows, add more construction-specific assemblies, and build a project-independent template library.
3. **Bid-ready exports.** Expand CSV and add an Excel workbook with an estimate summary plus detailed measurement records, drawing/page references, units, waste-adjusted totals, uncalibrated-item warnings, and configurable metric/imperial presentation.
4. **Geometry and input precision.** Preserve exact circular-arc parameters rather than relying only on tessellated display points if measurement-accuracy tests show a need; add numeric length/angle entry, offsets/parallel geometry, and dimension-aware snap constraints. Keep display zoom separate from measurement coordinates.
5. **Scale-region workflow.** Add multiple named calibration zones per page and explicit region/scale carryover, with clear handling for measurements that cross region boundaries.
6. **Plan-review productivity.** Add text search/selection, annotation layers and visibility, callouts/text/arrows/stamps, bookmarks/hyperlinks, and revision comparison.
7. **AI-assisted workflows.** Add proposal review/edit/approval UI, image tiling, OCR/legend and symbol assistance, cross-sheet context, and a local provider adapter only after a human-verified evaluation set is established.
8. **Release readiness.** Continue large-plan performance/fidelity testing, accessibility/keyboard workflows, security/privacy review, signed installers, and documented migration/recovery procedures.

The current implementation already includes a vector-backed PDF viewport renderer, tile caching/spatial culling, initial path-based object snaps, and portable project bundles. Their remaining work is validation and targeted refinement, not initial implementation. See [the PDF renderer design](PDF_RENDERER_DESIGN.md) and [the manual regression plan](REGRESSION_TEST_PLAN.md).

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
