pub mod geometry;
pub mod model;
pub mod recovery;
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
pub use recovery::{
    RecoveryError, RecoverySnapshot, list_recovery_snapshots, load_recovery_snapshot,
    prune_recovery_snapshots, recovery_snapshot_path, remove_recovery_snapshot,
    save_recovery_snapshot,
};
