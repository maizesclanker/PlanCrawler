//! Deterministic takeoff domain model and geometry engine.

pub mod geometry;
pub mod model;
pub mod storage;

pub use geometry::{
    GeometryError, MeasurementGeometry, Point2D, compute_quantity, polygon_area_pixels,
    polygon_perimeter_pixels, polyline_length_pixels,
};
pub use model::{
    Drawing, LineType, MarkupBounds, Measurement, ObjectStyle, PROJECT_SCHEMA_VERSION, PageMarkup,
    PageMarkupGeometry, PageScale, PlanPage, Project, ProjectScheduleRow, TakeoffItem, TakeoffKind,
};
pub use storage::{StorageError, load_project, save_project};
