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
- [ ] Multiple calibration zones per page and scale carryover controls.
- [ ] Takeoff assemblies, depth/thickness editor, and formula-driven quantities.
- [ ] CSV and Excel schedule export.
- [ ] Portable project asset packaging and missing-file repair.

## Plan review — 0.3.x

- [ ] Text search, text selection, and drawing metadata extraction.
- [ ] Layers, comments, callouts, clouds, stamps, and measurement markups.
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

## Production readiness — 1.0

- [ ] Stable project format and migrations.
- [ ] Signed Windows/macOS installers and Linux packages.
- [ ] Crash recovery, autosave, and backup policy.
- [ ] Accessibility and keyboard-first workflows.
- [ ] Performance testing on large multi-sheet plan sets.
- [ ] Security and privacy review for AI providers and project storage.
- [ ] User documentation and contribution/release process.
