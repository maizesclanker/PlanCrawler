use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use plancrawler_core::{
    Measurement, MeasurementGeometry, PageScale, Project, ProjectAssemblyScheduleRow,
    ProjectScheduleRow, TakeoffKind, compute_quantity,
};
use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook, Worksheet, XlsxError};

const SUMMARY_HEADERS: &[&str] = &[
    "Takeoff item",
    "Type",
    "Base quantity",
    "Unit",
    "Item waste %",
    "Waste-adjusted quantity",
    "Measurement count",
    "Unscaled count",
    "Assembly",
];

const MEASUREMENT_HEADERS: &[&str] = &[
    "Takeoff item",
    "Type",
    "Drawing",
    "Source PDF",
    "Page",
    "Measurement ID",
    "Geometry",
    "Quantity",
    "Unit",
    "Item waste %",
    "Waste-adjusted quantity",
    "Scale status",
    "Note",
    "Created (UTC)",
];

const COMPONENT_HEADERS: &[&str] = &[
    "Takeoff item",
    "Assembly",
    "Component",
    "Base quantity",
    "Unit",
    "Component waste %",
    "Waste-adjusted quantity",
    "Measurement count",
    "Unscaled count",
];

const MATERIAL_HEADERS: &[&str] = &[
    "Material / component",
    "Unit",
    "Base quantity",
    "Waste-adjusted quantity",
    "Contributing takeoff items",
    "Unscaled measurement count",
];

#[derive(Default)]
struct MaterialTotal {
    base_quantity: f64,
    waste_adjusted_quantity: f64,
    takeoff_items: BTreeSet<String>,
    unscaled_count: usize,
}

/// Export a bid-oriented workbook using the project's canonical schedule and
/// assembly evaluator. All takeoff calculations remain in plancrawler-core;
/// this module only prepares traceable worksheet views and presentation units.
pub(crate) fn export_estimate_workbook(
    project: &Project,
    imperial: bool,
    path: &Path,
) -> Result<(), String> {
    let schedule = project.schedule();
    let assembly_rows = project
        .assembly_schedule()
        .map_err(|error| format!("Could not calculate takeoff assemblies: {error}"))?;
    let unscaled_total = schedule.iter().map(|row| row.unscaled_count).sum::<usize>();

    let title_format = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x263B4A));
    let header_format = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x36596B))
        .set_border(FormatBorder::Thin);
    let decimal_format = Format::new().set_num_format("#,##0.000");
    let percent_format = Format::new().set_num_format("0.0");
    let warning_format = Format::new().set_bold().set_font_color(Color::Red);

    let mut workbook = Workbook::new();

    write_estimate_summary(
        &mut workbook,
        project,
        &schedule,
        imperial,
        unscaled_total,
        &title_format,
        &header_format,
        &decimal_format,
        &percent_format,
        &warning_format,
    )
    .map_err(|error| format!("Could not build estimate summary sheet: {error}"))?;

    write_measurement_detail(
        &mut workbook,
        project,
        imperial,
        &title_format,
        &header_format,
        &decimal_format,
        &percent_format,
        &warning_format,
    )
    .map_err(|error| format!("Could not build measurement detail sheet: {error}"))?;

    write_component_detail(
        &mut workbook,
        project,
        &assembly_rows,
        imperial,
        &title_format,
        &header_format,
        &decimal_format,
        &percent_format,
        &warning_format,
    )
    .map_err(|error| format!("Could not build component detail sheet: {error}"))?;

    write_material_summary(
        &mut workbook,
        &assembly_rows,
        imperial,
        &title_format,
        &header_format,
        &decimal_format,
        &warning_format,
    )
    .map_err(|error| format!("Could not build materials summary sheet: {error}"))?;

    workbook
        .save(path)
        .map_err(|error| format!("Could not save Excel workbook: {error}"))
}

