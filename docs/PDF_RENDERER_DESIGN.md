# Vector PDF renderer design

_Status: original-PDF PDFium rendering is implemented with bounded zoom buckets, background high-resolution rendering, and stable logical/render coordinates. Viewport tiles and snap-geometry extraction remain in progress; performance work is under CI verification._

## Objective

Keep the original PDF as the authoritative drawing and let PDFium interpret and render it. Do not rebuild the PDF's appearance by manually painting every path, glyph, image, hatch, mask, and transparency effect in egui. PDFium already understands those PDF constructs; PlanCrawler should request fresh renders from the original source at the resolution needed by the current view.

The display output is still a bitmap texture in GPU memory, as it is in ordinary PDF viewers, but it is generated directly from the original PDF content at the current zoom—not enlarged from a fixed 1,600-pixel preview. Vector lines and text are therefore re-rasterized at display resolution as the user zooms. Embedded photographs and scanned sheets remain raster content, exactly as stored in the PDF.

Keep page-object extraction as a separate pipeline for cursor snapping and geometry analysis. This avoids reimplementing PDF rendering semantics and the difficult fidelity work around font substitution, clipping, transparency groups, masks, and nested forms.

## Coordinate-space compatibility

Takeoff geometry and calibration use a stable logical page coordinate extent, not the bitmap's pixel dimensions. `TextureCache` now keeps `logical_size` separate from `render_size`; the initial values intentionally match the legacy PDFium render dimensions so existing `.plan` coordinates and calibration remain unchanged. Future high-resolution renders must be stretched over the same logical page rectangle and must never feed their pixel dimensions into calibration, pointer mapping, or overlay geometry. A regression test covers the expected mapping invariance when the render bitmap resolution changes.

## Coordinate-space compatibility

Takeoff geometry and calibration use a stable logical page coordinate extent, not the bitmap's pixel dimensions. `TextureCache` keeps `logical_size` separate from `render_size`; the initial values intentionally match the legacy PDFium render dimensions so existing `.plan` coordinates and calibration remain unchanged. Future high-resolution renders must change only `render_size`; they must never feed bitmap dimensions into calibration, pointer mapping, or overlay geometry. A regression test covers page/screen mapping invariance when bitmap resolution changes. A debug assertion verifies that the cached render dimensions match the uploaded texture.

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

- **PDF display:** PDFium opens the original source and renders the active page at a target resolution derived from the viewport size and zoom. The first implementation may render the whole page at an appropriate resolution; the preferred large-sheet implementation is viewport tiles if the pinned PDFium API supports reliable clipping. Cache rendered output by drawing identity, page index, source file identity/modified time, zoom/resolution bucket, and tile coordinates. Never stretch a low-resolution cache entry after zooming beyond its useful scale.
- **Snap extraction:** PDFium adapters inspect ordered page objects and convert supported paths and text geometry into owned page-space candidates. This data is independent of the display bitmap and can be cached separately.
- **Canvas composition:** egui composites the PDFium-rendered texture or tiles and then draws PlanCrawler takeoff/markup overlays. Existing page-to-screen transforms remain responsible for mouse interaction and overlay placement.

Do not implement a second PDF renderer in egui. PDFium remains responsible for clipping, glyph rendering, line styles, images, masks, transparency, nested forms, and PDF paint order.

## Coordinate contract

- PDF extraction coordinates: page points, with the PDFium page coordinate convention.
- Existing takeoff coordinates: logical page-image coordinates used by current .plan data.
- Define and test one reversible mapping between these spaces using the active page's actual dimensions and rotation/crop information.
- All mouse hit tests, vector snapping, measurements, and markups continue to use the existing logical page coordinate space until a deliberate project-schema migration is designed. The new PDF vector geometry is converted into that space at the renderer/snap boundary.
- Page zoom and pan affect only the page-to-screen transform.

## Fidelity strategy

Do not switch the default canvas to an incomplete renderer. First implement object inventory and vector geometry extraction, then path and glyph painting. For features not yet faithfully supported (notably image masks, soft masks, shadings, nested forms, transparency groups, clipping, and blend modes), use a page-level PDFium bitmap fallback until a correct compositing strategy is implemented. Expose whether a page is using full vector/hybrid rendering or fallback in diagnostics so the user is never misled.

Zoom-aware PDFium rendering is the primary display strategy, not a fallback. Be precise in documentation: the source is vector PDF content, but PDFium's page-render API returns a bitmap for display. The improvement is that PDFium re-renders the original page at the needed resolution instead of enlarging a fixed low-resolution page bitmap.

## Snap-ready geometry

Keep a geometry index alongside, but separate from, paint commands. Initial candidates should include:

- Path move points, line endpoints, and cubic Bézier endpoints/control points.
- Exact curve extrema and nearest points on line/curve segments (computed in page coordinates).
- Glyph outline vertices/edges and text bounds, with optional filtering so text does not overwhelm ordinary snapping.
- Image corners and bounds; later, detected image/vector intersections where useful.

The index must retain source object identity and page-space coordinates. Cursor snapping will query it using a screen-space tolerance converted through the current viewport scale, but return a point in the stable page coordinate system.

## Acceptance tests before enabling by default

