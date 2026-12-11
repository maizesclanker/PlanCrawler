# Vector PDF renderer design

_Status: vector-backed SVG page scenes are now used for the active canvas. PDF content is interpreted into an ordered display list, exported as SVG (paths and glyph outlines remain vector; embedded photographs/scans remain raster images), and rasterized only for the visible viewport at the current device-pixel scale. The old fixed 1,600-pixel full-page preview is no longer the active canvas representation. CI and manual Windows visual validation are pending for the first integration._

## Objective

Display the original PDF's vector information without enlarging a fixed-resolution page bitmap. PDF paths, curves, filled shapes, text glyph outlines, clipping, and image placements should be interpreted into a retained page scene. Embedded photographs and scanned sheets remain raster images because that is how they are stored in the source PDF.

The display backend may rasterize the vector scene for the monitor, but it must do so from the retained vector representation at the current viewport's physical pixel dimensions. It must never stretch a 1,600-pixel preview after zooming. The current implementation uses an SVG scene as the retained representation and resvg to rasterize only the visible viewport into an egui texture. This bounds texture memory by viewport size rather than full-sheet zoom.

## Current implementation

1. Read the PDF source and open it with the pinned pure-Rust zpdf parser.
2. Interpret the active page with page rotation, page resources, annotations, font resources, and embedded image resources.
3. Reject a page when the interpreter reports incomplete content rather than silently presenting a known partial page.
4. Export the ordered display list with zpdf-svg-export. PDF paths and glyph outlines remain SVG vector geometry. Embedded image objects are embedded as image data; shading/pattern handling follows the exporter/interpreter's documented behavior.
5. Transfer the parsed SVG tree to a dedicated vector-render worker. The UI sends viewport transforms through a request channel; the worker coalesces rapid updates, rasterizes the latest viewport, and returns pixel buffers. Only the UI thread creates or updates egui textures.
6. Composite takeoff and markup overlays using the existing page-to-screen transform. The page's logical dimensions remain independent from the viewport texture dimensions.

The canvas therefore displays pixels (as every desktop monitor does), but those pixels are regenerated from the vector scene at the current display resolution. The SVG is the retained page representation; the viewport texture is only a display cache.

## Coordinate-space compatibility

The current project schema and takeoff tools use the existing logical page extent. The SVG page dimensions are converted to the same aspect-ratio-equivalent logical extent previously supplied by the 1,600 × 2,200 PDFium preview. Pointer mapping, calibration, measurements, saved takeoffs, and markup geometry continue to use that logical extent.

The viewport texture dimensions are never used for calibration or pointer mapping. Panning and zooming change only the transform from page coordinates to screen coordinates. The SVG's own viewBox is transformed into the viewport pixmap; its page origin and crop/rotation handling are already applied by the PDF interpreter.

## Engine choice and fidelity

The previous custom extraction proposal relied on pdfium-render 0.9.6 page-object APIs. Inspection showed that the exposed path-segment interface does not provide all cubic Bézier control points required to reconstruct arbitrary paths faithfully. Rebuilding curves from only segment endpoints would be incorrect, so that API is not used as the source of the displayed vector geometry.

The active vector pipeline uses the zpdf 0.23.0 parser/interpreter and zpdf-svg-export 0.23.0 exporter. Their display-list pipeline handles paths, text glyph outlines, images, clipping, forms, and common PDF paint operations. The exporter documents specific approximations: overprint is composited normally, knockout groups are composited as normal groups, and soft-mask transfer functions are ignored. Shadings and some pattern content may be represented by raster image elements in the SVG. These are explicit fidelity limits, not claims of perfect reproduction.

The interpreter's completeness diagnostics are checked before publishing a page. This detects known partial parsing/resource-limit outcomes; it does not eliminate every standards-level rendering approximation. The PDFium runtime remains in the app for existing import/thumbnail compatibility paths, but it is no longer used to create the active canvas page image.

## Performance and memory

