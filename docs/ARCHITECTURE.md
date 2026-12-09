# Architecture

## Goals

PlanCrawler separates the takeoff domain from presentation and AI services so the geometry engine can be reused by a desktop app, command-line tools, tests, and future integrations.

## Workspace crates

### plancrawler-core

Owns the durable project model and deterministic calculations:

- Project metadata and schema version.
- Drawings, pages, and per-page scale calibration.
- Takeoff item definitions and measurement geometry.
- Length, area, count, and volume calculations.
- Quantity schedule aggregation.
- JSON load/save.

The core crate must not depend on egui, PDFium, a web client, or the operating system's file picker.

### plancrawler-desktop

Owns desktop concerns:

- Native window and panels using eframe/egui.
- PDF import dialogs and page navigation.
- PDFium page rendering and texture caching.
- Pointer-to-page coordinate conversion.
- Measurement tools and visual overlays.
- Project open/save dialogs.

The desktop app converts pointer positions through the current viewport transform into the rendered page's pixel coordinate space before creating core measurements. Zooming and panning therefore do not change stored geometry. The UI displays quantities in metric or imperial units while the core stores and computes SI values. Linear measurements may be open line/path geometry or closed polygon perimeters.

### plancrawler-ai

Owns model-provider concerns:

- The TakeoffAiProvider async trait.
- Image-plus-context request type.
- Typed analysis and proposal response types.
- An OpenAI Responses API implementation.
- Endpoint and model configuration through environment variables.

The AI crate does not mutate a Project. Its response is data for the application to validate and present for approval.

## Data flow

~~~text
PDF file
  │
  ▼
PDFium renderer ──────► page bitmap
  │                         │
  │                         ▼
  │                    desktop canvas
  │                         │ pointer coordinates
  │                         ▼
  └── page count       plancrawler-core
                            │
                ┌───────────┴───────────┐
                ▼                       ▼
           project JSON            quantity schedule

page bitmap + drawing context
  │
  ▼
plancrawler-ai / TakeoffAiProvider
  │
  ▼
reviewable proposals ─────► human review ─────► core measurements
~~~

## Coordinate and scale model

Measurements use page-image pixel coordinates. A PageScale stores a known pixel distance and its real-world distance in meters:

meters_per_pixel = known_distance_meters / known_distance_pixels

Length is pixel length multiplied by meters per pixel. Area is polygon pixel area multiplied by the square of meters per pixel. Volume is area multiplied by an explicitly supplied depth in meters. Counts are dimensionless.

The calibration is stored on a page, because a PDF set can contain different sheet sizes, crops, and scales. The viewport transform is presentation-only; it never modifies the calibration or measurement coordinates. Any workflow that changes the rendered page coordinate system must preserve or deliberately reset calibration.

Each takeoff measurement and page markup also stores an independent `ObjectStyle`: line pattern, weight, optional line color, line opacity, optional fill color, and fill opacity. Optional colors preserve legacy item and markup colors when older .plan files are loaded. The right-hand Properties panel edits these styles per selected object. The desktop renderer applies these styles without changing geometry or takeoff calculations.

## Persistence

A `.plan` file is a versioned JSON serialization of the project. Source PDFs remain external and are referenced by path. The current format is schema version 1. Loading passes through a centralized schema gate; current v1 documents are accepted unchanged and unknown older/future versions are rejected without rewriting. When the format advances, add explicit version-to-version migration functions rather than silently reinterpreting coordinates or measurement kinds. Before loading into the UI or saving, integrity validation checks unique IDs, drawing/page relationships, measurement and markup references, geometry-kind compatibility, finite coordinates, positive finite scales/page dimensions, and appearance settings. Saving validates before writing a temporary replacement, preserving the previous `.plan` file if in-memory state is invalid.

When a project is opened, relative PDF references are resolved against the directory containing the project file. Missing references are identified in the Drawings panel and can be relinked to a replacement PDF. Relinking validates that PDFium can open the replacement and that its page count matches the stored drawing page count before changing the project reference, preserving page-indexed measurements and calibration. The repaired path is persisted only when the user saves the project.

