# 2026-12-18 — Multi-sheet Excel estimate workbook

## Context

The user asked to continue with the next feature after confirming that the previous Windows build was working. The next prioritized deliverable was bid-ready workbook export, using the existing takeoff schedule and assembly calculations.

## Implementation

Added a desktop Excel export module at `apps/plancrawler-desktop/src/xlsx_export.rs` and a pinned `rust_xlsxwriter = 0.106.0` dependency.

The File menu now provides **Export estimate workbook (Excel)…**. The CSV export remains available and unchanged.

The workbook contains four sheets:

1. **Estimate Summary** — one row per takeoff item, base quantity and unit, item waste percentage, waste-adjusted total, measurement/unscaled counts, and assigned assembly.
2. **Measurements** — one row per recorded measurement, with takeoff item, drawing title, PDF filename, page number/title, measurement UUID, geometry type, quantity/unit, waste, scale status, note, and creation timestamp.
3. **Component Detail** — one row per evaluated assembly component, with declared output unit, component waste, base quantity, waste-adjusted quantity, and measured/unscaled counts.
4. **Materials Summary** — component totals grouped by component name and declared output unit across takeoff items.

Quantities for the summary and component sheets come from `Project::schedule()` and `Project::assembly_schedule()`. Individual measurement rows use the core `compute_quantity()` function with the same page calibration and depth used by the project model. Unit presentation follows the user's current Metric/Imperial preference for supported base units. Assembly component units are retained unless they are supported SI length/area/volume labels converted for imperial presentation.

Unscaled length/area/volume measurements are explicitly marked and left without a numeric quantity; the workbook does not invent a scale or silently estimate their quantities. Count measurements remain countable without page calibration.

The workbook uses header formatting, number formats, filters, frozen header rows/columns, and column sizing.

## Automated tests

Added two exporter tests:
- A calibrated Area takeoff creates an XLSX container.
- An unscaled Linear takeoff creates an XLSX container without failing or assigning a guessed measurement quantity.

## Source changes

- `7a756c600e8d3f055eef78ca3d3a6b50bf0cac63` — new Excel exporter module and basic container tests.
- `345a7c2ef2148598f6c9e57f597d36d12cfd9412` — pinned workspace dependency.
- `0541f239b60b24cb4bd2bd7410611e3e295909cd` — desktop dependency.
- `c7740f0f6623ade8b11b46d7ef59252b22810f2c` — module registration.
- `a4f09c179a97283f3b4330009ec2dbc9af3a5190` — File menu command and save dialog.
- `38260c6077c5fa762a88e3479e470762ab4b5a38` and `130137be1bfbcdeef753fd37cda2f6c164ccd994` — cleanup and import ordering.
- `ed64769cfe0465bea9d13552c94983525b035548` — measurement quantity fallback cleanup.
- `33cf935cf0c6e02ac301fd57640911addf95dfc8` — rustfmt changes from CI.

## Verification status

Rust CI run [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) targets exporter source `33cf935cf0c6e02ac301fd57640911addf95dfc8` and passed formatting, all workspace tests, and Clippy. After making the Windows package workflow run on relevant `main` changes, latest-main Windows x64 run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) was queued/in progress.

A Windows test package has not yet been confirmed for this revision, and the user has not manually opened/reconciled the new workbook in Excel or LibreOffice. The prior user report that the application worked applies to an earlier build and must not be treated as manual verification of this feature.

## Manual verification checklist

- Confirm File → Export estimate workbook opens a Save dialog and creates a .xlsx file.
- Open the workbook in Excel or LibreOffice without repair warnings.
- Reconcile summary quantities against the Takeoff panel and existing CSV.
- Check calibrated and unscaled measurements, including Count without calibration.
- Verify assembly component quantities, component waste, and consolidated Materials Summary.
- Verify item waste is applied to item-level takeoffs and component waste only to assembly outputs.
- Export with Metric and Imperial preferences and inspect unit labels/conversions.
- Confirm filters, frozen headers, formatting, and unscaled warnings remain visible on a larger project.

## Next

1. Confirm Clippy for the exact source revision.
2. Produce a Windows test package and run the manual workbook checklist.
3. Next development milestone: project-independent assembly template import/export, followed by more civil/site assembly presets.
