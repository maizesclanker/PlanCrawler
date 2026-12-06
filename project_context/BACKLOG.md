# Project backlog and next steps

_Last reviewed: 2026-12-05_

This is a prioritized working list. The canonical roadmap remains [docs/ROADMAP.md](../docs/ROADMAP.md); update both when priorities or status change.

## Immediate follow-up / verification
- [ ] Manually exercise the Arrow option and other cursor selections in Preferences on Debian 13; the fix passed CI but has not been explicitly confirmed by the user after this change.
- [ ] Manually test crosshair color and line-weight controls at multiple zoom levels and verify visual contrast.
- [ ] Test A-key arc construction for clockwise/counterclockwise paths, area polygons, perimeter polygons, near-collinear points, and cancellation/reset paths.
- [ ] Confirm arc midpoint behavior with user on real drawings; inspect closure behavior for areas/perimeters.
- [ ] Test View toolbar visibility combinations and ensure hidden controls remain accessible through menus/keyboard shortcuts.
- [ ] Test imperial defaults for new projects, calibration distance entry, and all length/area/volume displays; confirm existing project compatibility.
- [ ] Run packaged Debian 13 build on user's target machine after the latest commit; user previously confirmed an earlier Debian package worked.

## High-value product work (from roadmap)
1. Takeoff assemblies/formula libraries for concrete slabs, sidewalks, curb, footings, aggregate base, excavation, and related civil/site scopes.
2. Bid-ready Excel (.xlsx) and expanded CSV exports: summary and detailed per-measurement sheets, page/drawing references, units, waste-adjusted totals, and unscaled-item warnings.
3. Precision input and snapping, including dimension-aware constraints and numeric entry.
4. Multiple calibration zones per page, named scale regions, and scale carryover.
5. Drawing layers, annotation visibility, richer callouts/text/arrows/stamps and markup tools.
6. Revision overlay/comparison, bookmarks, hyperlinks, and sheet sets.
7. OCR, schedules/legend extraction, symbol detection and repeated-count assistance.
8. Desktop AI proposal review/edit/approval UI, image tiling, cross-sheet context, and local vision-model adapter.
9. Portability improvements: package source PDF assets, repair missing file paths, project migrations, autosave/crash recovery.

## Quality and release readiness
- [ ] Native OS-level floating-panel test on Linux and Windows; current headless tests do not fully validate window-manager behavior.
- [ ] Large multi-page plan-set performance and memory testing.
- [ ] Accessibility and keyboard-first workflow review.
- [ ] Security/privacy review of AI provider configuration and project file handling.
- [ ] Signed installers / native distribution formats and release process for 1.0.