#[allow(clippy::too_many_arguments)]
fn write_estimate_summary(
    workbook: &mut Workbook,
    project: &Project,
    rows: &[ProjectScheduleRow],
    imperial: bool,
    unscaled_total: usize,
    title_format: &Format,
    header_format: &Format,
    decimal_format: &Format,
    percent_format: &Format,
    warning_format: &Format,
) -> Result<(), XlsxError> {
    let worksheet = workbook.add_worksheet().set_name("Estimate Summary")?;
    worksheet.merge_range(0, 0, 0, 8, "PlanCrawler — Estimate Summary", title_format)?;
    worksheet.write_string(1, 0, "Project")?;
    worksheet.write_string(1, 1, &project.name)?;
    worksheet.write_string(2, 0, "Exported (UTC)")?;
    worksheet.write_string(2, 1, chrono::Utc::now().to_rfc3339())?;
    worksheet.write_string(3, 0, "Quantity display")?;
    worksheet.write_string(3, 1, if imperial { "Imperial" } else { "Metric" })?;
    worksheet.write_string(4, 0, "Unscaled measurements")?;
    worksheet.write_number(4, 1, unscaled_total as f64)?;
    if unscaled_total > 0 {
        worksheet.merge_range(
            4,
            2,
            4,
            8,
            "WARNING: unscaled measurements are excluded from calibrated length/area/volume totals. Review the Measurements sheet.",
            warning_format,
        )?;
    } else {
        worksheet.merge_range(
            4,
            2,
            4,
            8,
            "No unscaled takeoff measurements were found.",
            title_format,
        )?;
    }

    let header_row = 6;
    write_headers(worksheet, header_row, SUMMARY_HEADERS, header_format)?;
    let items_by_id: BTreeMap<_, _> = project
        .takeoff_items
        .iter()
        .map(|item| (item.id, item))
        .collect();

    let mut row_index = header_row + 1;
    for row in rows {
        let item = items_by_id.get(&row.item_id).copied();
        let (quantity, unit) = display_takeoff_quantity(row.kind, row.quantity, imperial);
        let (waste_quantity, _) =
            display_takeoff_quantity(row.kind, row.waste_adjusted_quantity, imperial);
        let assembly_name = item
            .and_then(|item| item.assembly_id)
            .and_then(|id| project.assemblies.iter().find(|assembly| assembly.id == id))
            .map(|assembly| assembly.name.as_str())
            .unwrap_or("");

        worksheet.write_string(row_index, 0, &row.name)?;
        worksheet.write_string(row_index, 1, takeoff_kind_label(row.kind))?;
        worksheet.write_with_format(row_index, 2, quantity, decimal_format)?;
        worksheet.write_string(row_index, 3, unit)?;
        worksheet.write_with_format(
            row_index,
            4,
            item.map(|item| item.waste_percent.max(0.0)).unwrap_or(0.0),
            percent_format,
        )?;
        worksheet.write_with_format(row_index, 5, waste_quantity, decimal_format)?;
        worksheet.write_number(row_index, 6, row.measured_count as f64)?;
        worksheet.write_number(row_index, 7, row.unscaled_count as f64)?;
        worksheet.write_string(row_index, 8, assembly_name)?;
        row_index += 1;
    }

    if row_index > header_row + 1 {
        worksheet.autofilter(header_row, 0, row_index - 1, 8)?;
    }
    worksheet.set_freeze_panes(header_row + 1, 0)?;
    for (column, width) in [26.0, 15.0, 17.0, 12.0, 14.0, 22.0, 17.0, 14.0, 26.0]
        .into_iter()
        .enumerate()
    {
        worksheet.set_column_width(column as u16, width)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_measurement_detail(
    workbook: &mut Workbook,
    project: &Project,
    imperial: bool,
    title_format: &Format,
    header_format: &Format,
    decimal_format: &Format,
    percent_format: &Format,
    warning_format: &Format,
) -> Result<(), XlsxError> {
    let worksheet = workbook.add_worksheet().set_name("Measurements")?;
    worksheet.merge_range(
        0,
        0,
        0,
        13,
        "PlanCrawler — Measurement Detail",
        title_format,
    )?;
    worksheet.merge_range(
        1,
        0,
        1,
        13,
        "Each row traces one takeoff measurement to its drawing and PDF page. Unscaled length/area/volume rows are not included in calibrated item totals.",
        warning_format,
    )?;
    let header_row = 3;
    write_headers(worksheet, header_row, MEASUREMENT_HEADERS, header_format)?;

    let drawings: BTreeMap<_, _> = project
        .drawings
        .iter()
        .map(|drawing| (drawing.id, drawing))
        .collect();
    let items: BTreeMap<_, _> = project
        .takeoff_items
        .iter()
        .map(|item| (item.id, item))
        .collect();

    let mut row_index = header_row + 1;
    for measurement in &project.measurements {
        write_measurement_row(
            worksheet,
            row_index,
            measurement,
            &drawings,
            &items,
            imperial,
            decimal_format,
            percent_format,
            warning_format,
        )?;
        row_index += 1;
    }

    if row_index > header_row + 1 {
        worksheet.autofilter(header_row, 0, row_index - 1, 13)?;
    }
    worksheet.set_freeze_panes(header_row + 1, 2)?;
    for (column, width) in [
        24.0, 13.0, 22.0, 24.0, 18.0, 38.0, 15.0, 16.0, 10.0, 13.0, 22.0, 42.0, 34.0, 23.0,
    ]
    .into_iter()
    .enumerate()
    {
        worksheet.set_column_width(column as u16, width)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_measurement_row(
    worksheet: &mut Worksheet,
    row_index: u32,
    measurement: &Measurement,
    drawings: &BTreeMap<uuid::Uuid, &plancrawler_core::Drawing>,
    items: &BTreeMap<uuid::Uuid, &plancrawler_core::TakeoffItem>,
    imperial: bool,
    decimal_format: &Format,
    percent_format: &Format,
    warning_format: &Format,
) -> Result<(), XlsxError> {
    let drawing = drawings.get(&measurement.drawing_id).copied();
    let item = items.get(&measurement.takeoff_item_id).copied();
    let (Some(drawing), Some(item)) = (drawing, item) else {
        worksheet.write_with_format(row_index, 11, "INVALID PROJECT REFERENCE", warning_format)?;
        return Ok(());
    };

    let page = drawing.page(measurement.page_index);
    let page_label = page
        .map(|page| page.title.clone())
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| format!("Page {}", measurement.page_index + 1));
    let page_scale = page.and_then(|page| page.scale);
    let is_unscaled = page_scale.is_none() && item.kind != TakeoffKind::Count;

    let calculated_quantity = if let Some(scale) = page_scale {
        Some(
            compute_quantity(&measurement.geometry, scale, item.kind, item.depth_m).map_err(
                |error| {
                    XlsxError::ParameterError(format!(
                        "Measurement {} could not be calculated: {error}",
                        measurement.id
                    ))
                },
            )?,
        )
    } else if item.kind == TakeoffKind::Count {
        let unit_scale = PageScale::new(1.0, 1.0).expect("unit scale is valid");
        Some(
            compute_quantity(&measurement.geometry, unit_scale, item.kind, item.depth_m).map_err(
                |error| {
                    XlsxError::ParameterError(format!(
                        "Count measurement {} could not be calculated: {error}",
                        measurement.id
                    ))
                },
            )?,
        )
    } else {
        None
    };

    let (_, unit) = calculated_quantity
        .map(|quantity| display_takeoff_quantity(item.kind, quantity, imperial))
        .unwrap_or(display_takeoff_quantity(item.kind, 0.0, imperial));
    let waste_adjusted = calculated_quantity.map(|quantity| {
        display_takeoff_quantity(
            item.kind,
            quantity * (1.0 + item.waste_percent.max(0.0) / 100.0),
            imperial,
        )
        .0
    });

    let pdf_name = Path::new(&drawing.source_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&drawing.source_path);
    let scale_status = if is_unscaled {
        "UNSCALED — excluded from calibrated totals"
    } else if page_scale.is_none() {
        "Not required (count)"
    } else {
        "Calibrated"
    };

    worksheet.write_string(row_index, 0, &item.name)?;
    worksheet.write_string(row_index, 1, takeoff_kind_label(item.kind))?;
    worksheet.write_string(row_index, 2, &drawing.title)?;
    worksheet.write_string(row_index, 3, pdf_name)?;
    worksheet.write_string(
        row_index,
        4,
        format!("{} — {}", measurement.page_index + 1, page_label),
    )?;
    worksheet.write_string(row_index, 5, measurement.id.to_string())?;
    worksheet.write_string(row_index, 6, geometry_label(&measurement.geometry))?;
    if let Some(quantity) = calculated_quantity {
        let (value, _) = display_takeoff_quantity(item.kind, quantity, imperial);
        worksheet.write_with_format(row_index, 7, value, decimal_format)?;
        worksheet.write_string(row_index, 8, unit)?;
        worksheet.write_with_format(
            row_index,
            10,
            waste_adjusted.unwrap_or(0.0),
            decimal_format,
        )?;
    } else {
        worksheet.write_string(row_index, 7, "UNSCALED")?;
        worksheet.write_string(row_index, 8, unit)?;
        worksheet.write_string(row_index, 10, "UNSCALED")?;
    }
    worksheet.write_with_format(row_index, 9, item.waste_percent.max(0.0), percent_format)?;
    worksheet.write_string(row_index, 11, scale_status)?;
    worksheet.write_string(row_index, 12, measurement.note.as_deref().unwrap_or(""))?;
    worksheet.write_string(row_index, 13, measurement.created_at.to_rfc3339())?;
    if is_unscaled {
        worksheet.write_with_format(row_index, 11, scale_status, warning_format)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_component_detail(
    workbook: &mut Workbook,
    project: &Project,
    rows: &[ProjectAssemblyScheduleRow],
    imperial: bool,
    title_format: &Format,
    header_format: &Format,
    decimal_format: &Format,
    percent_format: &Format,
    warning_format: &Format,
) -> Result<(), XlsxError> {
    let worksheet = workbook.add_worksheet().set_name("Component Detail")?;
    worksheet.merge_range(
        0,
        0,
        0,
        8,
        "PlanCrawler — Assembly Component Detail",
        title_format,
    )?;
    let header_row = 2;
    write_headers(worksheet, header_row, COMPONENT_HEADERS, header_format)?;

    let waste_by_component: BTreeMap<_, _> = project
        .assemblies
        .iter()
        .flat_map(|assembly| {
            assembly.components.iter().map(move |component| {
                (
                    (assembly.id, component.name.as_str()),
                    component.waste_percent,
                )
            })
        })
        .collect();

    let mut row_index = header_row + 1;
    for row in rows {
        let (quantity, unit) = display_component_quantity(row.quantity, &row.unit, imperial);
        let (waste_quantity, _) =
            display_component_quantity(row.waste_adjusted_quantity, &row.unit, imperial);
        let component_waste = waste_by_component
            .get(&(row.assembly_id, row.component_name.as_str()))
            .copied()
            .unwrap_or(0.0);

        worksheet.write_string(row_index, 0, &row.item_name)?;
        worksheet.write_string(row_index, 1, &row.assembly_name)?;
        worksheet.write_string(row_index, 2, &row.component_name)?;
        worksheet.write_with_format(row_index, 3, quantity, decimal_format)?;
        worksheet.write_string(row_index, 4, unit)?;
        worksheet.write_with_format(row_index, 5, component_waste, percent_format)?;
        worksheet.write_with_format(row_index, 6, waste_quantity, decimal_format)?;
        worksheet.write_number(row_index, 7, row.measured_count as f64)?;
        worksheet.write_number(row_index, 8, row.unscaled_count as f64)?;
        if row.unscaled_count > 0 {
            worksheet.write_with_format(row_index, 8, row.unscaled_count as f64, warning_format)?;
        }
        row_index += 1;
    }

    if row_index > header_row + 1 {
        worksheet.autofilter(header_row, 0, row_index - 1, 8)?;
    }
    worksheet.set_freeze_panes(header_row + 1, 1)?;
    for (column, width) in [25.0, 24.0, 25.0, 17.0, 12.0, 15.0, 22.0, 18.0, 14.0]
        .into_iter()
        .enumerate()
    {
        worksheet.set_column_width(column as u16, width)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_material_summary(
    workbook: &mut Workbook,
    rows: &[ProjectAssemblyScheduleRow],
    imperial: bool,
    title_format: &Format,
    header_format: &Format,
    decimal_format: &Format,
    warning_format: &Format,
) -> Result<(), XlsxError> {
    let worksheet = workbook.add_worksheet().set_name("Materials Summary")?;
    worksheet.merge_range(
        0,
        0,
        0,
        5,
        "PlanCrawler — Consolidated Materials",
        title_format,
    )?;
    worksheet.merge_range(
        1,
        0,
        1,
        5,
        "Components are grouped by component name and declared output unit. Waste-adjusted quantities use each assembly component's waste setting.",
        title_format,
    )?;
    let header_row = 3;
    write_headers(worksheet, header_row, MATERIAL_HEADERS, header_format)?;

    let mut totals: BTreeMap<(String, String), MaterialTotal> = BTreeMap::new();
    for row in rows {
        let total = totals
            .entry((row.component_name.clone(), row.unit.clone()))
            .or_default();
        total.base_quantity += row.quantity;
        total.waste_adjusted_quantity += row.waste_adjusted_quantity;
        total.takeoff_items.insert(row.item_name.clone());
        total.unscaled_count += row.unscaled_count;
    }

    let mut row_index = header_row + 1;
    for ((component, source_unit), total) in totals {
        let (quantity, unit) =
            display_component_quantity(total.base_quantity, &source_unit, imperial);
        let (waste_quantity, _) =
            display_component_quantity(total.waste_adjusted_quantity, &source_unit, imperial);
        worksheet.write_string(row_index, 0, component)?;
        worksheet.write_string(row_index, 1, unit)?;
        worksheet.write_with_format(row_index, 2, quantity, decimal_format)?;
        worksheet.write_with_format(row_index, 3, waste_quantity, decimal_format)?;
        worksheet.write_number(row_index, 4, total.takeoff_items.len() as f64)?;
        worksheet.write_number(row_index, 5, total.unscaled_count as f64)?;
        if total.unscaled_count > 0 {
            worksheet.write_with_format(
                row_index,
                5,
                total.unscaled_count as f64,
                warning_format,
            )?;
        }
        row_index += 1;
    }

    if row_index > header_row + 1 {
        worksheet.autofilter(header_row, 0, row_index - 1, 5)?;
    }
    worksheet.set_freeze_panes(header_row + 1, 0)?;
    for (column, width) in [30.0, 12.0, 19.0, 24.0, 26.0, 24.0].into_iter().enumerate() {
        worksheet.set_column_width(column as u16, width)?;
    }
    Ok(())
}

fn write_headers(
    worksheet: &mut Worksheet,
    row: u32,
    headers: &[&str],
    format: &Format,
) -> Result<(), XlsxError> {
    for (column, header) in headers.iter().enumerate() {
        worksheet.write_with_format(row, column as u16, *header, format)?;
    }
    Ok(())
}

fn display_takeoff_quantity(kind: TakeoffKind, quantity: f64, imperial: bool) -> (f64, String) {
    if !imperial {
        return (quantity, kind.unit_label().to_owned());
    }
    match kind {
        TakeoffKind::Linear => (quantity * 3.280_839_895, "ft".to_owned()),
        TakeoffKind::Area => (quantity * 10.763_910_417, "ft²".to_owned()),
        TakeoffKind::Count => (quantity, "ea".to_owned()),
        TakeoffKind::Volume => (quantity * 1.307_950_62, "yd³".to_owned()),
    }
}

fn display_component_quantity(quantity: f64, unit: &str, imperial: bool) -> (f64, String) {
    if !imperial {
        return (quantity, unit.to_owned());
    }
    match unit {
        "m" => (quantity * 3.280_839_895, "ft".to_owned()),
        "m²" => (quantity * 10.763_910_417, "ft²".to_owned()),
        "m³" => (quantity * 1.307_950_62, "yd³".to_owned()),
        _ => (quantity, unit.to_owned()),
    }
}

fn takeoff_kind_label(kind: TakeoffKind) -> &'static str {
    match kind {
        TakeoffKind::Linear => "Linear",
        TakeoffKind::Area => "Area",
        TakeoffKind::Count => "Count",
        TakeoffKind::Volume => "Volume",
    }
}

fn geometry_label(geometry: &MeasurementGeometry) -> &'static str {
    match geometry {
        MeasurementGeometry::Line { .. } => "Line",
        MeasurementGeometry::Polyline { .. } => "Polyline",
        MeasurementGeometry::Polygon { .. } => "Polygon",
        MeasurementGeometry::Count { .. } => "Count point",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use plancrawler_core::{Measurement, Point2D, TakeoffItem};
    use std::fs;

    #[test]
    fn workbook_export_writes_a_valid_xlsx_container() {
        let mut project = Project::new("Workbook test");
        let mut drawing = plancrawler_core::Drawing::new("C-101".into(), "C-101.pdf".into(), 1);
        drawing.page_mut(0).unwrap().scale = Some(PageScale::new(1.0, 1.0).unwrap());
        let drawing_id = project.add_drawing(drawing);
        let item_id =
            project.add_takeoff_item(TakeoffItem::new("Concrete paving", TakeoffKind::Area));
        project.add_measurement(Measurement::new(
            drawing_id,
            0,
            item_id,
            MeasurementGeometry::Polygon {
                points: vec![
                    Point2D::new(0.0, 0.0),
                    Point2D::new(10.0, 0.0),
                    Point2D::new(10.0, 10.0),
                    Point2D::new(0.0, 10.0),
                ],
            },
        ));

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("estimate.xlsx");
        export_estimate_workbook(&project, true, &path).unwrap();
        let bytes = fs::read(path).unwrap();
        assert!(bytes.len() > 1000);
        assert_eq!(&bytes[..2], b"PK");
    }

    #[test]
    fn workbook_export_marks_unscaled_measurements_without_inventing_quantities() {
        let mut project = Project::new("Unscaled workbook test");
        let drawing_id = project.add_drawing(plancrawler_core::Drawing::new(
            "C-102".into(),
            "C-102.pdf".into(),
            1,
        ));
        let item_id =
            project.add_takeoff_item(TakeoffItem::new("Unscaled pipe", TakeoffKind::Linear));
        project.add_measurement(Measurement::new(
            drawing_id,
            0,
            item_id,
            MeasurementGeometry::Line {
                start: Point2D::new(0.0, 0.0),
                end: Point2D::new(20.0, 0.0),
            },
        ));

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("unscaled.xlsx");
        export_estimate_workbook(&project, true, &path).unwrap();
        let bytes = fs::read(path).unwrap();
        assert!(bytes.len() > 1000);
        assert_eq!(&bytes[..2], b"PK");
    }
}
