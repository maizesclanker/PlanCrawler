//! Deterministic takeoff domain model and geometry engine.

pub mod geometry;
pub mod model;
pub mod storage;

pub use geometry::{
    compute_quantity, polygon_area_pixels, polyline_length_pixels, GeometryError,
    MeasurementGeometry, Point2D,
};
pub use model::{
    Drawing, Measurement, PageScale, PlanPage, Project, ProjectScheduleRow, TakeoffItem,
    TakeoffKind, PROJECT_SCHEMA_VERSION,
};
pub use storage::{load_project, save_project, StorageError};
