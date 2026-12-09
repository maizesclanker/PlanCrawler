use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;
use thiserror::Error;

use crate::model::{PROJECT_SCHEMA_VERSION, Project};

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("file I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("project JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error(
        "unsupported project schema version {0}; this build supports version {PROJECT_SCHEMA_VERSION}"
    )]
    UnsupportedSchema(u32),
    #[error("project path is invalid: {0}")]
    InvalidPath(PathBuf),
    #[error("project data is invalid: {0}")]
    InvalidProject(String),
}

/// Save to a temporary file in the destination directory and then replace the target.
pub fn save_project(project: &Project, path: impl AsRef<Path>) -> Result<(), StorageError> {
    project.validate().map_err(StorageError::InvalidProject)?;
    let path = path.as_ref();
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    if path.file_name().is_none() {
        return Err(StorageError::InvalidPath(path.to_path_buf()));
    }

    let mut temp = NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temp, project)?;
    temp.write_all(b"\n")?;
    temp.as_file().sync_all()?;
    temp.persist(path)
        .map_err(|error| StorageError::Io(error.error))?;
    Ok(())
}

/// Load through the explicit schema gate, deserialize, then validate.
pub fn load_project(path: impl AsRef<Path>) -> Result<Project, StorageError> {
    let file = File::open(path)?;
    let value: serde_json::Value = serde_json::from_reader(file)?;
    let value = migrate_project_json(value)?;
    let project: Project = serde_json::from_value(value)?;
    project.validate().map_err(StorageError::InvalidProject)?;
    Ok(project)
}

/// Add one explicit migration per version transition when the on-disk format advances.
fn migrate_project_json(value: serde_json::Value) -> Result<serde_json::Value, StorageError> {
    let version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| {
            StorageError::InvalidProject("missing or invalid schema_version".to_owned())
        })?;
    match version {
        PROJECT_SCHEMA_VERSION => Ok(value),
        other => Err(StorageError::UnsupportedSchema(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{TakeoffItem, TakeoffKind};

    #[test]
    fn project_round_trip_preserves_items_and_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.plan");
        let mut project = Project::new("Sample");
        project.add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Volume));

        save_project(&project, &path).unwrap();
        let loaded = load_project(&path).unwrap();

        assert_eq!(loaded.name, "Sample");
        assert_eq!(loaded.schema_version, PROJECT_SCHEMA_VERSION);
        assert_eq!(loaded.takeoff_items.len(), 1);
        assert_eq!(loaded.takeoff_items[0].name, "Concrete");
    }

    #[test]
    fn corrupt_project_file_returns_json_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("corrupt.plan");
        std::fs::write(&path, b"{invalid").unwrap();
        assert!(matches!(load_project(path), Err(StorageError::Json(_))));
    }

    #[test]
    fn unsupported_project_schema_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("future.plan");
        let mut project = Project::new("Future");
        project.schema_version = PROJECT_SCHEMA_VERSION + 1;
        std::fs::write(&path, serde_json::to_vec(&project).unwrap()).unwrap();
        assert!(matches!(
            load_project(path),
            Err(StorageError::UnsupportedSchema(version))
                if version == PROJECT_SCHEMA_VERSION + 1
        ));
    }

    #[test]
    fn load_rejects_measurements_with_missing_references() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("orphan.plan");
        let mut p = Project::new("Orphan");
        let item = p.add_takeoff_item(TakeoffItem::new("Length", TakeoffKind::Linear));
        p.measurements.push(crate::model::Measurement::new(
            uuid::Uuid::new_v4(),
            0,
            item,
            crate::geometry::MeasurementGeometry::Line {
                start: crate::geometry::Point2D::new(0.0, 0.0),
                end: crate::geometry::Point2D::new(1.0, 1.0),
            },
        ));
        std::fs::write(&path, serde_json::to_vec(&p).unwrap()).unwrap();
        assert!(
            matches!(load_project(path), Err(StorageError::InvalidProject(message)) if message.contains("missing drawing"))
        );
    }

    #[test]
    fn save_rejects_invalid_project_without_overwriting_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keep.plan");
        std::fs::write(&path, b"keep-original").unwrap();
        let mut p = Project::new("Invalid");
        p.name.clear();
        assert!(matches!(
            save_project(&p, &path),
            Err(StorageError::InvalidProject(_))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), b"keep-original");
    }

    #[test]
    fn schema_gate_rejects_missing_and_unknown_versions() {
        assert!(matches!(
            migrate_project_json(serde_json::json!({"name":"no version"})),
            Err(StorageError::InvalidProject(_))
        ));
        assert!(matches!(
            migrate_project_json(serde_json::json!({"schema_version": PROJECT_SCHEMA_VERSION + 1})),
            Err(StorageError::UnsupportedSchema(_))
        ));
    }

    #[test]
    fn failed_project_save_preserves_existing_destination_directory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("blocked.plan");
        std::fs::create_dir(&path).unwrap();
        let marker = path.join("keep.txt");
        std::fs::write(&marker, "preserve").unwrap();
        assert!(save_project(&Project::new("Blocked"), &path).is_err());
        assert_eq!(std::fs::read_to_string(marker).unwrap(), "preserve");
    }
}
