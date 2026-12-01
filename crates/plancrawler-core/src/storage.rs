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
}
