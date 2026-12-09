# Vector PDF renderer design

_Status: staged implementation; page-object inventory is integrated, but vector geometry extraction and viewport painting are not yet integrated._

## Objective

Replace the desktop canvas's fixed-width PDF bitmap as the primary page representation with a display pipeline that consumes PDF page objects and paints their geometry at the current viewport scale. Keep the PDF as the source of truth. The renderer must not alter the project's existing takeoff coordinate model or silently reduce vector content to a larger bitmap.

Embedded photographs, scans, and other raster content remain raster images by definition. They should be decoded at an appropriate source resolution and composited alongside vector content. The goal is native vector treatment for PDF paths and text, not pretending embedded pixels are vector data.

## Existing behavior and constraints

- `ensure_page_texture()` calls `render_pdf_page()`.
- `render_pdf_page()` calls `render_pdf_page_at_size()` with a fixed 1,600-pixel target width and a 2,200-pixel maximum height.
- PDFium's `PdfPage::render_with_config()` returns a bitmap, which is uploaded as an egui texture.
- Takeoff geometry currently uses page-image pixel coordinates. `screen_point_to_page()`, `page_point_to_screen()`, measurement overlays, calibration, and stored .plan data all depend on that convention.
- The renderer therefore needs an explicit transform between PDF page-space points (1/72 inch) and the existing logical page-image coordinate extent. Do not change stored measurement coordinates as part of the renderer replacement.

## PDF object pipeline

Use the PDFium page-object APIs already exposed by the pinned `pdfium-render = 0.9.6` dependency:

1. Open the source document and page using the existing PDFium binding.
2. Walk `PdfPage::objects()` in source order; preserve this order because PDF paint order affects appearance.
3. Build an owned, immutable page scene. Do not retain borrowed PDFium page-object handles after the document/page scope ends.
4. For path objects, extract path segments, object transform, fill mode, fill/stroke colors and alpha, stroke width, line cap/join, dash pattern, and clip-path information where supported.
5. For text, extract characters in source order and use PDFium's glyph information and glyph-outline paths rather than substituting arbitrary UI fonts. Apply each character's page transform, origin, font size, fill/stroke render mode, and color. This preserves glyph shape and rotation and also provides useful geometry for later snapping.
6. For image objects, preserve their page transform and source image data as raster scene objects; never scale them into vector paths.
7. Track shading, form/XObject, unsupported object types, transparency groups, blend modes, and clipping features that the scene painter cannot yet reproduce. Until each feature is supported, choose a clearly defined fidelity-preserving fallback for the affected page rather than silently omitting content.

Relevant PDFium interfaces documented by pdfium-render include `PdfPageObjects`, `PdfPageObject`, `PdfPagePathObject`, `PdfPageTextChar`, `PdfFontGlyph`, and `PdfFontGlyphPath`. The crate exposes path segments and per-character glyph paths, which makes a native geometry pipeline viable. See [pdfium-render 0.9.6 API documentation](https://docs.rs/pdfium-render/0.9.6/pdfium_render/) and its [page-object collection documentation](https://docs.rs/pdfium-render/0.9.6/pdfium_render/prelude/struct.PdfPageObjects.html).

## Rendering architecture

Separate the work into three layers:

- **PDF extraction:** PDFium adapters turn borrowed page objects into owned page-space commands and resource references.
- **Page scene:** ordered, immutable geometry and resource data with page dimensions, rotation/crop metadata, and explicit feature-coverage diagnostics.
- **Viewport painter:** maps page-space points into the current egui viewport and tessellates curves at a tolerance derived from display scale. Rebuild only scale-dependent tessellation when zoom changes; do not re-open or re-parse the PDF for every frame.

The painter should emit egui vector shapes/meshes for paths and glyph outlines, and image primitives for embedded raster objects. It should clip to the page viewport and preserve source z-order. Cache extracted scenes by drawing identity, page index, source file identity/modified time, and renderer version. Keep scene data independent of pan/zoom.

## Coordinate contract

- PDF extraction coordinates: page points, with the PDFium page coordinate convention.
- Existing takeoff coordinates: logical page-image coordinates used by current .plan data.
- Define and test one reversible mapping between these spaces using the active page's actual dimensions and rotation/crop information.
- All mouse hit tests, vector snapping, measurements, and markups continue to use the existing logical page coordinate space until a deliberate project-schema migration is designed. The new PDF vector geometry is converted into that space at the renderer/snap boundary.
- Page zoom and pan affect only the page-to-screen transform.

## Fidelity strategy

Do not switch the default canvas to an incomplete renderer. First implement object inventory and vector geometry extraction, then path and glyph painting. For features not yet faithfully supported (notably image masks, soft masks, shadings, nested forms, transparency groups, clipping, and blend modes), use a page-level PDFium bitmap fallback until a correct compositing strategy is implemented. Expose whether a page is using full vector/hybrid rendering or fallback in diagnostics so the user is never misled.

A high-DPI or tiled bitmap cache may be used only as a transitional fallback or for raster image resources. It is not the vector renderer and must not be described as one.

## Snap-ready geometry

Keep a geometry index alongside, but separate from, paint commands. Initial candidates should include:

- Path move points, line endpoints, and cubic Bézier endpoints/control points.
- Exact curve extrema and nearest points on line/curve segments (computed in page coordinates).
- Glyph outline vertices/edges and text bounds, with optional filtering so text does not overwhelm ordinary snapping.
- Image corners and bounds; later, detected image/vector intersections where useful.

The index must retain source object identity and page-space coordinates. Cursor snapping will query it using a screen-space tolerance converted through the current viewport scale, but return a point in the stable page coordinate system.

## Acceptance tests before enabling by default

- Vector linework and text remain crisp at high zoom without a fixed 1,600-pixel ceiling.
- Rotated and cropped pages align with the existing page image and takeoff overlays.
- Path curves, fills, strokes, colors, alpha, text glyphs, and z-order match PDFium reference renders for the supported feature set.
- Unsupported objects trigger the documented fidelity fallback; they are never silently dropped.
- Existing .plan files retain identical measurement geometry and quantities.
- Zoom/pan do not cause re-extraction or alter page coordinates.
- Large civil plan sets remain responsive and scene caching has bounded memory use.
- Windows and Debian package builds pass, followed by manual visual comparison on both platforms.


## Implemented extraction stage

The desktop renderer now captures an owned inventory of PDFium page-object categories for each displayed page. It walks `PdfPage::objects()` by index and preserves source paint order for path, text, image, shading, XObject form, and unsupported objects. The inventory is captured from the same loaded page used for the current PDFium reference bitmap.

This stage is diagnostic and establishes the extraction boundary only. The bitmap remains the displayed page. Pages containing shading, XObject forms, or unsupported objects are flagged as requiring page-level fidelity fallback. Path and text objects are inventoried but are not yet converted to vector geometry.
