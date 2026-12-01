# Takeoff workflow

## Import and review a drawing

Import a PDF from the desktop toolbar. PlanCrawler reads the page count with PDFium and stores a reference to the source file. Select a drawing and a page from the left panel to display it in the canvas.

The PDF source is not modified. Takeoff geometry is persisted separately in the project file.

## Navigate the sheet

- **Fit page** resets the page to its fitted, centered view.
- The **Zoom** slider magnifies or reduces the sheet around the viewport center.
- In **Select / Pan** mode, drag the sheet to move around a large plan.
- Measurement geometry remains stored in page-image coordinates, so zooming and panning do not change measured quantities.

## Calibrate a page

1. Select **Calibrate** in the canvas toolbar.
2. Click the two ends of a dimension or scale bar.
3. Enter the real distance between those points in meters.
4. PlanCrawler stores the page's pixel reference length and real-world distance.

Choose a known dimension that is legible and spans as much of the sheet as practical. Do not calibrate from a symbol or an approximate graphic scale. Calibration is stored per page; multiple calibration zones are planned.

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
