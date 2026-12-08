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
}

/// Save to a temporary file in the destination directory and then replace the target.
pub fn save_project(project: &Project, path: impl AsRef<Path>) -> Result<(), StorageError> {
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

pub fn load_project(path: impl AsRef<Path>) -> Result<Project, StorageError> {
    let file = File::open(path)?;
    let project: Project = serde_json::from_reader(file)?;
    if project.schema_version != PROJECT_SCHEMA_VERSION {
        return Err(StorageError::UnsupportedSchema(project.schema_version));
    }
    Ok(project)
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
