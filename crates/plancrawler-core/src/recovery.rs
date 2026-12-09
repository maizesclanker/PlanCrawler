use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::model::{PROJECT_SCHEMA_VERSION, Project};

const RECOVERY_SUFFIX: &str = ".recovery.json";
const MAX_RECOVERY_SNAPSHOTS: usize = 5;
const DEFAULT_RECOVERY_DEBOUNCE_SECONDS: u64 = 2;
const MAX_RECOVERY_DEBOUNCE_SECONDS: u64 = 300;

/// User-controlled recovery policy. Disabling autosave does not delete existing snapshots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoverySettings {
    pub autosave_enabled: bool,
    pub debounce_seconds: u64,
}

impl Default for RecoverySettings {
    fn default() -> Self {
        Self {
            autosave_enabled: true,
            debounce_seconds: DEFAULT_RECOVERY_DEBOUNCE_SECONDS,
        }
    }
}

impl RecoverySettings {
    pub fn validate(&self) -> Result<(), RecoveryError> {
        if !(1..=MAX_RECOVERY_DEBOUNCE_SECONDS).contains(&self.debounce_seconds) {
            return Err(RecoveryError::InvalidSettings(format!(
                "autosave interval must be between 1 and {MAX_RECOVERY_DEBOUNCE_SECONDS} seconds"
            )));
        }
        Ok(())
    }
}

/// Load recovery preferences, using safe defaults when no settings file exists.
pub fn load_recovery_settings(path: impl AsRef<Path>) -> Result<RecoverySettings, RecoveryError> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(RecoverySettings::default());
    }
    let settings: RecoverySettings = serde_json::from_reader(File::open(path)?)?;
    settings.validate()?;
    Ok(settings)
}

/// Persist recovery preferences atomically without touching project or recovery snapshots.
pub fn save_recovery_settings(
    settings: &RecoverySettings,
    path: impl AsRef<Path>,
) -> Result<(), RecoveryError> {
    settings.validate()?;
    let path = path.as_ref();
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temporary, settings)?;
    temporary.write_all(b"\n")?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| RecoveryError::Io(error.error))?;
    Ok(())
}

#[derive(Debug, Error)]
pub enum RecoveryError {
    #[error("recovery storage I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("recovery snapshot JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error(
        "recovery snapshot contains unsupported project schema version {0}; this build supports version {PROJECT_SCHEMA_VERSION}"
    )]
    UnsupportedSchema(u32),
    #[error("recovery snapshot is missing a project identifier")]
    InvalidProjectId,
    #[error("recovery settings are invalid: {0}")]
    InvalidSettings(String),
}

/// A recovery copy is intentionally distinct from the user's primary .plan file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoverySnapshot {
    pub project: Project,
    pub source_path: Option<PathBuf>,
    pub snapshot_at: DateTime<Utc>,
}

impl RecoverySnapshot {
    pub fn new(project: Project, source_path: Option<PathBuf>) -> Self {
        Self {
            project,
            source_path,
            snapshot_at: Utc::now(),
        }
    }
}

pub fn recovery_snapshot_path(directory: impl AsRef<Path>, project_id: Uuid) -> PathBuf {
    directory
        .as_ref()
        .join(format!("{project_id}{RECOVERY_SUFFIX}"))
}

/// Write a recovery copy atomically. The original .plan path is metadata only and is never opened.
pub fn save_recovery_snapshot(
    snapshot: &RecoverySnapshot,
    directory: impl AsRef<Path>,
) -> Result<PathBuf, RecoveryError> {
    if snapshot.project.id.is_nil() {
        return Err(RecoveryError::InvalidProjectId);
    }

    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;
    let destination = recovery_snapshot_path(directory, snapshot.project.id);
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(&mut temporary, snapshot)?;
    temporary.write_all(b"\n")?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(&destination)
        .map_err(|error| RecoveryError::Io(error.error))?;
    prune_recovery_snapshots(directory, MAX_RECOVERY_SNAPSHOTS)?;
    Ok(destination)
}

pub fn load_recovery_snapshot(path: impl AsRef<Path>) -> Result<RecoverySnapshot, RecoveryError> {
    let file = File::open(path)?;
    let snapshot: RecoverySnapshot = serde_json::from_reader(file)?;
    if snapshot.project.schema_version != PROJECT_SCHEMA_VERSION {
        return Err(RecoveryError::UnsupportedSchema(
            snapshot.project.schema_version,
        ));
    }
    if snapshot.project.id.is_nil() {
        return Err(RecoveryError::InvalidProjectId);
    }
    Ok(snapshot)
}

/// List snapshot files newest-first. Call load_recovery_snapshot to validate each candidate.
pub fn list_recovery_snapshots(directory: impl AsRef<Path>) -> Result<Vec<PathBuf>, RecoveryError> {
    let directory = directory.as_ref();
    if !directory.exists() {
        return Ok(Vec::new());
    }

    let mut paths = fs::read_dir(directory)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(RECOVERY_SUFFIX))
        })
        .collect::<Vec<_>>();

    paths.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    });
    paths.reverse();
    Ok(paths)
}

/// Remove snapshots beyond the newest `keep` entries.
pub fn prune_recovery_snapshots(
    directory: impl AsRef<Path>,
    keep: usize,
) -> Result<(), RecoveryError> {
    let paths = list_recovery_snapshots(directory)?;
    for stale in paths.into_iter().skip(keep) {
        fs::remove_file(stale)?;
    }
    Ok(())
}

