# Takeoff workflow

## Organize the right-side workspace

The right-side workspace groups **Takeoff Items** and **Properties** into one tabbed dock. Select a tab to switch its contents. Drag a tab onto another tab to change the tab order. Use **Float** to detach the active panel into its own native operating-system window. That window can be moved, resized, minimized, maximized, and placed on another monitor independently of the PlanCrawler main window. Choose **Dock** in the floating window (or close it) to return it to the right-side dock. The dock can be resized independently of the drawing canvas.


## Import and review a drawing

Import a PDF from the desktop toolbar. PlanCrawler reads the page count with PDFium and stores a reference to the source file. Select a drawing and a page from the left panel to display it in the canvas.

The PDF source is not modified. Takeoff geometry is persisted separately in the project file.

## Navigate the sheet

- **Fit page** resets the page to its fitted, centered view.
- The **Zoom** slider magnifies or reduces the sheet around the viewport center.
- Scroll the mouse wheel over the drawing to zoom around the pointer, in any tool mode.
- Hold the middle mouse button and drag to pan in any tool mode.
- In **Select / Pan** mode, clicking a PlanCrawler overlay selects it. Drag the selected overlay to move the entire element, or drag one of its control handles to move a vector point. Left-click dragging empty sheet space pans the sheet.
- Measurement geometry remains stored in page-image coordinates, so zooming and panning do not change measured quantities. The page calibration—not the view zoom—converts those coordinates into real-world lengths, areas, and volumes.
- For calibrated drawing angles, hold **Shift** while placing points in Calibrate, Linear path, Area, or Perimeter mode. Each new segment snaps to the nearest 0°, 45°, or 90° direction in real-world page coordinates; independent X/Y calibration factors are respected.

## Set a page scale

Choose a page scale from the **Page scale** drop-down in the canvas toolbar.

- **Engineering presets** include 1" = 5', 10', 20', 30', 40', 50', 60', 100', and 200'.
- **Architectural presets** include common fractional-inch scales from 1/16" = 1' through 3" = 1'.
- Standard presets use the PDF's physical page width and height (PDF points are 1/72 inch) and the rendered page dimensions to calculate the scale.
- **Custom** lets you enter a known real-world length, click the first end of that dimension, then see a live dimensioned line follow the cursor until you click the second end.

Press **A** before placing a vertex to make that point the midpoint of a circular arc between its neighboring vertices. The following vertex completes the arc. PlanCrawler displays the curved segment only; it does not draw straight construction legs from the endpoints to the midpoint. While the endpoint is still being positioned, the cursor preview follows the curve through the selected midpoint. Hold **Shift** while drawing to constrain subsequent segments to orthogonal or 45-degree directions. Snapping is calculated using the active page's calibrated X/Y factors, not the current zoom level. Pages without calibration use their native pixel aspect ratio.

The **Apply to: X / Y** checkboxes control which axis is updated. Both are selected by default. With both selected, the drawn reference uses its full length and creates a uniform scale. With X only, draw a horizontal reference dimension; with Y only, draw a vertical reference dimension. An unchecked axis keeps its previous scale, or uses the newly calculated factor when the page has not been calibrated before.

Horizontal and vertical scale factors are applied independently to linear, perimeter, area, and volume calculations. Existing project files without axis-specific values continue to use their saved uniform page scale.

Use a clear dimension or graphic scale with a known value. Avoid measurements from symbols or approximate graphics. Scales are stored per page; multiple calibration zones and scale carryover are planned.

## Add drawing markups
## Add calibrated dimensions

Choose **Dimension** from the drawing tools. Click the first measurement endpoint, click the second endpoint, then move the cursor to preview the offset dimension line and click to place it. The label uses the active page calibration and current Metric/Imperial preference. If the page is uncalibrated, the label explicitly reports page pixels. Click either endpoint or the middle offset handle to adjust the annotation; drag the whole annotation to move it. Dimensions are page markups and do not add quantities to a takeoff item.


- **Pen** creates a freehand stroke by holding the left mouse button and drawing on the page.
- **Rev cloud** creates a revision cloud by clicking its first corner, then moving the cursor to preview the changing cloud size; click the opposite corner to commit it.
- Choose Red, Blue, Green, Orange, Purple, or Black from **Markup color** before drawing.
- Drawing markups are annotations only; they do not contribute to takeoff quantities.
- Page-level Copy, Paste, and Clear actions include both takeoff measurements and drawing annotations. Undo and Redo track markup creation and clearing within the current session.

Use the **View** menu to choose which toolbar groups are visible, including drawing tools, finish controls, point-edit controls, scale controls, markup controls, and page navigation. Preferences also lets you choose cursor type and orthogonal crosshair color and line weight. The **Appearance** setting in Preferences switches between Dark and Light; the bottom OSNAP toolbar and its controls follow the selected theme.

## Keyboard shortcuts

