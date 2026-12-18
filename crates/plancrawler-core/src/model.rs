use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    assembly::{AssemblyError, TakeoffAssembly},
    geometry::{GeometryError, MeasurementGeometry, compute_quantity},
};

pub const PROJECT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakeoffKind {
    Linear,
    Area,
    Count,
    Volume,
}

impl TakeoffKind {
    pub const fn unit_label(self) -> &'static str {
        match self {
            Self::Linear => "m",
            Self::Area => "m²",
            Self::Count => "ea",
            Self::Volume => "m³",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageScale {
    /// Legacy uniform-scale reference retained for compatibility with existing .plan files.
    pub reference_pixels: f64,
    /// Legacy uniform-scale distance retained for compatibility with existing .plan files.
    pub real_distance_m: f64,
    /// Optional X-axis scale in meters per rendered pixel. Missing values use the legacy scale.
    #[serde(default)]
    pub x_meters_per_pixel: Option<f64>,
    /// Optional Y-axis scale in meters per rendered pixel. Missing values use the legacy scale.
    #[serde(default)]
    pub y_meters_per_pixel: Option<f64>,
}

impl PageScale {
    pub fn new(reference_pixels: f64, real_distance_m: f64) -> Result<Self, GeometryError> {
        if !reference_pixels.is_finite()
            || !real_distance_m.is_finite()
            || reference_pixels <= 0.0
            || real_distance_m <= 0.0
        {
            return Err(GeometryError::InvalidScale);
        }
        let meters_per_pixel = real_distance_m / reference_pixels;
        Ok(Self {
            reference_pixels,
            real_distance_m,
            x_meters_per_pixel: Some(meters_per_pixel),
            y_meters_per_pixel: Some(meters_per_pixel),
        })
    }

    pub fn from_axis_meters_per_pixel(
        x_meters_per_pixel: f64,
        y_meters_per_pixel: f64,
    ) -> Result<Self, GeometryError> {
        if !x_meters_per_pixel.is_finite()
            || !y_meters_per_pixel.is_finite()
            || x_meters_per_pixel <= 0.0
            || y_meters_per_pixel <= 0.0
        {
            return Err(GeometryError::InvalidScale);
        }
        Ok(Self {
            reference_pixels: 1.0,
            real_distance_m: (x_meters_per_pixel + y_meters_per_pixel) / 2.0,
            x_meters_per_pixel: Some(x_meters_per_pixel),
            y_meters_per_pixel: Some(y_meters_per_pixel),
        })
    }

    pub fn meters_per_pixel(self) -> f64 {
        self.real_distance_m / self.reference_pixels
    }

    pub fn meters_per_pixel_x(self) -> f64 {
        self.x_meters_per_pixel
            .unwrap_or_else(|| self.meters_per_pixel())
    }

    pub fn meters_per_pixel_y(self) -> f64 {
        self.y_meters_per_pixel
            .unwrap_or_else(|| self.meters_per_pixel())
    }

    pub fn with_axis_scales(
        self,
        x_meters_per_pixel: Option<f64>,
        y_meters_per_pixel: Option<f64>,
    ) -> Result<Self, GeometryError> {
        Self::from_axis_meters_per_pixel(
            x_meters_per_pixel.unwrap_or_else(|| self.meters_per_pixel_x()),
            y_meters_per_pixel.unwrap_or_else(|| self.meters_per_pixel_y()),
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanPage {
    /// Zero-based PDF page index.
    pub page_index: usize,
    /// User-editable display name for the page.
    #[serde(default)]
    pub title: String,
    /// Original PDF page width in points (1/72 inch), used for standard drawing scales.
    #[serde(default)]
    pub page_width_points: Option<f64>,
    /// Original PDF page height in points (1/72 inch), used for standard drawing scales.
    #[serde(default)]
    pub page_height_points: Option<f64>,
    pub scale: Option<PageScale>,
}

impl PlanPage {
    pub fn new(page_index: usize) -> Self {
        Self {
            page_index,
            title: format!("Page {}", page_index + 1),
            page_width_points: None,
            page_height_points: None,
            scale: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drawing {
    pub id: Uuid,
    pub title: String,
    pub source_path: String,
    pub page_count: usize,
    pub pages: Vec<PlanPage>,
}

impl Drawing {
    pub fn new(title: String, source_path: String, page_count: usize) -> Self {
        let pages = (0..page_count).map(PlanPage::new).collect();
        Self {
            id: Uuid::new_v4(),
            title,
            source_path,
            page_count,
            pages,
        }
    }

    pub fn page(&self, page_index: usize) -> Option<&PlanPage> {
        self.pages.iter().find(|page| page.page_index == page_index)
    }

    pub fn page_mut(&mut self, page_index: usize) -> Option<&mut PlanPage> {
        self.pages
            .iter_mut()
            .find(|page| page.page_index == page_index)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TakeoffItem {
    pub id: Uuid,
    pub name: String,
    pub kind: TakeoffKind,
    pub color: [u8; 3],
    pub waste_percent: f64,
    /// Required only for volume items; stored in meters.
    pub depth_m: Option<f64>,
    /// Optional reusable formula/assembly applied to this takeoff item's measured quantity.
    #[serde(default)]
    pub assembly_id: Option<Uuid>,
    /// Per-item overrides for the selected assembly's parameter defaults.
    #[serde(default)]
    pub assembly_parameters: BTreeMap<String, f64>,
}

impl TakeoffItem {
    pub fn new(name: impl Into<String>, kind: TakeoffKind) -> Self {
        let color = match kind {
            TakeoffKind::Linear => [40, 160, 220],
            TakeoffKind::Area => [45, 175, 105],
            TakeoffKind::Count => [235, 155, 45],
            TakeoffKind::Volume => [175, 105, 220],
        };
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            kind,
            color,
            waste_percent: 0.0,
            depth_m: None,
            assembly_id: None,
            assembly_parameters: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MarkupBounds {
    pub min: crate::geometry::Point2D,
    pub max: crate::geometry::Point2D,
}

impl MarkupBounds {
    pub fn from_corners(first: crate::geometry::Point2D, second: crate::geometry::Point2D) -> Self {
        Self {
            min: crate::geometry::Point2D::new(first.x.min(second.x), first.y.min(second.y)),
            max: crate::geometry::Point2D::new(first.x.max(second.x), first.y.max(second.y)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PageMarkupGeometry {
    Pen {
        points: Vec<crate::geometry::Point2D>,
    },
    RevisionCloud {
        bounds: MarkupBounds,
    },
    Dimension {
        start: crate::geometry::Point2D,
        end: crate::geometry::Point2D,
        /// Page-space offset from the measured baseline to the dimension line.
        offset: crate::geometry::Point2D,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LineType {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// Persistent appearance settings for an individual takeoff or markup object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObjectStyle {
    pub line_type: LineType,
    pub line_weight: f32,
    pub line_color: Option<[u8; 3]>,
    /// Opacity percentages from 0 (transparent) to 100 (opaque).
    pub line_opacity: u8,
    pub fill_color: Option<[u8; 3]>,
    pub fill_opacity: u8,
}

impl Default for ObjectStyle {
    fn default() -> Self {
        Self {
            line_type: LineType::Solid,
            line_weight: 2.5,
            line_color: None,
            line_opacity: 100,
            fill_color: None,
            fill_opacity: 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageMarkup {
    pub id: Uuid,
    pub drawing_id: Uuid,
    /// Zero-based PDF page index.
    pub page_index: usize,
    pub geometry: PageMarkupGeometry,
    pub color: [u8; 3],
    pub stroke_width: f32,
    #[serde(default)]
    pub style: ObjectStyle,
}

impl PageMarkup {
    pub fn new(
        drawing_id: Uuid,
        page_index: usize,
        geometry: PageMarkupGeometry,
        color: [u8; 3],
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            drawing_id,
            page_index,
            geometry,
            color,
            stroke_width: 2.5,
            style: ObjectStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measurement {
    pub id: Uuid,
    pub drawing_id: Uuid,
    /// Zero-based PDF page index.
    pub page_index: usize,
    pub takeoff_item_id: Uuid,
    pub geometry: MeasurementGeometry,
    pub note: Option<String>,
    #[serde(default)]
    pub style: ObjectStyle,
    pub created_at: DateTime<Utc>,
}

impl Measurement {
    pub fn new(
        drawing_id: Uuid,
        page_index: usize,
        takeoff_item_id: Uuid,
        geometry: MeasurementGeometry,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            drawing_id,
            page_index,
            takeoff_item_id,
            geometry,
            note: None,
            style: ObjectStyle::default(),
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub schema_version: u32,
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub drawings: Vec<Drawing>,
    pub takeoff_items: Vec<TakeoffItem>,
    pub measurements: Vec<Measurement>,
    /// Drawing annotations are independent from quantity takeoff measurements.
    #[serde(default)]
    pub markups: Vec<PageMarkup>,
    /// Reusable formula-driven quantity assemblies available to this project.
    #[serde(default)]
    pub assemblies: Vec<TakeoffAssembly>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectScheduleRow {
    pub item_id: Uuid,
    pub name: String,
    pub kind: TakeoffKind,
    pub quantity: f64,
    pub waste_adjusted_quantity: f64,
    pub unit: String,
    pub measured_count: usize,
    pub unscaled_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectAssemblyScheduleRow {
    pub item_id: Uuid,
    pub item_name: String,
    pub assembly_id: Uuid,
    pub assembly_name: String,
    pub component_name: String,
    pub quantity: f64,
    pub waste_adjusted_quantity: f64,
    pub unit: String,
    pub measured_count: usize,
    pub unscaled_count: usize,
}

impl Project {
    /// Validate cross-references and numeric invariants before a project enters the UI.
    pub fn validate(&self) -> Result<(), String> {
        use std::collections::HashSet;
        if self.name.trim().is_empty() {
            return Err("project name is empty".to_owned());
        }
        let drawing_ids: HashSet<_> = self.drawings.iter().map(|v| v.id).collect();
        if drawing_ids.len() != self.drawings.len() {
            return Err("duplicate drawing IDs".to_owned());
        }
        let item_ids: HashSet<_> = self.takeoff_items.iter().map(|v| v.id).collect();
        if item_ids.len() != self.takeoff_items.len() {
            return Err("duplicate takeoff item IDs".to_owned());
        }
        for drawing in &self.drawings {
            if drawing.page_count == 0 || drawing.pages.len() != drawing.page_count {
                return Err(format!(
                    "drawing '{}' has an invalid page list",
                    drawing.title
                ));
            }
            let mut indices = HashSet::new();
            for page in &drawing.pages {
                if page.page_index >= drawing.page_count || !indices.insert(page.page_index) {
                    return Err(format!(
                        "drawing '{}' has an invalid or duplicate page index",
                        drawing.title
                    ));
                }
                for d in [page.page_width_points, page.page_height_points]
                    .into_iter()
                    .flatten()
                {
                    if !d.is_finite() || d <= 0.0 {
                        return Err(format!(
                            "drawing '{}' has an invalid page dimension",
                            drawing.title
                        ));
                    }
                }
                if let Some(scale) = page.scale
                    && [
                        scale.reference_pixels,
                        scale.real_distance_m,
                        scale.meters_per_pixel_x(),
                        scale.meters_per_pixel_y(),
                    ]
                    .iter()
                    .any(|v| !v.is_finite() || *v <= 0.0)
                {
                    return Err(format!(
                        "drawing '{}' page {} has an invalid scale",
                        drawing.title,
                        page.page_index + 1
                    ));
                }
            }
        }
        let mut assembly_ids = HashSet::new();
        for assembly in &self.assemblies {
            if !assembly_ids.insert(assembly.id) {
                return Err("duplicate takeoff assembly IDs".to_owned());
            }
            assembly
                .validate()
                .map_err(|error| format!("assembly '{}': {error}", assembly.name))?;
        }
        for item in &self.takeoff_items {
            if !item.waste_percent.is_finite()
                || item.depth_m.is_some_and(|v| !v.is_finite() || v <= 0.0)
                || item
                    .assembly_parameters
                    .values()
                    .any(|value| !value.is_finite())
            {
                return Err(format!(
                    "takeoff item '{}' has invalid numeric settings",
                    item.name
                ));
            }
            match item.assembly_id {
                Some(assembly_id) => {
                    let assembly = self
                        .assemblies
                        .iter()
                        .find(|assembly| assembly.id == assembly_id)
                        .ok_or_else(|| {
                            format!("takeoff item '{}' references a missing assembly", item.name)
                        })?;
                    if assembly.geometry_kind != item.kind {
                        return Err(format!(
                            "takeoff item '{}' uses an assembly for a different measurement kind",
                            item.name
                        ));
                    }
                    assembly
                        .resolve_parameters(&item.assembly_parameters)
                        .map_err(|error| {
                            format!("takeoff item '{}' assembly settings: {error}", item.name)
                        })?;
                }
                None if !item.assembly_parameters.is_empty() => {
                    return Err(format!(
                        "takeoff item '{}' has assembly parameters but no assembly",
                        item.name
                    ));
                }
                None => {}
            }
        }
        let mut measurement_ids = HashSet::new();
        for m in &self.measurements {
            if !measurement_ids.insert(m.id) {
                return Err("duplicate measurement IDs".to_owned());
            }
            let d = self
                .drawings
                .iter()
                .find(|v| v.id == m.drawing_id)
                .ok_or_else(|| format!("measurement {} references a missing drawing", m.id))?;
            if d.page(m.page_index).is_none() {
                return Err(format!("measurement {} references a missing page", m.id));
            }
            let item = self
                .takeoff_items
                .iter()
                .find(|v| v.id == m.takeoff_item_id)
                .ok_or_else(|| format!("measurement {} references a missing takeoff item", m.id))?;
            validate_measurement_geometry(&m.geometry, item.kind)
                .map_err(|e| format!("measurement {}: {e}", m.id))?;
            validate_style(&m.style).map_err(|e| format!("measurement {}: {e}", m.id))?;
        }
        let mut markup_ids = HashSet::new();
        for m in &self.markups {
            if !markup_ids.insert(m.id) {
                return Err("duplicate markup IDs".to_owned());
            }
            let d = self
                .drawings
                .iter()
                .find(|v| v.id == m.drawing_id)
                .ok_or_else(|| format!("markup {} references a missing drawing", m.id))?;
            if d.page(m.page_index).is_none() {
                return Err(format!("markup {} references a missing page", m.id));
            }
            match &m.geometry {
                PageMarkupGeometry::Pen { points }
                    if points.is_empty() || points.iter().any(|p| !p.is_finite()) =>
                {
                    return Err(format!("markup {} has invalid pen coordinates", m.id));
                }
                PageMarkupGeometry::RevisionCloud { bounds }
                    if !bounds.min.is_finite()
                        || !bounds.max.is_finite()
                        || bounds.min.x > bounds.max.x
                        || bounds.min.y > bounds.max.y =>
                {
                    return Err(format!("markup {} has invalid revision-cloud bounds", m.id));
                }
                PageMarkupGeometry::Dimension { start, end, offset }
                    if !start.is_finite()
                        || !end.is_finite()
                        || !offset.is_finite()
                        || (end.x - start.x).hypot(end.y - start.y) <= f64::EPSILON =>
                {
                    return Err(format!("markup {} has invalid dimension geometry", m.id));
                }
                _ => {}
            }
            if !m.stroke_width.is_finite() || m.stroke_width <= 0.0 {
                return Err(format!("markup {} has invalid stroke width", m.id));
            }
            validate_style(&m.style).map_err(|e| format!("markup {}: {e}", m.id))?;
        }
        Ok(())
    }
}
fn validate_style(s: &ObjectStyle) -> Result<(), &'static str> {
    if !s.line_weight.is_finite()
        || s.line_weight <= 0.0
        || s.line_opacity > 100
        || s.fill_opacity > 100
    {
        Err("invalid appearance settings")
    } else {
        Ok(())
    }
}
fn validate_measurement_geometry(
    g: &MeasurementGeometry,
    kind: TakeoffKind,
) -> Result<(), &'static str> {
    let finite = match g {
        MeasurementGeometry::Line { start, end } => start.is_finite() && end.is_finite(),
        MeasurementGeometry::Polyline { points } => {
            points.len() >= 2 && points.iter().all(|p| p.is_finite())
        }
        MeasurementGeometry::Polygon { points } => {
            points.len() >= 3 && points.iter().all(|p| p.is_finite())
        }
        MeasurementGeometry::Count { position } => position.is_finite(),
    };
    if !finite {
        return Err("invalid or non-finite geometry");
    }
    if !matches!(
        (kind, g),
        (TakeoffKind::Linear, MeasurementGeometry::Line { .. })
            | (TakeoffKind::Linear, MeasurementGeometry::Polyline { .. })
            | (TakeoffKind::Linear, MeasurementGeometry::Polygon { .. })
            | (TakeoffKind::Area, MeasurementGeometry::Polygon { .. })
            | (TakeoffKind::Count, MeasurementGeometry::Count { .. })
            | (TakeoffKind::Volume, MeasurementGeometry::Polygon { .. })
    ) {
        return Err("geometry does not match its takeoff item kind");
    }
    Ok(())
}

impl Project {
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            schema_version: PROJECT_SCHEMA_VERSION,
            id: Uuid::new_v4(),
            name: name.into(),
            created_at: now,
            modified_at: now,
            drawings: Vec::new(),
            takeoff_items: Vec::new(),
            measurements: Vec::new(),
            markups: Vec::new(),
            assemblies: TakeoffAssembly::built_in_templates(),
        }
    }

    pub fn touch(&mut self) {
        self.modified_at = Utc::now();
    }

    pub fn add_drawing(&mut self, drawing: Drawing) -> Uuid {
        let id = drawing.id;
        self.drawings.push(drawing);
        self.touch();
        id
    }

    pub fn add_takeoff_item(&mut self, item: TakeoffItem) -> Uuid {
        let id = item.id;
        self.takeoff_items.push(item);
        self.touch();
        id
    }

    pub fn add_assembly(&mut self, assembly: TakeoffAssembly) -> Uuid {
        let id = assembly.id;
        self.assemblies.push(assembly);
        self.touch();
        id
    }

    pub fn add_measurement(&mut self, measurement: Measurement) {
        self.measurements.push(measurement);
        self.touch();
    }

    pub fn add_markup(&mut self, markup: PageMarkup) {
        self.markups.push(markup);
        self.touch();
    }

    pub fn schedule(&self) -> Vec<ProjectScheduleRow> {
        let page_scales: std::collections::HashMap<(Uuid, usize), PageScale> = self
            .drawings
            .iter()
            .flat_map(|drawing| {
                drawing.pages.iter().filter_map(move |page| {
                    page.scale
                        .map(|scale| ((drawing.id, page.page_index), scale))
                })
            })
            .collect();
        let mut measurements_by_item: std::collections::HashMap<Uuid, Vec<&Measurement>> =
            std::collections::HashMap::new();
        for measurement in &self.measurements {
            measurements_by_item
                .entry(measurement.takeoff_item_id)
                .or_default()
                .push(measurement);
        }

        self.takeoff_items
            .iter()
            .map(|item| {
                let mut quantity = 0.0;
                let mut measured_count = 0;
                let mut unscaled_count = 0;
                if let Some(measurements) = measurements_by_item.get(&item.id) {
                    for measurement in measurements {
                        let page_scale = page_scales
                            .get(&(measurement.drawing_id, measurement.page_index))
                            .copied();
                        let scale = match (item.kind, page_scale) {
                            (TakeoffKind::Count, None) => {
                                PageScale::new(1.0, 1.0).expect("unit scale is valid")
                            }
                            (_, Some(scale)) => scale,
                            (_, None) => {
                                unscaled_count += 1;
                                continue;
                            }
                        };
                        if let Ok(value) =
                            compute_quantity(&measurement.geometry, scale, item.kind, item.depth_m)
                        {
                            quantity += value;
                            measured_count += 1;
                        }
                    }
                }
                let waste_factor = 1.0 + item.waste_percent.max(0.0) / 100.0;
                ProjectScheduleRow {
                    item_id: item.id,
                    name: item.name.clone(),
                    kind: item.kind,
                    quantity,
                    waste_adjusted_quantity: quantity * waste_factor,
                    unit: item.kind.unit_label().to_owned(),
                    measured_count,
                    unscaled_count,
                }
            })
            .collect()
    }

    /// Evaluate each assigned takeoff assembly against its item's accumulated,
    /// calibrated base quantity. The base schedule remains available alongside
    /// these component-level outputs.
    pub fn assembly_schedule(&self) -> Result<Vec<ProjectAssemblyScheduleRow>, AssemblyError> {
        let base_rows = self.schedule();
        let mut output = Vec::new();
        for item in &self.takeoff_items {
            let Some(assembly_id) = item.assembly_id else {
                continue;
            };
            let assembly = self
                .assemblies
                .iter()
                .find(|assembly| assembly.id == assembly_id)
                .ok_or_else(|| {
                    AssemblyError::InvalidDefinition(format!(
                        "takeoff item '{}' references a missing assembly",
                        item.name
                    ))
                })?;
            let base = base_rows
                .iter()
                .find(|row| row.item_id == item.id)
                .expect("every takeoff item has a base schedule row");
            for component in assembly.evaluate(base.quantity, &item.assembly_parameters)? {
                output.push(ProjectAssemblyScheduleRow {
                    item_id: item.id,
                    item_name: item.name.clone(),
                    assembly_id,
                    assembly_name: assembly.name.clone(),
                    component_name: component.component_name,
                    quantity: component.quantity,
                    waste_adjusted_quantity: component.waste_adjusted_quantity,
                    unit: component.unit,
                    measured_count: base.measured_count,
                    unscaled_count: base.unscaled_count,
                });
            }
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point2D;

    #[test]
    fn valid_project_passes_integrity_validation() {
        let mut p = Project::new("Valid");
        let d = p.add_drawing(Drawing::new("Sheet".into(), "sheet.pdf".into(), 1));
        let i = p.add_takeoff_item(TakeoffItem::new("Count", TakeoffKind::Count));
        p.add_measurement(Measurement::new(
            d,
            0,
            i,
            MeasurementGeometry::Count {
                position: Point2D::new(2.0, 3.0),
            },
        ));
        assert!(p.validate().is_ok());
    }

    #[test]
    fn assembly_schedule_expands_area_takeoff_into_material_volume() {
        let mut project = Project::new("Slab estimate");
        let assembly_id = project
            .assemblies
            .iter()
            .find(|assembly| assembly.name == "Concrete slab")
            .unwrap()
            .id;

        let mut drawing = Drawing::new("Sheet".into(), "sheet.pdf".into(), 1);
        drawing.page_mut(0).unwrap().scale = Some(PageScale::new(1.0, 1.0).unwrap());
        let drawing_id = project.add_drawing(drawing);

        let mut item = TakeoffItem::new("Building slab", TakeoffKind::Area);
        item.assembly_id = Some(assembly_id);
        item.assembly_parameters
            .insert("thickness_m".to_owned(), 0.20);
        let item_id = project.add_takeoff_item(item);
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

        assert!(project.validate().is_ok());
        let rows = project.assembly_schedule().unwrap();
        let concrete = rows
            .iter()
            .find(|row| row.component_name == "Concrete")
            .unwrap();
        assert!((concrete.quantity - 20.0).abs() < 1e-9);
        assert!((concrete.waste_adjusted_quantity - 21.0).abs() < 1e-9);
        assert_eq!(concrete.unit, "m³");
        assert_eq!(concrete.measured_count, 1);
    }

    #[test]
    fn project_validation_rejects_an_assembly_for_the_wrong_takeoff_kind() {
        let mut project = Project::new("Mismatched assembly");
        let assembly_id = project
            .assemblies
            .iter()
            .find(|assembly| assembly.name == "Concrete slab")
            .unwrap()
            .id;
        let mut item = TakeoffItem::new("Curb", TakeoffKind::Linear);
        item.assembly_id = Some(assembly_id);
        project.add_takeoff_item(item);

        assert!(
            project
                .validate()
                .unwrap_err()
                .contains("different measurement kind")
        );
    }

    #[test]
    fn older_project_json_defaults_missing_assembly_library_and_item_links() {
        let mut value = serde_json::to_value(Project::new("Legacy assembly file")).unwrap();
        value.as_object_mut().unwrap().remove("assemblies");
        for item in value["takeoff_items"].as_array_mut().unwrap() {
            let fields = item.as_object_mut().unwrap();
            fields.remove("assembly_id");
            fields.remove("assembly_parameters");
        }

        let project: Project = serde_json::from_value(value).unwrap();
        assert!(project.assemblies.is_empty());
        assert!(
            project
                .takeoff_items
                .iter()
                .all(|item| item.assembly_id.is_none() && item.assembly_parameters.is_empty())
        );
        assert!(project.validate().is_ok());
    }

    #[test]
    fn object_style_defaults_when_loading_legacy_objects() {
        let style: ObjectStyle = serde_json::from_str("{}").unwrap();
        assert_eq!(style, ObjectStyle::default());

        let mut project = Project::new("Style migration");
        let drawing_id = project.add_drawing(Drawing::new("Sheet".into(), "sheet.pdf".into(), 1));
        let item_id = project.add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Area));
        project.add_measurement(Measurement::new(
            drawing_id,
            0,
            item_id,
            MeasurementGeometry::Polygon {
                points: vec![
                    Point2D::new(0.0, 0.0),
                    Point2D::new(10.0, 0.0),
                    Point2D::new(10.0, 10.0),
                ],
            },
        ));
        project.add_markup(PageMarkup::new(
            drawing_id,
            0,
            PageMarkupGeometry::Pen {
                points: vec![Point2D::new(0.0, 0.0), Point2D::new(5.0, 5.0)],
            },
            [255, 0, 0],
        ));

        let mut json = serde_json::to_value(project).unwrap();
        for measurement in json["measurements"].as_array_mut().unwrap() {
            measurement.as_object_mut().unwrap().remove("style");
        }
        for markup in json["markups"].as_array_mut().unwrap() {
            markup.as_object_mut().unwrap().remove("style");
        }
        let loaded: Project = serde_json::from_value(json).unwrap();
        assert_eq!(loaded.measurements[0].style, ObjectStyle::default());
        assert_eq!(loaded.markups[0].style, ObjectStyle::default());
    }

    #[test]
    fn legacy_page_scale_json_defaults_to_uniform_axis_scale() {
        let scale: PageScale =
            serde_json::from_str(r#"{ "reference_pixels": 100.0, "real_distance_m": 10.0 }"#)
                .unwrap();
        assert!((scale.meters_per_pixel_x() - 0.1).abs() < 1e-9);
        assert!((scale.meters_per_pixel_y() - 0.1).abs() < 1e-9);
    }

    #[test]
    fn older_project_json_defaults_missing_annotations_and_page_dimensions() {
        let mut value = serde_json::to_value(Project::new("Legacy")).unwrap();
        value.as_object_mut().unwrap().remove("markups");
        let project: Project = serde_json::from_value(value).unwrap();
        assert!(project.markups.is_empty());

        let page_json = serde_json::json!({
            "page_index": 0,
            "title": "Page 1",
            "scale": null
        });
        let page: PlanPage = serde_json::from_value(page_json).unwrap();
        assert_eq!(page.page_width_points, None);
        assert_eq!(page.page_height_points, None);
    }

    #[test]
    fn page_scale_can_store_distinct_axis_factors() {
        let scale = PageScale::from_axis_meters_per_pixel(0.08, 0.12).unwrap();
        assert!((scale.meters_per_pixel_x() - 0.08).abs() < 1e-9);
        assert!((scale.meters_per_pixel_y() - 0.12).abs() < 1e-9);
    }

    #[test]
    fn uncalibrated_count_measurements_are_included() {
        let mut project = Project::new("Count test");
        let drawing_id = project.add_drawing(Drawing::new("Sheet".into(), "sheet.pdf".into(), 1));
        let item_id = project.add_takeoff_item(TakeoffItem::new("Trees", TakeoffKind::Count));

        project.add_measurement(Measurement::new(
            drawing_id,
            0,
            item_id,
            MeasurementGeometry::Count {
                position: Point2D::new(12.0, 20.0),
            },
        ));

        let row = project.schedule().remove(0);
        assert_eq!(row.quantity, 1.0);
        assert_eq!(row.measured_count, 1);
        assert_eq!(row.unscaled_count, 0);
    }

    #[test]
    fn waste_is_applied_after_quantity_rollup() {
        let mut project = Project::new("Waste test");
        let mut drawing = Drawing::new("Sheet".into(), "sheet.pdf".into(), 1);
        drawing.page_mut(0).unwrap().scale = Some(PageScale::new(100.0, 10.0).unwrap());
        let drawing_id = project.add_drawing(drawing);
        let mut item = TakeoffItem::new("Curb", TakeoffKind::Linear);
        item.waste_percent = 10.0;
        let item_id = project.add_takeoff_item(item);

        project.add_measurement(Measurement::new(
            drawing_id,
            0,
            item_id,
            MeasurementGeometry::Line {
                start: Point2D::new(0.0, 0.0),
                end: Point2D::new(100.0, 0.0),
            },
        ));

        let row = project.schedule().remove(0);
        assert!((row.quantity - 10.0).abs() < 1e-9);
        assert!((row.waste_adjusted_quantity - 11.0).abs() < 1e-9);
    }
}
