# Current project state

_Last verified: 2026-12-05_

## Repository

- GitHub: https://github.com/maizesclanker/PlanCrawler
- Active branch: `main` only.
- Verified HEAD: `7c0e45310cdfdf097f9c753856d5b565fb408755`
- Latest commit: `Resolve Clippy warnings in panel and arc preview code`
- Workspace version: `0.1.0`
- License: MIT.
- Rust workspace edition: 2024; declared minimum Rust: 1.95.
- User's known working environment: Debian 13 x86_64. User has reported that the Debian build works.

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
- Arc-midpoint point entry: while drawing a linear path, area, or perimeter, press **A** to arm the next placed vertex as the midpoint of a circular arc between the preceding and following vertices. The next vertex completes that arc.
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

## Latest verification — exact HEAD above

All three GitHub Actions workflows completed successfully on commit `7c0e45310cdfdf097f9c753856d5b565fb408755`:

- Rust CI: https://github.com/maizesclanker/PlanCrawler/actions/runs/47579744032 — success (format, workspace tests, Clippy).
- Debian Linux package: https://github.com/maizesclanker/PlanCrawler/actions/runs/47579744040 — success.
- Windows package: https://github.com/maizesclanker/PlanCrawler/actions/runs/47579744059 — success.

Versioned artifacts from those runs:
- Linux artifact: `PlanCrawler-Debian13-x86_64-v0.1.0` (artifact ID `15957198360`).
- Windows artifact: `PlanCrawler-Windows-x64-v0.1.0` (artifact ID `15958305273`).
- Both were created 2026-12-05 and showed expiration 2027-01-04 in GitHub at verification time. They are workflow artifacts, not permanent GitHub Releases.

## Known limitations / cautions

- MVP status; see `docs/ROADMAP.md`.
- Takeoff assemblies and formula-driven rollups are not yet implemented.
- Bid-ready Excel export is not implemented; CSV export exists but roadmap still includes more detailed/summary export work.
- Multiple calibration zones, OCR/symbol recognition, revision comparison, advanced layers/markups, and a built-in local vision model are planned.
- Project references external PDF files; moving a .plan file without its PDFs can break source references.
- Native float-window behavior needs manual OS-level testing beyond headless UI tests.
- Local Rust/Cargo build environment was previously unavailable in the assistant's execution environment. Do not claim an assistant-side local native build was run. CI packages are the current verified builds.
