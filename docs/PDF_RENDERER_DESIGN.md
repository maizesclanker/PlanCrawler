# Vector PDF renderer design

_Status: vector-backed SVG scenes, visible-viewport tiles, page-space spatial culling, page-switch preview/recent-page caching, initial vector object snapping, and arc-only previews are active. Source commit `037a2d08a6292901433633897e89176da7131786` passed formatting, 84 workspace tests (4 AI, 35 core, 45 desktop), and Clippy. Windows x64 and Debian 13 packaging both passed. Manual Windows validation on real plans remains required._

## Objective

Display the original PDF's vector information without enlarging a fixed-resolution page bitmap. PDF paths, curves, filled shapes, text glyph outlines, clipping, and image placements should be interpreted into a retained page scene. Embedded photographs and scanned sheets remain raster images because that is how they are stored in the source PDF.

The display backend rasterizes the retained vector scene for the monitor; it never stretches the old 1,600-pixel preview after zooming. The current implementation uses resvg to rasterize 512 × 512 pixel tiles (with a one-pixel gutter) for the visible page region. Tiles are retained in bounded CPU and GPU LRU caches and reused while panning or revisiting a scale bucket.

## Current implementation

1. Read the PDF source and open it with the pinned pure-Rust zpdf parser.
2. Interpret the active page with page rotation, page resources, annotations, font resources, and embedded image resources.
3. Reject a page when the interpreter reports incomplete content rather than silently presenting a known partial page.
4. Export the ordered display list with zpdf-svg-export. PDF paths and glyph outlines remain SVG vector geometry. Embedded image objects are embedded as image data; shading/pattern handling follows the exporter/interpreter's documented behavior.
5. Transfer the parsed SVG tree to a dedicated vector-tile worker. Build a page-space uniform-grid index over SVG render nodes once on that worker. Each tile query selects only intersecting nodes, restores SVG paint order, and rasterizes those nodes with resvg. Ordinary transform-only groups are indexed down to their children; groups with opacity, clipping, masks, filters, isolation, or non-normal blending remain intact as one render unit. Each page worker retains a 16 MiB CPU LRU; the UI retains up to 12 off-screen textures in addition to the current and fallback visible tiles.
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

- PDF interpretation, SVG export, and SVG parsing happen once per drawing/page cache key, not on every pan or zoom event. The parsed vector tree and its spatial index are owned by a dedicated worker.
- The active canvas requests only fixed 512 × 512 device-pixel tiles intersecting the visible viewport, plus a one-pixel antialiasing gutter. Tile keys use page-local coordinates and quarter-octave scale buckets; nearby zoom values reuse cached tiles with linear resampling.
- The page-space spatial index uses 256-unit grid cells. Each SVG node is stored in the cells overlapped by its conservative layer/stroke bounds. Very large or unknown-bound objects are kept in a small overflow list and checked conservatively. Tile queries deduplicate candidates and sort them back into original SVG paint order.
- Transform-only groups are traversed and indexed at leaf-object granularity. Groups whose opacity, clipping, masks, filters, isolation, or blend mode changes compositing are retained as atomic render units. This avoids cutting across PDF effects while skipping irrelevant objects.
- Each page worker's RGBA tile cache is bounded to 16 MiB. The UI retains up to 12 off-screen GPU tile textures in addition to the current and fallback visible sets, evicting off-screen least-recently-used textures first.
- Page navigation keeps the outgoing page visible as a temporary backdrop. Newly rendered tiles from the selected page are composited above it, and the old page is released only when every tile intersecting the new visible viewport is ready. The cached page retains its own zoom and pan, so a revisited page restores its last view; first-time pages start from the default fit view.
- A two-entry inactive-page LRU retains recently used SVG scenes/workers and the previous viewport's GPU tiles. Inactive pages retain only their last visible GPU tiles, clear the tile scheduler state, and send an empty worker request to cancel queued work. A revisit reuses retained CPU/GPU tiles and requests what is missing. Each page worker is capped at a 16 MiB CPU RGBA LRU. Project replacement and PDF relinking clear the page caches.
- New viewport requests replace obsolete queued work; requests are coalesced for at most 8 ms and tiles nearest the visible center are rasterized first. The UI thread only uploads completed tile buffers and draws cached textures.
- Tile rasterization does not call PDFium. The existing PDFium native-call mutex and runtime pin remain in place for import/thumbnail compatibility operations.
- SVG interpretation/export during page load remains synchronous; profiling will determine whether page interpretation/export also needs a cancellable background pipeline.