- **Ctrl/Cmd + N** — New project (opens confirmation).
- **Ctrl/Cmd + O** — Open project.
- **Ctrl/Cmd + S** — Save project.
- **Ctrl/Cmd + Z** — Undo.
- **Ctrl/Cmd + Y** or **Ctrl/Cmd + Shift + Z** — Redo.
- **Ctrl/Cmd + C** — Copy the selected overlay.
- **Ctrl/Cmd + X** — Cut the selected overlay.
- **Ctrl/Cmd + V** — Paste a duplicate on the active page.
- **Delete** — Delete the selected overlay.
- **Escape** — Clear the current selection and unfinished points.
- **Page Up / Page Down** — Previous / next PDF page.
- **F** — Fit page.
- **V** — Select / Pan tool.
- **K** — Calibrate tool.
- **L** — Linear path tool.
- **A** — Area / Volume tool when no shape is being drawn; while drawing a path or shape, arms the next placed point as an arc midpoint.
- **W** — When drawing, finish and save the current takeoff linework or markup action (Linear, Area/Volume, Perimeter, Pen, or Rev cloud). When no drawing action is pending, start the drawing tool associated with the selected takeoff item: Linear, Area/Volume, or Count. Press W again after finishing to start another drawing in the same selected item.
- **P** — Perimeter tool.
- **T** — Count tool.
- **B** — Pen markup tool.
- **R** — Revision cloud tool.

Shortcuts are ignored while a text field or modal dialog is active. On macOS, use Command where the shortcut says Ctrl/Cmd.

## Use takeoff assemblies

A takeoff item can optionally use a reusable **Assembly preset**. Select a preset when creating the item, or choose/change the **Takeoff assembly** for an existing selected item. Presets are filtered to compatible geometry types.

The initial library includes:

- **Concrete slab** and **Sidewalk** — Area takeoffs multiplied by an editable thickness to calculate concrete volume.
- **Aggregate base** — Area multiplied by compacted depth.
- **Excavation** and **Backfill** — Area multiplied by average depth.
- **Curb and gutter** — Linear takeoff multiplied by a concrete cross-section area, plus a separate installed length output.

Assembly inputs expose their unit, default value, and optional minimum/maximum bounds. They can be overridden per takeoff item; changing one item's thickness or depth does not change another item using the same assembly. Components carry their own waste percentage and display both base and waste-adjusted quantities beneath the takeoff item's measured quantity. CSV export includes both the base takeoff schedule and its assembly component rows.

Use **Manage assemblies…** at the top of the Takeoff Items panel to open the project-level **Takeoff Assembly Editor**. Create a definition for Linear, Area, Count, or Volume geometry; select an existing definition to edit; duplicate it; or rename it by editing its name. Delete requires confirmation and unassigns any takeoff items that used the deleted definition. Changing a definition's measurement kind also unassigns existing items that are no longer compatible.

The editor lets you add, remove, and reorder output components; edit component names, output-unit labels, and waste percentages; and add/remove input parameters with editable labels, units, defaults, and optional bounds. Each component has a recursive formula builder with measured quantity, numeric constants, parameter references, and addition, subtraction, multiplication, or division. Changes are staged until **Apply changes** is pressed. The editor validates the formula tree, parameter references, ranges, and existing linked-item overrides before updating the project. A failed validation leaves the saved project definition unchanged. The editor also shows a live sample-quantity preview with component base and waste-adjusted quantities, evaluated using the definition's default parameter values.

Enable **Convert recognized input/output units** to use the units shown beside each assembly parameter and component. Parameter defaults, per-item overrides, and minimum/maximum bounds are entered in the parameter's declared unit. PlanCrawler converts recognized inputs to SI before evaluating the formula; measured takeoff quantities are already SI. Recognized component output units convert the result from SI for display and CSV export. For example, an Area takeoff multiplied by a 6-inch thickness parameter can produce cubic feet, and a Volume takeoff multiplied by a pounds-per-cubic-foot density can produce US short tons.

The initial catalogue includes metric and US customary length, area, volume, and mass units; construction aliases such as LF, SF, SY, and CY; count units such as ea; and derived units such as kg/m², lb/ft², kg/m³, g/cm³, lb/ft³, lb/yd³, kg/ea, and lb/ea. **gal** means US liquid gallons and **ton** means US short tons. Unknown/custom labels remain unconverted; dimensional checks are skipped for expressions that depend on them. Conversion of a recognized output unit also requires the inferred formula dimension to match that output unit.

Enable **Validate formula dimensions** to check recognized unit labels even when conversion is off. Addition and subtraction require matching dimensions; multiplication and division combine dimensions; and a component's recognized output unit must match the formula result. New definitions and built-in templates enable validation and conversion by default. Assemblies saved by older versions default both options to unchecked so existing projects retain their former behavior; review and enable them individually when ready. Existing project files without assembly fields continue to load with no assigned assembly.

Formula definitions remain validated expression trees in the core crate; arbitrary scripts are never evaluated. Unit conversion uses SI base values and does not change stored takeoff geometry or page calibration.

## Add a takeoff item
Choose a measurement tool even when no compatible takeoff item is selected. Linear path and Perimeter create a Linear item as needed; Area creates an Area item; Count creates a Count item. If the current item is a different kind, PlanCrawler creates and selects a new compatible item with a unique default name. Existing compatible items—including Volume items when using Area—are reused. Pen, Rev cloud, and Dimension are annotation tools and remain separate from takeoff quantities.


