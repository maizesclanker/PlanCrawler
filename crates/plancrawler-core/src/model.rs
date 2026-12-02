use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::geometry::{GeometryError, MeasurementGeometry, compute_quantity};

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

    pub fn add_measurement(&mut self, measurement: Measurement) {
        self.measurements.push(measurement);
        self.touch();
    }

    pub fn add_markup(&mut self, markup: PageMarkup) {
        self.markups.push(markup);
        self.touch();
    }

    pub fn schedule(&self) -> Vec<ProjectScheduleRow> {
        self.takeoff_items
            .iter()
            .map(|item| {
                let mut quantity = 0.0;
                let mut measured_count = 0;
                let mut unscaled_count = 0;

                for measurement in self
                    .measurements
                    .iter()
                    .filter(|measurement| measurement.takeoff_item_id == item.id)
                {
                    let page_scale = self
                        .drawings
                        .iter()
                        .find(|drawing| drawing.id == measurement.drawing_id)
                        .and_then(|drawing| drawing.page(measurement.page_index))
                        .and_then(|page| page.scale);

                    // Counts are dimensionless and must remain usable on uncalibrated pages.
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

                    match compute_quantity(&measurement.geometry, scale, item.kind, item.depth_m) {
                        Ok(value) => {
                            quantity += value;
                            measured_count += 1;
                        }
                        Err(_) => {
                            // Invalid or mismatched geometry is not included in a bid quantity.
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point2D;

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
