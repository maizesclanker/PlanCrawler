# PlanCrawler for Windows — test build

This is an early development build of PlanCrawler for Windows 10/11 x64. ZIP filenames include the application version, for example `PlanCrawler-Windows-x64-v0.1.0.zip`.

## Run

1. Extract the complete ZIP archive to a folder you can write to.
2. Keep PlanCrawler.exe and pdfium.dll side by side.
3. Double-click PlanCrawler.exe.
4. Use Import PDF to load a construction drawing.
5. Calibrate the page from a known dimension before relying on measured quantities.

Do not move pdfium.dll out of the application folder. It is the native PDF renderer required by the PDF viewer.

## Included features

- Import and view multi-page PDF drawings with page navigation.
- Calibrate individual pages from known dimensions; imperial is the default display and metric is available in Preferences.
- Record linear paths, closed perimeters, areas, volumes, and count markers.
- Hold Shift to snap drawing segments to orthogonal and 45-degree directions.
- Press **A** while drawing a path or shape to make the next placed point the midpoint of a circular arc; press **W** to finish an Area / Volume shape.
- Create pen and revision-cloud drawing markups.
- Select, move, and reshape overlays; add or remove vector points, with undo and redo.
- Configure line type, line weight, line and fill colors, and opacity in Properties.
- Choose cursor type and orthogonal crosshair color/weight in Preferences.
- Use the View menu to choose which toolbar groups are visible.
- Export takeoff schedules to CSV and save/open .plan project files.

## Current limitations

This is an MVP test build, not a finished commercial takeoff system. The new Excel workbook export still needs Windows-package verification and hands-on review. Revision comparison, multi-zone calibration, and the AI proposal review UI remain planned.

The project stores paths to original PDF files rather than embedding the PDFs. Keep source drawings accessible when reopening a saved project.

## AI integration

Manual takeoff works without an API key. The AI provider crate is not yet connected to a desktop AI button. API keys must never be written into a project file or committed to the repository.

## Reporting issues

Please include:
- Windows version and architecture.
- The steps you took.
- Whether the app opened and whether PDF import worked.
- Any error message (redact API keys and confidential drawing information).
- A minimal sample PDF only when you are authorized to share it.


The bundled PDFium runtime is pinned to PDFium 8125 to match the exact `pdfium-render 0.9.6` binding configuration. Keep the executable and `pdfium.dll` side by side; do not replace the DLL with an arbitrary newer build.
