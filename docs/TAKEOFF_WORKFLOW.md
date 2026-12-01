# Takeoff workflow

## Import and review a drawing

Import a PDF from the desktop toolbar. PlanCrawler reads the page count with PDFium and stores a reference to the source file. Select a drawing and a page from the left panel to display it in the canvas.

The PDF source is not modified. Takeoff geometry is persisted separately in the project file.

## Calibrate a page

1. Select **Calibrate** in the canvas toolbar.
2. Click the two ends of a dimension or scale bar.
3. Enter the real distance between those points in meters.
4. PlanCrawler stores the page's pixel reference length and real-world distance.

Choose a known dimension that is legible and spans as much of the sheet as practical. Do not calibrate from a symbol or an approximate graphic scale. If a sheet has multiple scales, calibrate using the region relevant to the takeoff; multiple calibration zones are planned.

## Add a takeoff item

Create a named item in the right-hand panel and select its takeoff kind:

- **Linear** — distance along a line segment. The core also supports polyline distance.
- **Area** — polygon area.
- **Count** — discrete point count.
- **Volume** — polygon area multiplied by the item's configured depth in the core model. The first desktop UI does not yet expose the depth editor.

Each item has a color and a waste percentage. The adjusted total is informational and should be reviewed before being used in an estimate.

## Record measurements

- **Length:** click a start point and an end point.
- **Area:** click each polygon vertex, then choose **Finish area**.
- **Count:** click once for each occurrence.
- **Calibrate:** click a reference start and end point, then enter its real distance.

The application stores coordinates relative to the rendered page bitmap. It does not currently perform snapping, vector extraction, or automatic edge detection.

## Check quantities

The right panel groups measurements by takeoff item. Uncalibrated pages do not contribute physical quantities; calibrate them before relying on the schedule. Review every overlay and compare representative dimensions to known plan dimensions.

## Save and move a project

Save the project as a .plan file. The file contains the project model and external PDF paths. When moving the project to another workstation, copy the PDF set as well and restore the source paths. Portable asset bundling and path repair are planned.
