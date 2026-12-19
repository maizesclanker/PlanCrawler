# PlanCrawler

**Open-source construction drawing review and takeoff — built around a Rust measurement core.**

> **Authorship: 100% clanker-coded.** PlanCrawler's application code and project documentation are authored by the clanker (ChatGPT), with product direction and requirements supplied by the human project owner.

PlanCrawler is an early-stage, native desktop takeoff application. Its goal is to combine the drawing review and markup workflow of tools such as Bluebeam with the calibrated quantity takeoff workflow of tools such as PlanSwift, while keeping project data and AI integration open and extensible.

> **Project status: foundation / MVP (0.1.0).** This repository establishes the first working architecture and a small end-to-end takeoff workflow. It is not yet a feature-complete replacement for PlanSwift or Bluebeam. See the [roadmap](docs/ROADMAP.md).

## What is in this release

- Native Rust desktop application for Windows, Linux, and macOS, built with eframe/egui.
- Multi-page PDF import and rendering through PDFium.
- Per-page engineering and architectural scale presets, plus custom drawn-length calibration with independent X/Y axis selection.
- Basic drawing review markups: freehand pen and revision clouds with selectable colors.
- Calibrated **Dimension** annotations: select two endpoints, place an offset dimension line, and show the measured length in the active metric/imperial units (or page pixels when uncalibrated).
- Fit-to-page, zoom controls, and drag-to-pan drawing navigation.
- On-page straight-line and multi-segment linear paths, closed perimeters, area, count, and depth-based volume takeoff.
- Selectable takeoff and drawing-markup overlays, with whole-element dragging, draggable vector points, double-click insertion, right-click point removal, deletion, undo, and redo.
- Live drawing previews for revision clouds, custom scale calibration, and takeoff geometry, with Shift angle snapping for calibrated 0°, 45°, and 90° directions; press **A** before placing a point to make it the midpoint of an arc through the previous and next points.
- Press **W** to commit the current takeoff linework or drawing markup; when no action is in progress, **W** starts the drawing tool matching the selected takeoff item (Linear, Area/Volume, or Count). Length, Area, Perimeter, and Count tools automatically create and select a compatible item when the current selection is missing or incompatible.
- Initial vector-based PDF object snapping through the compact bottom OSNAP bar: endpoints, midpoints, intersections, nearest points, circle/arc centers, and quadrant points. Arc previews show the curved segment without straight midpoint construction legs.
- File, Edit, and View menus for project operations, editing, and choosing visible toolbar groups; Preferences includes Dark/Light appearance, quantity units, cursor and crosshair settings, and an editable keyboard-shortcut editor. Bindings persist per user, can be cleared or restored to defaults, and Escape cancels the current command and activates Pan/Selection by default.
- Imperial quantity display by default, with metric available in Preferences (SI values remain the stored calculation basis).
- Multi-sheet Excel estimate workbook export with an estimate summary, drawing-linked measurement detail, assembly component detail, and consolidated materials summary. The workbook uses the current metric/imperial display preference and flags unscaled measurements; CSV export remains available.
- Takeoff item definitions, color-coded overlays, waste factors, and quantity rollups.
- Reusable takeoff assemblies with safe formula trees, parameter defaults and per-item overrides, starting templates for concrete slabs, sidewalks, curb/gutter, aggregate base, excavation, and backfill; component quantities and waste-adjusted values appear in the takeoff panel and CSV export.
- Project-level Takeoff Assembly Editor: create definitions for Linear, Area, Count, and Volume; duplicate, rename, and delete assemblies; edit parameter defaults/bounds; add, remove, reorder, and configure output components; and build formulas from measured quantity, constants, parameters, and arithmetic.
- Optional dimensional validation and unit conversion for assembly formulas. Recognized metric, US customary, and construction units convert to SI for formula evaluation and back to selected output units. Mass-per-area, mass-per-volume, and mass-per-count inputs support material/weight calculations. New assemblies enable validation and conversion by default; older project definitions preserve their previous behavior until the options are enabled.
- A unified right-side dock for Takeoff Items and Properties, with draggable tab ordering and independently movable native OS windows that can be docked again.
- JSON project files that retain drawing references, calibration, takeoff items, and measurements.
- A separate AI-provider crate with an OpenAI Responses API adapter. It accepts page images and returns typed, reviewable takeoff proposals; it does not silently write measurements into a bid.
- Persistent drawing annotations (pen and revision clouds) kept separate from calculated takeoff quantities.
- Configurable recovery autosave (enable/disable and 2–60 second quiet-period choices), with separate saved preferences and visible recovery-storage diagnostics.
- Automated formatting, lint, and test checks through GitHub Actions.

