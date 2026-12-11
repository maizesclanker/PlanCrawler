# Vector PDF renderer design

_Status: vector-backed SVG page scenes are used for the active canvas. PDF content is interpreted into an ordered display list and exported as SVG; the worker rasterizes fixed-size tiles on demand for the visible page region. Paths and glyph outlines remain vector in the retained scene; embedded photographs/scans remain raster images. The old fixed 1,600-pixel full-page preview is not used by the active canvas. CI and manual Windows validation of tile seams/performance are pending._

## Objective

Display the original PDF's vector information without enlarging a fixed-resolution page bitmap. PDF paths, curves, filled shapes, text glyph outlines, clipping, and image placements should be interpreted into a retained page scene. Embedded photographs and scanned sheets remain raster images because that is how they are stored in the source PDF.

The display backend rasterizes the retained vector scene for the monitor; it never stretches the old 1,600-pixel preview after zooming. The current implementation uses resvg to rasterize 512 × 512 pixel tiles (with a one-pixel gutter) for the visible page region. Tiles are retained in bounded CPU and GPU LRU caches and reused while panning or revisiting a scale bucket.

## Current implementation

1. Read the PDF source and open it with the pinned pure-Rust zpdf parser.
2. Interpret the active page with page rotation, page resources, annotations, font resources, and embedded image resources.
3. Reject a page when the interpreter reports incomplete content rather than silently presenting a known partial page.
4. Export the ordered display list with zpdf-svg-export. PDF paths and glyph outlines remain SVG vector geometry. Embedded image objects are embedded as image data; shading/pattern handling follows the exporter/interpreter's documented behavior.
5. Transfer the parsed SVG tree to a dedicated vector-tile worker. The UI requests missing visible tile keys; the worker coalesces requests, prioritizes the newest visible tile set, rasterizes only uncached tiles, and maintains a 32 MiB CPU LRU. Only the UI thread creates egui textures; it retains up to 32 off-screen textures in addition to all currently visible tiles.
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

- PDF interpretation, SVG export, and SVG parsing happen once per drawing/page cache key, not on every pan or zoom event. The parsed vector tree is moved to a dedicated worker.
- The worker rasterizes fixed 512 × 512 pixel tiles plus a one-pixel antialiasing gutter. Tile keys use page-local X/Y coordinates and a 1/8-octave scale bucket; a nearby zoom value can reuse a cached tile with linear resampling.
- Panning into an already rendered region reuses cached tiles. Only newly exposed or uncached scale-bucket tiles require vector rasterization.
- The worker's RGBA tile cache is bounded to 48 MiB. The UI retains up to 12 off-screen GPU tile textures in addition to every tile needed for the current viewport, evicting off-screen least-recently-used textures first.
- Tile requests are coalesced for 80 ms and reprioritized toward the newest visible region. The UI thread only uploads completed tile buffers and draws cached textures.
- Tile rasterization does not call PDFium. The existing PDFium native-call mutex and runtime pin remain in place for import/thumbnail compatibility operations.
- SVG interpretation/export during page load remains synchronous; profiling will determine whether page interpretation/export also needs a cancellable background pipeline.

## Next validation and work

1. Run formatting, workspace tests, Clippy, Windows packaging, and Debian packaging on the exact integration commit.
2. On Windows, open the user's real multi-page plan PDF and inspect dense linework, small text, rotated pages, embedded scans, fills, hatches, and transparency at 100%, 200%, and 400%.
3. Compare representative pages against PDFium reference output and record known exporter differences. Do not claim full fidelity based only on successful compilation.
4. Profile page interpretation, SVG size, tile-cache hit rate, worker rasterization, and GPU texture upload on large plan sheets. Tune tile dimensions, scale buckets, and cache budgets only after measuring representative dense plan sheets.
5. Build a separate snap index from the same interpreted display list. Add endpoints, line segments, cubic curves, glyph outlines, and image bounds as snap candidates while keeping snapping tolerance screen-scale-aware.
6. Add automated fixtures for crop boxes, rotations, coordinate round trips, paths/curves, glyphs, image placements, clipping, transparency, and unsupported/partial content diagnostics.

## Historical decisions

- The original PDF remains the authoritative drawing source.
- Takeoff geometry and calibration must remain in the stable logical page coordinate space and must not depend on display texture resolution.
- A fixed 1,600-pixel preview was used temporarily after zoom-triggered PDFium rendering caused repeatable Windows crashes. The crash mitigation was to remove PDFium calls from zoom handling; this has now been superseded for the active canvas by the vector-backed SVG viewport renderer.
- Do not re-enable the old zoom-triggered PDFium full-page rendering path.
- The first PDFium page-object inventory and pdf_vector.rs coordinate/path foundations remain useful for future snapping work, but they are not the active page-display renderer.


## Superseded viewport-wide tuning

The earlier full-viewport worker used an 80 ms settle delay and an 8 MP output ceiling. This was superseded by the tile cache below; current memory bounds are enforced per tile and by the CPU/GPU LRU budgets.


## Bounded vector viewport tile cache

- The active canvas requests fixed 512 × 512 device-pixel vector tiles (plus a one-pixel antialiasing gutter) for the visible page region. Tiles are keyed by page-local coordinates and a 1/8-octave quantized render-scale bucket.
- Panning into an already visited region reuses cached tiles; only newly exposed tiles are rasterized. Small zoom changes can reuse a nearby scale bucket and are linearly resampled until a different bucket is selected.
- The worker owns a 48 MiB LRU cache of RGBA tile buffers. The UI retains up to 32 off-screen GPU tile textures (roughly 34 MiB at full tile size), in addition to every tile currently visible in the viewport; off-screen least-recently-used textures are evicted first. Worker and UI caches are per-page and are dropped when the active page changes.
- Tile rasterization stays off the egui thread. Requests are coalesced for 80 ms, and takeoff geometry continues to use the unchanged logical page coordinate system.
- Tiles include a one-pixel rendering gutter to reduce antialiasing seams at tile boundaries. Verify seams, rotated/cropped PDFs, and dense hatch/line pages on Windows before considering this renderer complete.