## Next validation and work

1. Manually verify the latest Windows package on representative civil/site plans: PDF fidelity at multiple zoom levels, dense hatches/linework, rotated/cropped pages, navigation, page-switch caching, calibration alignment, and save/reopen.
2. Exercise each OSNAP mode individually and in combinations on endpoints, curves, intersections, circles/arcs, and dense geometry. The user has confirmed basic snapping works; this pass should focus on edge cases and precision.
3. Verify arc-only live preview and committed geometry for linear paths, areas, and perimeters. Test clockwise/counterclockwise arcs and near-collinear points.
4. Profile page interpretation, SVG size, tile-cache hit rate, worker rasterization, GPU texture upload, and memory on large plan sheets. Tune only after measuring representative sheets.
5. After field validation, add optional image-bound snaps and refine curve/arc intersections only where real drawings show a gap.
6. Add automated fixtures for crop boxes, rotations, coordinate round trips, paths/curves, glyphs, image placements, clipping, transparency, and unsupported/partial content diagnostics.

Latest source commit: `037a2d08a6292901433633897e89176da7131786`. Rust CI [50164293509](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293509) passed formatting, 84 workspace tests, and Clippy; Windows x64 packaging [50164293521](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293521) and Debian 13 packaging [50164293501](https://github.com/maizesclanker/PlanCrawler/actions/runs/50164293501) passed and uploaded artifacts. The regression plan tracks the manual checks; a package pass is not a substitute for visual validation on real PDFs.

## Spatial scene culling — 2026-12-15

- Added `VectorSceneIndex`, built once on the background tile worker from the retained usvg tree.
- Uses 256 CSS-pixel page-space grid cells and conservative unions of node layer/stroke bounds; unknown and very large nodes go through a bounded overflow list instead of being dropped.
- Candidate nodes are resolved by stable child-index paths and drawn in original depth-first SVG paint order. No PDFium calls or project coordinate changes were introduced.
- Ordinary transform-only groups can be culled at child-node granularity. Groups with opacity, clip paths, masks, filters, isolation, or non-normal blend modes are kept whole so resvg preserves their compositing semantics.
- Added tests comparing indexed tile pixels byte-for-byte with the original full-tree renderer across adjacent tiles containing transformed, clipped, and opacity groups, plus a candidate-reduction test.
- Automated verification on `051646707d8b6a305d569ab7880e24bbe88ede6f`: Rust formatting, workspace tests, and Clippy passed; Debian package passed; Windows package is still in progress. Manual testing on dense construction plans remains necessary to measure the real-world speedup.

## Historical decisions

- The original PDF remains the authoritative drawing source.
- Takeoff geometry and calibration must remain in the stable logical page coordinate space and must not depend on display texture resolution.
- A fixed 1,600-pixel preview was used temporarily after zoom-triggered PDFium rendering caused repeatable Windows crashes. The crash mitigation was to remove PDFium calls from zoom handling; this has now been superseded for the active canvas by the vector-backed SVG viewport renderer.
- Do not re-enable the old zoom-triggered PDFium full-page rendering path.
- The first PDFium page-object inventory and pdf_vector.rs coordinate/path foundations remain useful for future snapping work, but they are not the active page-display renderer.


## Superseded viewport-wide tuning

The earlier full-viewport worker used an 80 ms settle delay and an 8 MP output ceiling. This was superseded by the tile cache below; current memory bounds are enforced per tile and by the CPU/GPU LRU budgets.


## Bounded vector viewport tile cache

- The active canvas requests fixed 512 × 512 device-pixel vector tiles (plus a one-pixel antialiasing gutter) only for the visible page region. Tiles are keyed by page-local coordinates and a quarter-octave quantized render-scale bucket.
- Panning into an already visited region reuses cached tiles; only newly exposed tiles are rasterized. Small zoom changes can reuse a nearby scale bucket and are linearly resampled until a different bucket is selected.
- Each page worker owns a 16 MiB LRU cache of RGBA tile buffers. The UI retains up to 12 off-screen GPU tile textures in addition to the current and fallback visible sets; least-recently-used off-screen textures are evicted first. The active page, transition preview, and up to two recently visited inactive pages can retain their scene/worker state. Inactive pages keep the last visible viewport tiles and evict other GPU tiles.
- Tile rasterization stays off the egui thread. New requests replace queued work from abandoned viewports; empty requests cancel pending jobs if the page moves outside the viewport. The worker coalesces for at most 8 ms and prioritizes center tiles. Takeoff geometry continues to use the unchanged logical page coordinate system.
- Each tile invokes indexed resvg rendering with the retained SVG tree and a tile-sized output pixmap. Only candidate nodes whose conservative page-space bounds intersect the tile are visited; candidate order is restored to the original SVG paint order. Complex compositing groups remain atomic.
- Tiles include a one-pixel rendering gutter to reduce antialiasing seams at tile boundaries. Verify seams, rotated/cropped PDFs, and dense hatch/line pages on Windows before considering this renderer complete.

## Vector object snapping — 2026-12-15

- Added `apps/plancrawler-desktop/src/pdf_snap.rs`, a page-space snap-index subsystem built from the same retained usvg page tree used by the vector tile renderer.
- The snap index is built on its own background worker so it does not delay the first visible page tiles. It is retained in the per-page `TextureCache`, including recent-page cache entries.
- The index maps resolved SVG path coordinates through each path's absolute transform into the stable logical page coordinates used by takeoffs and calibration. It supports endpoint and primitive midpoint candidates, nearest-point projection over adaptively flattened quadratic/cubic curves, local segment/segment intersections, and recognized circular arc/circle centers and existing quadrant points.
- A 128-unit page-space uniform grid limits point/segment query work. Large segments are stored in a conservative overflow list. Intersection work is limited to the nearest 128 local candidate segments.
- Added an AutoCAD-style bottom snap bar with an OSNAP master toggle and independent END, MID, INT, NEA, CEN, and QUAD mode toggles. A distinct marker and mode abbreviation follow the cursor when a snap is active.
- Snap tolerance is converted from a fixed screen-pixel radius into page coordinates, so the snap feel should remain consistent across zoom levels. Object snaps are applied to takeoff/calibration clicks and pen input; Shift angle constraints are applied before the object-snap search.
- Current scope is SVG path geometry. Text glyphs exported as paths participate through those outlines. Embedded images are not geometrically interpreted, and image-bound snapping is not yet included. Curve nearest/intersection uses adaptive polyline approximation; circular centers/quadrants are inferred from sampled contours. Real-plan validation is still required.
- Latest source commit: `037a2d08a6292901433633897e89176da7131786`. Rust CI [50164293509](${runRust}) passed formatting, 84 workspace tests (4 AI, 35 core, 45 desktop), and Clippy. Windows x64 package [50164293521](${runWin}) and Debian 13 package [50164293501](${runDeb}) both passed and uploaded artifacts. Manual real-plan validation remains pending. The bottom bar uses `egui::Panel::bottom(...).exact_size(30.0)` and is laid out before the side docks so it spans the application width.


## Arc preview correction — 2026-12-17

- The live cursor preview already expanded three-point input into a sampled circular arc, but a second pending-overlay renderer also painted the original control points as a straight polyline. That duplicated pass caused visible straight legs from the endpoints to the midpoint.
- The pending overlay now uses completed expanded arc geometry. A trailing midpoint without its following endpoint is treated as a control point and omitted from the static pending path; the cursor-driven preview continues to draw the curve through it.
- Added two desktop tests: completed arcs do not contain direct start-to-midpoint or midpoint-to-endpoint legs; an unfinished midpoint does not create a visible control leg.
- Source commit `037a2d08a6292901433633897e89176da7131786`. Rust CI passed 84 tests, formatting, and Clippy; Windows x64 and Debian 13 packaging passed. See the run links in [the regression plan](REGRESSION_TEST_PLAN.md).