The desktop app also writes debounced recovery snapshots to the per-user application state directory (Windows: `%APPDATA%/PlanCrawler/recovery`; Linux: `$XDG_STATE_HOME/PlanCrawler/recovery` or `~/.local/state/PlanCrawler/recovery`; macOS: `~/Library/Application Support/PlanCrawler/recovery`). Snapshots are written atomically, kept separate from the primary `.plan` file, and limited to the five most recently modified recovery files. At startup, the app offers an explicit restore or discard action. Restoring loads the snapshot into memory and retains the original `.plan` path as metadata; it does not overwrite that file. A normal successful Save removes that project's recovery snapshot. Recovery data includes the project model and source PDF path references, not the PDF files themselves.

## PDF runtime

The Rust application uses pdfium-render bindings. PDFium itself is a native library and is not embedded in the Rust crate. Distributable packages must include the correct PDFium binary for the target OS and architecture, or provide a supported system installation.

## Extension points

- Add a new measurement geometry or quantity kind in the core crate.
- Add a renderer abstraction if PDF, raster, or CAD sources need a common canvas contract.
- Implement TakeoffAiProvider for local inference or another cloud provider.
- Keep approval, scale validation, and project mutations in the application/core boundary rather than in provider code.


## Portable project bundles

The core `bundle` module exports a project into a new `.planbundle` directory. The directory contains `project.plan`, `manifest.json`, and one PDF per drawing under `drawings/`. The exported project copy uses bundle-relative PDF paths; the in-memory project, original `.plan`, and source PDFs are not changed. Asset names are derived from drawing UUIDs so same-named source PDFs cannot collide.

The manifest is versioned independently from the project schema and records drawing UUID, relative asset path, page count, and byte size. Import validates the manifest against the project, requires the exact expected UUID-derived asset path, rejects symlinks and unsafe paths, verifies every referenced file and byte size, and copies the complete bundle into a new destination named from the project. Existing destinations are rejected; failed copies are cleaned up. The desktop UI then resolves the imported relative PDF paths beside the imported `.plan`.

The bundle is a directory format, not a ZIP archive. It is directly inspectable and avoids archive extraction behavior such as ZIP-slip entry handling. File-size validation detects truncation or unexpected content length but is not a cryptographic authenticity check.


## Planned vector PDF renderer

The current desktop canvas is not vector-native: it rasterizes each PDF page to a fixed 1,600-pixel-wide bitmap and uploads that bitmap as an egui texture. Increasing the bitmap size or rendering tiles at higher DPI can improve sharpness, but neither meets the requirement for full-resolution vector display.

The next renderer should keep the PDF as the source of truth and retain PDF page-space coordinates independently of view zoom and pan. It must render vector paths and text at display scale, preserve embedded raster images as image objects, and account for transforms, clipping, fills/strokes, transparency, and page rotation/crop boxes. Unsupported or complex PDF features must not silently disappear; the implementation should retain a fidelity-preserving fallback for those cases while the vector coverage grows.

Expose a page-object geometry/index layer separately from painting. That layer will later supply cursor-snap candidates (path endpoints, segment intersections, curve extrema/control geometry where appropriate, and text/image bounds) without coupling snapping to its screen-space output. The current bitmap renderer remains in place until a replacement passes visual-fidelity, coordinate-mapping, zoom, and performance tests.


## Vector PDF rendering implementation plan

The detailed implementation contract is maintained in [PDF_RENDERER_DESIGN.md](PDF_RENDERER_DESIGN.md). The renderer will extract an owned page scene from PDFium's ordered page objects, paint path and glyph outlines as vector geometry, preserve embedded raster images as images, and use an explicit fallback for PDF features not yet faithfully composited. PDF page-space coordinates will be mapped into the existing logical page-image coordinate system so saved .plan measurements and calibration remain unchanged. The same owned scene will provide a separate geometry index for later cursor snapping.
