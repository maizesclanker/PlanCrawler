# Takeoff workflow

## Import and review a drawing

Import a PDF from the desktop toolbar. PlanCrawler reads the page count with PDFium and stores a reference to the source file. Select a drawing and a page from the left panel to display it in the canvas.

The PDF source is not modified. Takeoff geometry is persisted separately in the project file.

## Navigate the sheet

- **Fit page** resets the page to its fitted, centered view.
- The **Zoom** slider magnifies or reduces the sheet around the viewport center.
- Scroll the mouse wheel over the drawing to zoom around the pointer, in any tool mode.
- Hold the middle mouse button and drag to pan in any tool mode.
- In **Select / Pan** mode, left-click dragging also pans the sheet.
- Measurement geometry remains stored in page-image coordinates, so zooming and panning do not change measured quantities.

## Set a page scale

Choose a page scale from the **Page scale** drop-down in the canvas toolbar.

- **Engineering presets** include 1" = 5', 10', 20', 30', 40', 50', 60', 100', and 200'.
- **Architectural presets** include common fractional-inch scales from 1/8" = 1' through 3" = 1'.
- Standard presets use the PDF's physical page width and height (PDF points are 1/72 inch) and the rendered page dimensions to calculate the scale.
- **Custom** lets you enter a known real-world length and click the two ends of that dimension on the PDF.

The **Apply to: X / Y** checkboxes control which axis is updated. Both are selected by default. With both selected, the drawn reference uses its full length and creates a uniform scale. With X only, draw a horizontal reference dimension; with Y only, draw a vertical reference dimension. An unchecked axis keeps its previous scale, or uses the newly calculated factor when the page has not been calibrated before.

Horizontal and vertical scale factors are applied independently to linear, perimeter, area, and volume calculations. Existing project files without axis-specific values continue to use their saved uniform page scale.

Use a clear dimension or graphic scale with a known value. Avoid measurements from symbols or approximate graphics. Scales are stored per page; multiple calibration zones and scale carryover are planned.

## Add drawing markups

- **Pen** creates a freehand stroke by holding the left mouse button and drawing on the page.
- **Rev cloud** creates a revision cloud by clicking two opposite corners of its rectangular extent.
- Choose Red, Blue, Green, Orange, Purple, or Black from **Markup color** before drawing.
- Drawing markups are annotations only; they do not contribute to takeoff quantities.
- Page-level Copy, Paste, and Clear actions include both takeoff measurements and drawing annotations. Undo and Redo track markup creation and clearing within the current session.

## Keyboard shortcuts

- **Ctrl/Cmd + N** — New project (opens confirmation).
- **Ctrl/Cmd + O** — Open project.
- **Ctrl/Cmd + S** — Save project.
- **Ctrl/Cmd + Z** — Undo measurement change.
- **Ctrl/Cmd + Y** or **Ctrl/Cmd + Shift + Z** — Redo measurement change.
- **Delete** — Delete the selected measurement.
- **Escape** — Clear the current selection and unfinished points.
- **Page Up / Page Down** — Previous / next PDF page.
- **F** — Fit page.
- **V** — Select / Pan tool.
- **K** — Calibrate tool.
- **L** — Linear path tool.
- **A** — Area / Volume tool.
- **P** — Perimeter tool.
- **T** — Count tool.
- **B** — Pen markup tool.
- **R** — Revision cloud tool.

Shortcuts are ignored while a text field or modal dialog is active. On macOS, use Command where the shortcut says Ctrl/Cmd.

## Add a takeoff item

Create a named item in the right-hand panel and select its takeoff kind:

- **Linear** — straight or multi-segment path length.
- **Perimeter** — closed polygon boundary recorded against a Linear item.
- **Area** — polygon area.
- **Count** — discrete point count.
- **Volume** — polygon area multiplied by the item's configured depth in meters.

Linear and area/volume geometry is drawn as a series of page clicks. Choose the matching **Finish** button to commit the geometry. Volume items require a positive depth; new volume items start at 0.15 m, and this can be changed in the item editor.

Each item has a color and a waste percentage. The quantity panel can display either metric or imperial units. Calculations and project storage remain SI-based; the imperial choice changes presentation only.

## Select, delete, undo, and redo

Choose **Select / Pan** and click near a measurement line, path, polygon edge, or count marker. Selected geometry is highlighted. Use **Delete** in the takeoff panel to remove it.

**Undo** and **Redo** track measurement additions and removals in the current application session. The undo history is not yet serialized into the project file; reopening a project starts a fresh history. **Undo point** removes the most recently placed vertex before a path or polygon is finished.

## Check quantities

The right panel groups measurements by takeoff item. Uncalibrated pages do not contribute physical quantities; calibrate them before relying on linear, area, or volume schedules. Count markers do not require scale calibration. Review every overlay and compare representative dimensions to known plan dimensions.

## Save and move a project

Save the project as a .plan file. The file contains the project model and external PDF paths. When moving the project to another workstation, copy the PDF set as well and restore the source paths. Portable asset bundling and path repair are planned.