## Current limitations

This is an early MVP, not yet a feature-complete replacement for PlanSwift or Bluebeam. Still planned: broader unit coverage, custom unit definitions and conversions, shared assembly template libraries across projects, a broader construction formula/input library, bid-ready Excel workbook export and richer detailed CSV options, numeric/dimension-aware precision input, multiple calibration zones and scale carryover, drawing layers and advanced annotation tools, OCR and symbol libraries, automatic legend recognition, revision comparison, and a built-in local vision-model runtime. Initial vector path snapping and orthogonal/45-degree constraints are implemented; embedded image bounds/content are not currently indexed.

## Quick start

### Windows test build (recommended)

Download the latest versioned **PlanCrawler-Windows-x64-vX.Y.Z** artifact from the [Build Windows Desktop workflow](https://github.com/maizesclanker/PlanCrawler/actions/workflows/windows-build.yml). Open the successful workflow run, expand **Artifacts**, and download the ZIP.

1. Extract the ZIP to a normal folder (for example, C:\\PlanCrawler).
2. Keep **PlanCrawler.exe** and **pdfium.dll** together in the same folder.
3. Double-click **PlanCrawler.exe**.
4. Choose **Import PDF** to load a drawing, calibrate its page, and test takeoff tools.

The test package includes the PDFium runtime library. No Rust installation is required to run the packaged application. This is an unsigned development build, not an installer or production release. See [Windows build notes](docs/WINDOWS_BUILD.md).

### Requirements

- Rust **1.95 or later** (the eframe 0.38 dependency requires a recent Rust toolchain).
- A native C/C++ build toolchain supported by Rust.
- PDFium runtime library for PDF import and rendering. pdfium-render provides Rust bindings, not the PDFium binary itself.
- On Linux, the windowing/audio development packages required by eframe/winit. See the [eframe platform notes](https://docs.rs/eframe/latest/eframe/).

Install Rust from [rustup.rs](https://rustup.rs/), then obtain the matching PDFium binary from the [pdfium-binaries releases](https://github.com/bblanchon/pdfium-binaries/releases).

The PDFium library must be discoverable by the operating system or placed beside the PlanCrawler executable. Typical library names are:

- Windows: **pdfium.dll**
- Linux: **libpdfium.so**
- macOS: **libpdfium.dylib**

### Build and run

~~~bash
git clone https://github.com/maizesclanker/PlanCrawler.git
cd PlanCrawler
cargo run -p plancrawler-desktop
~~~

Run the test suite and quality checks:

~~~bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
~~~

### First takeoff

1. Start PlanCrawler and choose **Import PDF**.
2. Select a plan set. Each PDF is added as a drawing with its own page list.
3. Select a page. Use the **Page scale** drop-down to apply a standard engineering or architectural scale, or choose **Custom**.
4. For a custom scale, enter a known real-world length and click the two ends of that dimension on the PDF. Use **Apply to: X / Y** to update horizontal, vertical, or both axes; both are selected by default. Standard presets use the physical dimensions recorded in the PDF.
5. Choose a takeoff item. Select **Linear path** and click each vertex, then choose **Finish path**; use **Perimeter** for closed boundaries, **Area / Volume** for polygons, or **Count** for point markers. Press **W** to finish and save a takeoff drawing; after a finish, press **W** again to start another drawing in the selected item. With no drawing action active, **W** selects the drawing tool matching the current takeoff item.
6. Use **Pen** to draw freehand and **Rev cloud** to mark a rectangular revision area. Both show a live preview as you draw; the revision cloud follows the cursor after its first corner is placed. Choose a markup color from the toolbar. Use **View** to show or hide toolbar groups, and **Preferences** to set cursor type, crosshair color, and crosshair line weight. These annotations do not contribute to takeoff quantities.
7. Use **Select / Pan** to click any PlanCrawler overlay (takeoff geometry or drawing markup). Drag an element to move it, or drag one of its visible control points to reshape it. Double-click a line or path segment to insert a vector point; right-click a point handle and choose **Remove vector point** to delete it. The **Add point** and **Remove point** tools remain available in the canvas toolbar. Revision clouds can be resized by dragging their corner handles. Hold **Shift** while drawing a linear path, area, perimeter, or calibration reference to snap segments to 0°, 45°, and 90° in the calibrated page coordinate system. Press **A** while drawing a path or shape to mark the next placed point as an arc midpoint; the following vertex completes the arc. Drag on empty sheet space to pan; middle-mouse drag always pans, and the wheel zooms around the cursor.
8. Review quantities in the takeoff panel. Imperial is the default; use Preferences to switch to metric. Set a waste percentage; Volume items also require a depth value, stored internally in meters.
9. Use **File → Save** or **File → Save As** to write a .plan project. **File → Export takeoff schedule (CSV)** exports the current quantity schedule. **Edit** provides Undo, Redo, Cut, Copy, Paste, and Delete for the selected overlay.


Selected-object appearance is edited in the right-hand **Properties** panel. Each measurement and markup stores its own solid, dashed, or dotted line type, line weight, line color and opacity, plus fill color and opacity for closed shapes. Appearance edits are saved in the .plan file and participate in Undo/Redo. These settings affect only the selected object; takeoff item colors remain the default for newly created measurements.

Measurements are stored in the rendered page's pixel coordinate space. The scale converts those coordinates into metric quantities. Recalibrate a page if its PDF content or page crop changes.

## OpenAI / AI integration

The AI integration is isolated in plancrawler-ai; the desktop application does not require an API key to use manual takeoff tools.

Set the environment variables below before using the provider crate:

| Variable | Purpose | Default |
| --- | --- | --- |
| OPENAI_API_KEY | API key for the configured endpoint | Required |
| OPENAI_BASE_URL | API root, without the /responses suffix | https://api.openai.com/v1 |
| OPENAI_MODEL | Vision-capable model name | gpt-6.2-astra |

The adapter uses the Responses API, image input, and strict JSON-schema output. Example:

~~~rust
use plancrawler_ai::{OpenAiConfig, OpenAiResponsesClient, PlanPageImage, TakeoffAiProvider};

async fn example() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiResponsesClient::new(OpenAiConfig::from_env()?)?;
    let page = PlanPageImage {
        drawing_name: "Civil - Site Plan".to_owned(),
        page_number: 0,
        image_data_url: "data:image/png;base64,...".to_owned(),
        scale_note: Some("Scale not yet calibrated".to_owned()),
    };
    let suggestions = provider.analyze_page(&page).await?;
    println!("{suggestions:#?}");
    Ok(())
}
~~~

AI output is **proposal data**, not an authoritative measurement. A user should inspect the page, verify geometry, set or confirm scale, and approve each proposal before it becomes part of a takeoff.

**Privacy:** sending a page image to the default OpenAI endpoint sends that image to OpenAI for processing under the account's API terms and settings. Do not send confidential plans unless your organization permits it. The adapter accepts a configurable API root for an OpenAI-compatible service; that service must implement the Responses API request and response shape used here. Pointing it at a compatible local inference server can keep images on your machine, but this repository does not bundle or launch a local vision model. API keys are read from the process environment and are never written into project files.

See [AI integration notes](docs/AI_INTEGRATION.md).

## Architecture

~~~text
PlanCrawler/
├── apps/
│   └── plancrawler-desktop/   # Native drawing viewer and takeoff UI
├── crates/
│   ├── plancrawler-core/      # Project model, geometry, scaling, persistence
│   └── plancrawler-ai/        # Provider trait and OpenAI Responses adapter
├── docs/
└── .github/workflows/         # CI
~~~

The core crate has no GUI or network dependency. The AI crate depends on the core data model but is optional to the desktop app. Future providers (local model, hosted inference, or custom enterprise endpoint) can implement TakeoffAiProvider without changing project persistence.

See [architecture](docs/ARCHITECTURE.md), [takeoff workflow](docs/TAKEOFF_WORKFLOW.md), and [roadmap](docs/ROADMAP.md).

## Project file format

A .plan file is UTF-8 JSON with a schema version. Drawing PDFs are normally external path references. Use **File → Export portable bundle** to create a self-contained `.planbundle` directory containing the project, every referenced PDF, and a manifest. Use **File → Import portable bundle** to validate and copy that bundle into a new folder on another machine. The original project and PDFs are not modified. Bundle import refuses path traversal, symbolic links, invalid metadata, missing files, and existing destination folders; it never overwrites an existing destination. The manifest records each PDF's drawing ID, page count, relative path, and byte size.

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md), open an issue for substantial feature proposals, and include tests for geometry or persistence changes.

## License

PlanCrawler is released under the [MIT License](LICENSE).


The Drawings panel can be detached into its own native OS window with **Float** and returned to the main workspace with **Dock** (or by closing the floating window).