Create a named item in the right-hand panel and select its takeoff kind:

- **Linear** — straight or multi-segment path length.
- **Perimeter** — closed polygon boundary recorded against a Linear item.
- **Area** — polygon area.
- **Count** — discrete point count.
- **Volume** — polygon area multiplied by the item's configured depth in meters.

Linear and area/volume geometry is drawn as a series of page clicks. Choose the matching **Finish** button to commit the geometry. Volume items require a positive depth; new volume items start at 0.15 m, and this can be changed in the item editor.

Each item has a color and a waste percentage. Imperial units are the default; choose metric or imperial in Preferences. Calculations and project storage remain SI-based; the imperial choice changes presentation only.

## Select and edit page elements

Choose **Select / Pan** and click any PlanCrawler overlay to select it: a linear measurement, perimeter, area/volume polygon, count marker, pen stroke, or revision cloud. A polygon or revision cloud can be selected from its interior as well as its outline.

- Drag the selected line, path, polygon, count marker, pen stroke, or cloud to move the entire element.
- White control handles indicate editable points. Drag a handle to move that vector point; revision-cloud corner handles resize the cloud.
- Double-click a line or path segment where there is no existing vector point to insert one. The **Add point** mode is also available for precise placement on the selected path or pen stroke.
- Right-click a vector point handle and choose **Remove vector point**. The **Remove point** toolbar command is also available after selecting a handle. Linear paths and pen strokes keep at least two points; polygons keep at least three. Use **Delete** to remove an entire selected element.
- Use **Undo** or **Redo** to reverse point edits, element moves, insertions, removals, and creation/deletion of measurements or markups.

Dragging empty sheet space in Select / Pan mode pans the view. Middle-mouse drag always pans and the scroll wheel zooms around the cursor.

Undo and Redo history is session-only; it is not serialized into the project file. Reopening a project starts a fresh history. **Undo point** removes the most recently placed vertex before a new path or polygon is finished.

The PDF itself remains a read-only reference. Direct editing applies to PlanCrawler-created takeoff and markup overlays, not vector paths or text embedded in the source PDF.

### Change an object's appearance

Select a measurement or markup in **Select / Pan** mode. In the right-hand **Properties** panel, adjust:

- **Line type:** Solid, Dashed, or Dotted.
- **Line weight:** stroke thickness in screen points.
- **Line color** and **Line opacity:** independent for each object.
- **Fill color** and **Fill opacity:** used by closed area polygons and revision clouds; open paths do not have a fill.

Changes apply immediately to the selected object, are stored in the project, and can be reversed with Undo/Redo. Existing projects keep their previous item/markup colors until an object appearance color is explicitly changed.

## Check quantities

The right panel groups measurements by takeoff item. Uncalibrated pages do not contribute physical quantities; calibrate them before relying on linear, area, or volume schedules. Count markers do not require scale calibration. Review every overlay and compare representative dimensions to known plan dimensions.

## Export an estimate workbook

Choose **File → Export estimate workbook (Excel)…** and select a destination `.xlsx` file. The workbook contains four sheets:

- **Estimate Summary** — one row per takeoff item with base quantity, item waste, waste-adjusted quantity, measurement count, unscaled count, and assigned assembly.
- **Measurements** — one row per recorded measurement with takeoff item, drawing title, source PDF filename, page number/title, measurement ID, geometry type, quantity, waste, note, and creation timestamp. Unscaled length/area/volume measurements are explicitly marked and their quantity is left blank rather than estimated.
- **Component Detail** — each assigned assembly component with its declared output unit, component waste, base quantity, waste-adjusted quantity, and contributing measurement/unscaled counts.
- **Materials Summary** — component totals grouped by component name and output unit across takeoff items.

The workbook uses the current Metric/Imperial quantity preference for supported base units. Assembly components retain their declared output unit unless they use a supported SI length, area, or volume label that is converted for imperial display. Formula calculation remains in the core schedule/assembly engine, so the workbook and CSV export use the same project quantities. Review all unscaled warnings before using the file for a bid.

## Save and move a project

Use **File → Save** or **File → Save As** to save a .plan file. The File menu also provides **Open project**, **Import PDF**, **Export takeoff schedule (CSV)**, and **Export estimate workbook (Excel)**. The Edit menu provides Undo, Redo, Cut, Copy, Paste, and Delete for selected PlanCrawler overlays. The file contains the project model and external PDF paths, including assigned takeoff assemblies and their parameter overrides. For a portable project folder that includes the referenced PDFs, use **File → Export portable bundle** and **File → Import portable bundle**. Missing PDF paths can also be repaired with **Relink PDF** in the Drawings panel.


### Floating the Drawings panel

Use **Float** in the Drawings panel header to open it as an independent native OS window. Move and resize it separately from the main PlanCrawler window. Select **Dock** in the floating panel, or close that window, to return Drawings to the left side of the main workspace.