- Vector linework and text remain crisp at high zoom because PDFium re-renders the original source at the required resolution, without a fixed 1,600-pixel ceiling.
- Rotated and cropped pages align with the existing page image and takeoff overlays.
- The zoom-aware PDFium display matches its own reference rendering for page crop, rotation, fonts, fills, strokes, alpha, images, and z-order.
- Snap extraction reports its supported object coverage and never affects the fidelity of the displayed PDF.
- Existing .plan files retain identical measurement geometry and quantities.
- Zoom/pan do not cause re-extraction or alter page coordinates.
- Large civil plan sets remain responsive and scene caching has bounded memory use.
- Windows and Debian package builds pass, followed by manual visual comparison on both platforms.


## Implemented extraction stage

The desktop renderer now captures an owned inventory of PDFium page-object categories for each displayed page. It walks `PdfPage::objects()` by index and preserves source paint order for path, text, image, shading, XObject form, and unsupported objects. The inventory is captured from the same loaded page used for the current PDFium reference bitmap.

This stage is diagnostic and establishes the extraction boundary only. PDFium remains responsible for rendering the complete original page, including shading, XObject forms, and other complex objects. The inventory flags these object categories because they may need dedicated handling or coverage diagnostics in the later snap index. Path and text objects are inventoried but are not yet converted into snap candidates.


## Zoom-aware source rendering (2026-12-09)

The first zoom-aware rendering pass is integrated into the desktop canvas. After the canvas viewport is known, the app computes the needed physical-pixel width and re-renders the original PDF through PDFium when a larger texture is needed. Resolution is bucketed to avoid rerendering continuously during zoom gestures. The 1,600-pixel baseline remains in place; larger textures are limited to 8,192 pixels per dimension and approximately 32 million pixels. The prior texture remains visible if a larger render fails. Takeoff geometry, calibration, pointer mapping, and overlays continue using the unchanged logical page coordinate extent.

This is whole-page, synchronous rendering with one active page texture. Viewport tiles and asynchronous rendering are not implemented yet. Vector page-object extraction remains separate and is reserved for snapping, not display painting.


## Verified viewport tile API

The pinned `pdfium-render 0.9.6` includes `PdfRenderConfig::set_origin()`, `PdfBitmap::empty()`, and `PdfPage::render_into_bitmap_with_config()`. `set_origin()` positions the page relative to the destination bitmap and clips output to that bitmap, allowing strips/tiles to be rendered without allocating a full-page bitmap. The next step is a fidelity test that stitches rendered strips and compares them pixel-for-pixel with a full-page render; only then should visible-tile caching replace whole-page textures. See the version-pinned [`PdfPage` API](https://docs.rs/pdfium-render/0.9.6/pdfium_render/prelude/struct.PdfPage.html) and [`PdfBitmap` API](https://docs.rs/pdfium-render/0.9.6/pdfium_render/prelude/struct.PdfBitmap.html).


## Rendering responsiveness and PDFium call ownership

High-resolution zoom renders must never run synchronously in the egui frame. The desktop app now sends render requests to one persistent background worker, waits 180 ms after the requested resolution bucket settles, and keeps the current texture visible while PDFium renders the replacement. The worker converts the completed image to RGBA off the UI thread; the UI thread only creates/uploads the resulting egui texture. Requests are serialized through a single worker and tagged with drawing/page identity plus resolution bucket, so stale results are discarded after page changes. The worker requests a repaint when its result is ready.

The initial 1,600-pixel page render remains synchronous for now. The page-object inventory scan was removed from this display-critical path because it was diagnostic only; page-object extraction belongs in a separate background snap-index pipeline. Thumbnail rendering remains cached. A process-wide mutex serializes all PDFium API use across the UI and worker threads, including binding initialization, document/page operations, rendering, and teardown. `pdfium-render` is built without its optional `thread_safe` feature; its `Pdfium` instances are created and used on their owning threads, and the app's explicit mutex guards native calls. Do not run concurrent PDFium calls or create parallel rendering workers inside this process.

This change removes long high-resolution renders from the interactive frame loop, but it does not make PDFium rendering itself faster. CPU and memory cost still depend on PDF complexity and target resolution. The next performance step, after user validation, is viewport-tile rendering with a bounded LRU cache so large sheets do not require full-page high-resolution textures.


## Windows import stability follow-up (2026-12-09)

The first background-render implementation created a second independent PDFium binding inside its worker while the UI retained its own binding. Although native calls were mutex-serialized, overlapping binding lifetimes were an unnecessary risk for PDFium's process-global initialization/teardown behavior and coincided with a reported Windows crash during Import PDF. The worker and its second binding have been removed as a stability mitigation. The application now uses its single UI-owned Pdfium instance for import, thumbnails, initial rendering, and zoom-resolution upgrades. The 180 ms zoom debounce and bounded resolution buckets remain. Zoom upgrades are temporarily synchronous again; background rendering should return only after it is redesigned around one PDFium owner that services all PDFium commands.


## High-resolution zoom memory ceiling (2026-12-10)

High-resolution full-page zoom upgrades are capped at 8 million output pixels (about 32 MiB for one RGBA buffer), in addition to the 8,192-pixel maximum dimension. This is intentionally conservative because PDFium's bitmap, decoded RGBA image, egui upload buffer, and GPU texture may coexist during an upgrade. The previous 32-million-pixel ceiling could require roughly 128 MiB per full RGBA copy and substantially more while converting/uploading, which can exhaust memory on Windows for complex plan sets. The zoom renderer now respects the calculated safe width even when it is below the normal base-width target, rather than forcing a minimum that could violate the pixel ceiling. The current page texture remains visible if a higher-resolution render fails.
