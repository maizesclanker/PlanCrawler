# Conversation summary — drawing interaction and dockable panels

_Dates: 2026-12-01 to 2026-12-02_

This summary consolidates the available project-chat context for the drawing editor and panel workflow. It is not a verbatim transcript.

## Drawing interaction requirements
The user requested CAD-like behavior:
- Hold **Shift** while drawing to snap to orthogonal and 45-degree angles.
- Object scale and measurements must follow the PDF page's scale, not the view-window zoom.
- Right-clicking a vector point should offer a remove-point action.
- Double-clicking a line/object where there is no vector point should insert one.
- Add a conventional Edit menu with common editing operations.

## Panel workflow
The user requested the Properties tab below Takeoff Items in the same panel, then refined this to AutoCAD/Adobe-style behavior:
- Each tab/panel should be independently movable/floating or docked.
- Make windows fully independent, AutoCAD-style.
- Drawings panel also needs a Float action.
- User asked to test panel workflows and fix issues.
- Headless egui UI tests were added for Float, Dock, tab switching, reorder, and redocking. A tab-reorder insertion-index issue was fixed.
- Native OS window movement/resizing/close behavior was not fully covered by headless tests and still needs manual validation.

## Styling and performance
The user later requested per-object line appearance:
- Solid/dashed/dotted line types.
- Line weight.
- Optional line color and opacity.
- Optional fill color and opacity for closed shapes.
- Apply to takeoff measurements and drawing markups.
- Persist styles in .plan files and include style edits in undo/redo.
- Preserve legacy colors when optional style colors are absent.
- Performance improvements included indexing page scales and takeoff item colors instead of repeated nested lookups during rendering/schedule aggregation.

## Relevant implementation history (selected commits)
- `abe7a056`: headless egui panel tests.
- `5b8ead44`: tab reorder insertion-index fix.
- `a187be4d`: redocking test coverage.
- `ed8b2dc5`: call-site fixes.
- These are historical abbreviated SHAs; inspect current `main` before relying on code layout.
