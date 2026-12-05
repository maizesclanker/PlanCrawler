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

- Import and view multi-page PDF drawings.
- Navigate pages within each drawing.
- Calibrate individual pages in meters.
- Pan, zoom, and fit the drawing to the viewport.
- Record multi-segment linear paths, closed perimeters, areas, volumes, and counts.
- Select and delete measurements; undo and redo measurement additions/removals.
- Imperial is the default quantity display; metric can be selected in Preferences.
- Create color-coded takeoff items and set waste percentages.
- Review quantity totals and save/open .plan project files.

## Current limitations

This is an MVP test build, not a finished commercial takeoff system. It does not yet include Excel export, drawing markups, revision comparison, snapping, multi-zone calibration, or the AI proposal review UI. Undo/redo currently covers measurement additions and deletions in the current session, not arbitrary item edits or calibration changes.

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