- PDF interpretation, SVG export, and SVG parsing happen once per drawing/page cache key, not on every zoom event. The parsed vector tree is moved into a dedicated worker.
- Viewport rasterization and RGBA buffer creation run off the UI thread. The UI thread only polls completed results and uploads the newest matching frame to egui.
- Rapid pan/zoom requests are coalesced after an 80 ms quiet interval; obsolete queued transforms are discarded rather than rendered in sequence. This deliberately prioritizes input responsiveness over continuously rasterizing every intermediate wheel/pan position. Stale results are never allowed to replace a newer view.
- resvg renders only the viewport bounds. It does not allocate a full-sheet texture at the current zoom.
- The viewport output is bounded to 8 million pixels and 6,144 pixels per dimension.
- The cache key includes viewport pixel dimensions, device scale, page display width, and page offset within the viewport.
- The existing PDFium native-call mutex and runtime pin remain in place for the PDFium operations that still exist.
- SVG interpretation/export during page load remains synchronous; viewport rasterization now runs on a dedicated worker. The worker owns the parsed vector tree and does not create or share a PDFium binding. Large-page profiling will determine whether page interpretation/export also needs a cancellable background pipeline.

## Next validation and work

1. Run formatting, workspace tests, Clippy, Windows packaging, and Debian packaging on the exact integration commit.
2. On Windows, open the user's real multi-page plan PDF and inspect dense linework, small text, rotated pages, embedded scans, fills, hatches, and transparency at 100%, 200%, and 400%.
3. Compare representative pages against PDFium reference output and record known exporter differences. Do not claim full fidelity based only on successful compilation.
4. Profile page interpretation, SVG size, SVG parse, worker rasterization, and GPU texture upload on large plan sheets. If input still feels sluggish, add viewport tile caching and/or lower-resolution interaction previews while retaining full-resolution settled frames.
5. Build a separate snap index from the same interpreted display list. Add endpoints, line segments, cubic curves, glyph outlines, and image bounds as snap candidates while keeping snapping tolerance screen-scale-aware.
6. Add automated fixtures for crop boxes, rotations, coordinate round trips, paths/curves, glyphs, image placements, clipping, transparency, and unsupported/partial content diagnostics.

## Historical decisions

- The original PDF remains the authoritative drawing source.
- Takeoff geometry and calibration must remain in the stable logical page coordinate space and must not depend on display texture resolution.
- A fixed 1,600-pixel preview was used temporarily after zoom-triggered PDFium rendering caused repeatable Windows crashes. The crash mitigation was to remove PDFium calls from zoom handling; this has now been superseded for the active canvas by the vector-backed SVG viewport renderer.
- Do not re-enable the old zoom-triggered PDFium full-page rendering path.
- The first PDFium page-object inventory and pdf_vector.rs coordinate/path foundations remain useful for future snapping work, but they are not the active page-display renderer.


## Interaction performance tuning

- The vector worker now waits for 80 ms without a newer transform before starting a viewport render. The previous completed frame continues to be reprojected during that quiet period, so continuous pan/zoom input does not trigger a full-scene raster for every intermediate position.
- The viewport output budget is reduced from 16 MP to 8 MP, with a 6,144-pixel per-dimension ceiling. This limits pixmap, transfer-buffer, and GPU texture allocations; very high-DPI/large viewports may be rendered slightly below native device resolution.
- While a viewport result is pending, UI polling is reduced to 25 Hz rather than forcing a 60 Hz repaint loop. User input and ordinary egui events still repaint immediately.
- If dense pages remain expensive after this change, implement a bounded LRU tile cache keyed by page, scale bucket, and tile coordinates so small pans reuse previously rasterized vector regions instead of rerendering the full viewport.


## Bounded vector viewport tile cache

- The active canvas requests fixed 512 × 512 device-pixel vector tiles (plus a one-pixel antialiasing gutter) for the visible page region. Tiles are keyed by page-local coordinates and a 1/8-octave quantized render-scale bucket.
- Panning into an already visited region reuses cached tiles; only newly exposed tiles are rasterized. Small zoom changes can reuse a nearby scale bucket and are linearly resampled until a different bucket is selected.
- The worker owns a 48 MiB LRU cache of RGBA tile buffers. The UI retains up to 32 off-screen GPU tile textures (roughly 34 MiB at full tile size), in addition to every tile currently visible in the viewport; off-screen least-recently-used textures are evicted first. Worker and UI caches are per-page and are dropped when the active page changes.
- Tile rasterization stays off the egui thread. Requests are coalesced for 80 ms, and takeoff geometry continues to use the unchanged logical page coordinate system.
- Tiles include a one-pixel rendering gutter to reduce antialiasing seams at tile boundaries. Verify seams, rotated/cropped PDFs, and dense hatch/line pages on Windows before considering this renderer complete.
