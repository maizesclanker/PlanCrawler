# PlanCrawler manual regression test plan

_Latest user-reported manual baseline: the user confirmed that the pre-conversion Windows build was tested and working. SI-backed unit conversion passed Rust CI (format, workspace tests, Clippy) on source `f60c90eac64f728455f6ccb6084c8f79c383c377`. The Excel workbook source is `33cf935cf0c6e02ac301fd57640911addf95dfc8`; Rust CI [50418647670](https://github.com/maizesclanker/PlanCrawler/actions/runs/50418647670) passed formatting, workspace tests, and Clippy. Latest-main Windows package run [50419375325](https://github.com/maizesclanker/PlanCrawler/actions/runs/50419375325) is underway; manual workbook regression has not been completed.

This checklist supplements CI and should be run against the latest Windows x64 package on the user's target machine. A Debian 13 package is also produced in CI, but the user currently tests primarily on Windows. CI cannot prove visual fidelity on real PDFs, native window-manager behavior, or every live egui interaction.

## Automated verification already completed

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all --check` | Passed | [Rust CI run](https://github.com/maizesclanker/PlanCrawler/actions/runs/47591139471) |
| `cargo test --workspace --all-targets` | Passed: 40 tests, 0 failures | Same run |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed | Same run |
| Debian 13-compatible x86_64 package | Built and uploaded | [Debian workflow](https://github.com/maizesclanker/PlanCrawler/actions/runs/47591139531) |
| Windows x64 package | Built and uploaded | [Windows workflow](https://github.com/maizesclanker/PlanCrawler/actions/runs/47591139537) |

Test breakdown from the Rust CI log: 4 AI tests, 16 core tests, and 20 desktop tests. The desktop tests include five headless panel UI tests.

## Latest automated verification — source commit `90b1a180c4d027da86f027d1d6fb43888e92add8`

| Check | Result | Evidence |
|---|---|---|
| Rust formatting | Passed | [Rust CI run 50176116472](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116472) |
| Workspace tests | Passed: 96 total (4 AI, 42 core, 50 desktop) | Same run; includes W shortcut, assembly formula and backwards-compatibility tests |
| Clippy | Passed | Same run |
| Debian 13 x86_64 package | Built and uploaded | [Debian workflow 50176116461](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116461) |
| Windows x64 package | Built and uploaded | [Windows workflow 50176116459](https://github.com/maizesclanker/PlanCrawler/actions/runs/50176116459) |

## Latest automated verification — keyboard shortcuts and Escape-to-Select, source commit `f9a531c5ff68633bd7cabfe54a2086094637ec63`

| Check | Result | Evidence |
|---|---|---|
| Rust formatting | Passed | [Rust CI run 50385254253](https://github.com/maizesclanker/PlanCrawler/actions/runs/50385254253) |
| Workspace tests | Passed: 105 total (4 AI, 42 core, 59 desktop) | Same run |
| Clippy | Passed | Same run |
| Windows x64 package | Running; manual UI checks pending | [Windows build run 50385746468](https://github.com/maizesclanker/PlanCrawler/actions/runs/50385746468) |

## Before testing

- [ ] Download the latest successful Windows x64 artifact from the workflow above.
- [ ] Extract it to a clean directory; do not overwrite an older test installation.
- [ ] Launch PlanCrawler and confirm the main window opens without a missing-PDFium-library error.
- [ ] Use a non-confidential sample PDF with at least one dimension that can be calibrated.
- [ ] Create a disposable project file for save/reopen checks.

## Manual regression checklist

### Startup, PDF and project persistence

- [ ] Launch packaged app on Windows x64.
- [ ] Import a multi-page PDF and switch between pages.
- [ ] Confirm page rendering, thumbnails, zoom, fit-to-page, and drag pan.
- [ ] Save a `.plan` file, close the application, reopen it, and confirm drawing references, takeoff items, geometry, calibration, and styles remain intact.
- [ ] Verify orphan measurement/markup references and invalid geometry are rejected without overwriting an existing `.plan` file.
- [ ] Verify unsupported older/future schema versions are rejected without modification.
- [ ] Move a project file together with its PDFs and verify relative references resolve beside the project file.
- [ ] Open a project with a missing PDF; verify the Drawings panel identifies the missing source and offers Relink PDF.
- [ ] Relink to a PDF with the same page count; verify measurements/calibration remain mapped to the same pages and the repaired path persists after save/reopen.
- [ ] Attempt to relink to a PDF with a different page count; verify the app rejects the change and leaves the original reference untouched.

### Keyboard shortcuts
- [ ] Open Preferences → Keyboard shortcuts; verify every existing project, edit, page-navigation, and tool shortcut is listed with its current default.
- [ ] Verify the window itself suppresses all underlying shortcuts while open; typing or pressing Escape during capture must not start, finish, or cancel a drawing command in the canvas.
- [ ] Press Escape during an active linear/area/perimeter/markup operation; verify pending geometry is cancelled, Pan/Selection is active, and middle-mouse pan still works.
- [ ] Reassign several bindings, including a Ctrl/Cmd combination, Shift combination, and a tool key; verify each new binding immediately invokes only its assigned action.
- [ ] Try assigning a key combination already used by another action; verify the conflict is rejected with a useful message. Verify the intentional contextual A bindings still work for Area while idle and arc midpoint while drawing.
- [ ] Clear a binding and verify the command no longer responds to that key. Bind Dimension and verify it activates the annotation tool.
- [ ] Close/reopen PlanCrawler; verify custom bindings and cleared actions persist. Restore defaults and verify the original bindings return, including Escape.
- [ ] While a text field, rename editor, modal prompt, or key-capture window has focus, verify normal shortcuts do not fire unexpectedly; captured keys must only update the selected binding.

### W start/finish command
### Dimension tool, theme, and automatic takeoff items

- [ ] Select Dimension; place two endpoints and a third offset point. Verify live preview, extension lines, arrowheads, and a readable length label.
- [ ] Verify calibrated dimensions report correct Metric and Imperial values, including pages with independent X/Y scale factors.
- [ ] On an uncalibrated page, verify the dimension reports page pixels and clearly indicates it is uncalibrated.
- [ ] Verify dimensions persist through save/reopen, page-markup copy/paste, undo/redo, and whole-object dragging.
- [ ] Select a dimension; drag each endpoint handle and the middle offset handle. Verify the label updates and the offset handle repositions the dimension line.
- [ ] Switch between Dark and Light in Preferences. Verify panels, menus, bottom OSNAP bar, button states, and dimension labels remain legible and use the selected theme.
- [ ] With no selected takeoff item, activate Linear path, Area, Perimeter, and Count. Verify a compatible item is created and selected before geometry is committed.
- [ ] Select an incompatible takeoff item, activate another takeoff tool, and verify a new compatible item with a unique name is created. Verify compatible items are reused, including Volume for Area.
- [ ] Verify Pen, Rev cloud, and Dimension remain annotation-only and do not create takeoff items.


- [ ] Select a Linear takeoff item and press W with no pending action; verify Linear path mode starts and is ready to accept clicks.
- [ ] Draw a multi-segment linear path, press W, and verify it is committed once; press W again and verify a new empty path starts in the same item.
- [ ] Repeat for Area, Volume, and Perimeter items; verify the correct drawing tool starts and W commits only valid geometry (invalid/incomplete geometry remains pending with a clear message).
- [ ] Select a Count item and press W; verify Count mode starts and clicks add markers directly to that item.
- [ ] Draw a Pen stroke, press W while the mouse is held, and verify the stroke is saved once and the remainder of that same drag does not create another stroke.
- [ ] Create a revision cloud, press W while its live cursor preview is active, and verify the preview bounds are saved as one markup.
- [ ] Verify W does not interrupt a two-point calibration; it should ask for the second endpoint or Escape to cancel.
- [ ] Verify W does nothing destructive while text input or a modal dialog has keyboard focus.

### Takeoff assemblies and formulas

- [ ] Create a new project and verify standard assembly presets are available; load an older project without the assembly fields and verify it opens with no assigned assembly, then install the standard library from the Takeoff panel.
- [ ] Create an Area item with Concrete slab preset; calibrate the page, draw a 100 m² test area, and verify the default 0.15 m depth calculates 15 m³ concrete before waste.
- [ ] Change the slab thickness override to 0.20 m and verify only that takeoff item's component quantity changes to 20 m³.
- [ ] Verify Sidewalk, Aggregate base, Excavation, Backfill, and Curb and gutter presets use the correct compatible measurement kind, parameter unit, and output unit.
- [ ] Verify the built-in component waste factors are applied and both base and waste-adjusted component quantities appear in the takeoff panel and CSV.
- [ ] Assign an assembly to multiple takeoff items; change one item's parameters and verify the other item's overrides remain independent.
- [ ] Verify invalid parameter ranges, unknown parameter references, division by zero, non-finite formulas, and assembly/measurement-kind mismatches are rejected with a clear error.
- [ ] Save/reopen the project and verify assembly definitions, item links, parameter overrides, and component quantities are preserved.
- [ ] Open Manage assemblies; create one definition for each measurement kind, rename it, duplicate it, and verify the duplicate receives a new ID and remains independent.
- [ ] Add an input parameter; edit its label, unit, default, minimum, and maximum; verify invalid bounds/default combinations block Apply.
- [ ] Add multiple output components; edit names, units, waste, and formulas; move components up/down; remove a component; verify order and settings persist after Apply and save/reopen.
- [ ] Build formulas using measured quantity, constants, input parameters, and nested arithmetic; verify unknown parameter references, division by zero, negative outputs, and non-finite values cannot be applied.
- [ ] Change the formula preview sample quantity and verify component base/waste outputs update immediately using default parameter values; compare against a hand calculation.
- [ ] Narrow a parameter's range below an already-linked takeoff item's override; verify Apply is blocked and the existing project definition is unchanged.
- [ ] Delete a saved assembly and verify the confirmation explains linked items will be unassigned; confirm deletion and verify item overrides are cleared and the project still validates.
- [ ] Change a linked assembly's measurement kind and Apply; verify incompatible takeoff items are detached rather than left referencing an invalid definition.
- [ ] Close and reopen the editor with unsaved draft changes; verify only changes explicitly applied to the project are persisted.
- [ ] Verify built-in assemblies and newly created definitions have **Validate formula dimensions** enabled by default.
- [ ] Confirm Area × depth produces a Volume output and Linear × cross-section area produces a Volume output without validation errors.
- [ ] Attempt to add/subtract incompatible dimensions (for example, Area + Length); verify Apply is blocked and the error identifies the incompatible operation.
- [ ] Change a valid component output from m³ to m²; verify the output-dimension mismatch blocks Apply.
- [ ] Verify LF, SF, CY, metric length/area/volume labels, and ea are recognized as their expected dimensions.
- [ ] Disable dimensional validation and verify a legacy/custom formula can still be saved when its labels are not recognized.
- [ ] Open a project created before dimensional validation; verify its assemblies default to unchecked and remain loadable. Enable validation on a compatible definition, save, reopen, and confirm the setting persists.
- [ ] Use an unknown/custom unit label in a parameter or output; verify the expression is not dimension-checked and no conversion is implied.
- [ ] Verify Convert recognized input/output units is enabled by default on new assemblies and disabled on older serialized assemblies.
- [ ] Enter 6 inches as an Area assembly thickness and verify a 100 m² takeoff returns the equivalent cubic-foot output; verify defaults, overrides, and parameter bounds are interpreted in inches.
- [ ] Verify area conversions among m², ft²/SF, yd²/SY, acres, and hectares; verify length conversions among mm, cm, m, inches, feet/LF, and yards.
- [ ] Verify volume conversions among m³, ft³/CF, yd³/CY, litres, US gallons, and US fluid ounces.
- [ ] Verify mass conversions among kg, g, lb, oz, metric tonnes, and US short tons. Confirm ton means US short ton and gal means US liquid gallon in the editor/help text.
- [ ] Verify Volume × lb/ft³ and Count × lb/ea produce the correct short-ton and mass totals. Verify density units such as kg/m³ and g/cm³ are dimensionally recognized.
- [ ] Disable conversion on a legacy assembly and verify the prior numeric behavior is preserved; enable conversion and verify the same definition uses declared input/output units after save/reopen.
- [ ] Verify component waste is applied after output conversion and matches a hand calculation.

### Excel estimate workbook export

- [ ] Verify **File → Export estimate workbook (Excel)…** opens a save dialog with an .xlsx filename/filter and updates the status line on success/failure.
- [ ] Open the exported workbook in Microsoft Excel and/or LibreOffice Calc; verify it opens without repair warnings and contains Estimate Summary, Measurements, Component Detail, and Materials Summary sheets.
- [ ] Reconcile the Estimate Summary quantities, units, item waste percentages, waste-adjusted totals, measurement counts, unscaled counts, and assembly names against the takeoff panel and CSV export.
- [ ] Verify the Measurements sheet has one row per recorded measurement and contains the takeoff item, drawing title, PDF filename, page number/title, measurement ID, geometry type, quantity/unit, waste, note, and timestamp.
- [ ] Verify a calibrated Linear, Area, Perimeter, and Volume measurement is calculated from the same page scale and depth used by the project schedule. Compare against a hand calculation.
- [ ] Remove page calibration from a length/area/volume drawing; verify the detailed row says UNSCALED, leaves quantity blank, the summary increments the unscaled count, and the note warns that it is excluded from calibrated totals. Confirm Count measurements remain countable without calibration.
- [ ] Assign a takeoff assembly and verify the Component Detail sheet contains each component with its declared unit, component waste, base quantity, waste-adjusted quantity, and source counts.
- [ ] Verify Materials Summary groups rows by component name and declared output unit across takeoff items, and totals base/waste-adjusted amounts without combining unlike units.
- [ ] Verify waste is applied once at the correct level: item waste to base takeoff rows, component waste to assembly components. Compare the materials rollup to component detail.
- [ ] Switch Preferences between Imperial and Metric and export both workbooks; verify supported base units change display and component units remain correct.
- [ ] Export a project with no assemblies and a project with no measurements; verify all four sheets still exist with their headers and no invalid/placeholder quantity totals.
- [ ] Export a project with a legacy assembly definition, custom unit labels, and a converted assembly; verify all displayed output units and quantities match the project schedule without implicit conversion of unknown labels.
- [ ] Verify worksheet header filters, frozen header rows/columns, number formatting, and warning visibility on a long drawing set.

### Measurement and scale

- [ ] Confirm a new project displays Imperial units by default.
- [ ] Calibrate a known horizontal dimension and verify the displayed length.
- [ ] Calibrate a vertical dimension independently; verify X/Y calibration behavior.
- [ ] Measure a known linear path, perimeter, area, and volume/depth; compare with hand calculations.
- [ ] Switch to Metric and back to Imperial; verify values convert without changing stored geometry.
- [ ] Zoom and pan repeatedly while measuring; verify page geometry and quantities remain unchanged.
- [ ] Hold Shift while drawing horizontal, vertical, and diagonal segments; verify 0°, 45°, and 90° snapping in page coordinates.
- [ ] Verify Count quantities do not require page calibration.

### Arc midpoint input

- [ ] Draw a linear path with a midpoint arc using `A`; verify the curve passes through the selected midpoint and preserves both endpoints.
- [ ] While drawing that arc, verify no straight construction legs appear between the start, midpoint, and end; only the curved segment should be visible.
- [ ] Move the cursor after placing the midpoint but before placing the endpoint; verify the live curve updates and no straight midpoint control leg is shown.
- [ ] Finish the arc and verify the committed measurement contains only the curved path.
- [ ] Repeat with clockwise and counterclockwise curvature.
- [ ] Repeat inside an Area / Volume polygon and a Perimeter polygon; verify area/perimeter closure and calculated quantities.
- [ ] Try near-collinear points and very short segments; verify the app remains responsive and geometry does not produce visible spikes or invalid results.
- [ ] Cancel or clear unfinished geometry after arming an arc; begin a new shape and verify no stale arc state carries over.
- [ ] Confirm `A` still activates Area / Volume when no shape is actively being drawn.

### Preferences and View menu

- [ ] Open Preferences and select Arrow, Crosshair, Hand, Move, and Text cursor; verify each selection applies and the menu closes/responds.
- [ ] In Preferences, disable recovery autosave; make a project edit and verify no new snapshot is written after the quiet period.
- [ ] Re-enable recovery autosave and test each interval (2/5/10/30/60 seconds); verify snapshot timing and persistence after restarting the app.
- [ ] Confirm Preferences shows the recovery snapshot count and storage folder; verify existing recovery candidates still prompt for Restore/Discard while autosave is disabled.
- [ ] Toggle orthogonal crosshair visibility.
- [ ] Change crosshair color and line weight; verify visibility and contrast at multiple zoom levels.
- [ ] Change units and verify the preference is retained after restarting, if persistence is intended.
- [ ] Open View and toggle each toolbar group independently.
- [ ] Toggle multiple groups in combination; verify layout does not collapse or leave unusable gaps.
- [ ] Confirm hidden toolbar actions remain available through menus or keyboard shortcuts.

### Editing, appearance and panels

- [ ] Select and move a measurement; drag individual vector points.
- [ ] Double-click a segment to insert a point; right-click a point and remove it.
- [ ] Verify minimum point counts prevent invalid paths/polygons.
- [ ] Change line pattern, line weight, line color/opacity, and fill color/opacity; save/reopen and verify persistence.
- [ ] Verify Undo/Redo restores geometry and appearance edits within the current session.
- [ ] Float and dock Takeoff Items and Properties; reorder tabs and verify neither panel is lost.
- [ ] Float the Drawings panel, move/resize its native window, close it, and verify it returns to the main window.
- [ ] Repeat floating-panel tests with the Linux window manager at different screen sizes.

### Export

- [ ] Export a CSV schedule and open it in a spreadsheet application.
- [ ] Verify item names, quantities, units, waste-adjusted totals, and quoting of commas/quotes/newlines.

## Results and issue reporting

For each failed item, record the app version, Debian version, steps, expected result, actual result, and (if possible) a screenshot using a non-confidential sample drawing. Do not attach customer-confidential plan sets to public issues or the repository.

A clean CI run is not a substitute for these checks. Mark a checkbox complete only after the behavior has been observed in the packaged desktop application.


### Portable project bundles

- [ ] Export a saved project containing multiple PDFs, including source PDFs with identical filenames in different directories.
- [ ] Verify the bundle contains `project.plan`, `manifest.json`, and one UUID-named PDF per drawing.
- [ ] Verify exported project paths are relative and the original project file and source PDFs remain unchanged.
- [ ] Import the bundle into a new parent directory; open every drawing and verify page counts, calibration, measurements, and markups.
- [ ] Export and import a project whose source references were originally relative to its `.plan` file.
- [ ] Verify export fails cleanly when a referenced PDF is missing and leaves no partial bundle.
- [ ] Verify import rejects missing assets, byte-size mismatches, malformed/unsupported manifests, duplicate or mismatched drawing entries, traversal paths, and symbolic links.
- [ ] Verify import/export refuse existing destinations and preserve existing files.
- [ ] Verify a failed import removes its partially copied destination folder.