pub fn remove_recovery_snapshot(path: impl AsRef<Path>) -> Result<(), RecoveryError> {
    let path = path.as_ref();
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{load_project, save_project};
    use crate::{TakeoffItem, TakeoffKind};

    #[test]
    fn recovery_settings_default_when_missing_and_round_trip_when_saved() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        assert_eq!(
            load_recovery_settings(&path).unwrap(),
            RecoverySettings::default()
        );
        let settings = RecoverySettings {
            autosave_enabled: false,
            debounce_seconds: 30,
        };
        save_recovery_settings(&settings, &path).unwrap();
        assert_eq!(load_recovery_settings(&path).unwrap(), settings);
    }

    #[test]
    fn recovery_settings_reject_invalid_intervals_and_preserve_existing_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, b"existing-settings").unwrap();
        let invalid = RecoverySettings {
            autosave_enabled: true,
            debounce_seconds: 0,
        };
        assert!(matches!(
            save_recovery_settings(&invalid, &path),
            Err(RecoveryError::InvalidSettings(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), b"existing-settings");
        fs::write(
            &path,
            br#"{"autosave_enabled":true,"debounce_seconds":301}"#,
        )
        .unwrap();
        assert!(matches!(
            load_recovery_settings(&path),
            Err(RecoveryError::InvalidSettings(_))
        ));
    }

    #[test]
    fn recovery_round_trip_keeps_primary_project_untouched() {
        let directory = tempfile::tempdir().unwrap();
        let primary_path = directory.path().join("estimating.plan");
        let recovery_dir = directory.path().join("recovery");
        let mut project = Project::new("Civil package");
        project.add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Area));
        save_project(&project, &primary_path).unwrap();
        let primary_before = fs::read(&primary_path).unwrap();

        project.add_takeoff_item(TakeoffItem::new("Erosion control", TakeoffKind::Linear));
        let snapshot = RecoverySnapshot::new(project.clone(), Some(primary_path.clone()));
        let snapshot_path = save_recovery_snapshot(&snapshot, &recovery_dir).unwrap();
        let restored = load_recovery_snapshot(&snapshot_path).unwrap();

        assert_eq!(restored.project.id, project.id);
        assert_eq!(restored.project.takeoff_items.len(), 2);
        assert_eq!(restored.source_path, Some(primary_path.clone()));
        assert_eq!(fs::read(&primary_path).unwrap(), primary_before);
        assert_eq!(load_project(primary_path).unwrap().takeoff_items.len(), 1);
    }

    #[test]
    fn recovery_list_returns_newest_snapshots_first() {
        let directory = tempfile::tempdir().unwrap();
        let first = RecoverySnapshot::new(Project::new("First"), None);
        let second = RecoverySnapshot::new(Project::new("Second"), None);
        save_recovery_snapshot(&first, directory.path()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        save_recovery_snapshot(&second, directory.path()).unwrap();

        let paths = list_recovery_snapshots(directory.path()).unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(
            load_recovery_snapshot(&paths[0]).unwrap().project.name,
            "Second"
        );
    }

    #[test]
    fn corrupt_recovery_snapshot_returns_json_error() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("broken.recovery.json");
        fs::write(&path, b"{not valid json").unwrap();

        assert!(matches!(
            load_recovery_snapshot(path),
            Err(RecoveryError::Json(_))
        ));
    }

    #[test]
    fn unsupported_recovery_schema_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("future.recovery.json");
        let mut project = Project::new("Future");
        project.schema_version = PROJECT_SCHEMA_VERSION + 1;
        let snapshot = RecoverySnapshot::new(project, None);
        fs::write(&path, serde_json::to_vec(&snapshot).unwrap()).unwrap();

        assert!(matches!(
            load_recovery_snapshot(path),
            Err(RecoveryError::UnsupportedSchema(version))
                if version == PROJECT_SCHEMA_VERSION + 1
        ));
    }

    #[test]
    fn recovery_retention_keeps_only_the_five_newest_projects() {
        let directory = tempfile::tempdir().unwrap();
        for index in 0..7 {
            let snapshot = RecoverySnapshot::new(Project::new(format!("Project {index}")), None);
            save_recovery_snapshot(&snapshot, directory.path()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let paths = list_recovery_snapshots(directory.path()).unwrap();
        assert_eq!(paths.len(), 5);
        assert_eq!(
            load_recovery_snapshot(&paths[0]).unwrap().project.name,
            "Project 6"
        );
        assert_eq!(
            load_recovery_snapshot(&paths[4]).unwrap().project.name,
            "Project 2"
        );
    }

    #[test]
    fn failed_snapshot_write_does_not_destroy_existing_target() {
        let directory = tempfile::tempdir().unwrap();
        let project = Project::new("Blocked");
        let target = recovery_snapshot_path(directory.path(), project.id);
        fs::create_dir(&target).unwrap();
        let marker = target.join("keep.txt");
        fs::write(&marker, "preserve").unwrap();

        let snapshot = RecoverySnapshot::new(project, None);
        assert!(save_recovery_snapshot(&snapshot, directory.path()).is_err());
        assert_eq!(fs::read_to_string(marker).unwrap(), "preserve");
    }
}
