use std::{
    fs, io,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::{Project, load_project, save_project};

const BUNDLE_VERSION: u32 = 1;
const PROJECT_FILE: &str = "project.plan";
const MANIFEST_FILE: &str = "manifest.json";

#[derive(Debug, Error)]
pub enum BundleError {
    #[error("file I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("manifest JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("project persistence error: {0}")]
    Storage(#[from] crate::StorageError),
    #[error("project bundle is invalid: {0}")]
    Invalid(String),
    #[error("drawing PDF is missing: {0}")]
    MissingSource(PathBuf),
    #[error("destination already exists: {0}")]
    DestinationExists(PathBuf),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleManifest {
    format: String,
    bundle_version: u32,
    project_file: String,
    drawings: Vec<BundleDrawing>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleDrawing {
    drawing_id: Uuid,
    file: String,
    page_count: usize,
    size_bytes: u64,
}

/// Export a project and every referenced PDF into a new, self-contained directory.
/// The source project and source PDFs are never modified.
pub fn export_project_bundle(
    project: &Project,
    source_project_path: impl AsRef<Path>,
    destination: impl AsRef<Path>,
) -> Result<(), BundleError> {
    project.validate().map_err(BundleError::Invalid)?;
    let source_project_path = source_project_path.as_ref();
    let destination = destination.as_ref();
    if destination.exists() {
        return Err(BundleError::DestinationExists(destination.to_path_buf()));
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    fs::create_dir(destination)?;

    let result = (|| {
        let drawings_dir = destination.join("drawings");
        fs::create_dir(&drawings_dir)?;
        let base = source_project_path.parent().unwrap_or(Path::new("."));
        let mut bundled_project = project.clone();
        let mut manifest_drawings = Vec::with_capacity(project.drawings.len());

        for drawing in &mut bundled_project.drawings {
            let original = PathBuf::from(&drawing.source_path);
            let resolved = if original.is_absolute() {
                original
            } else {
                base.join(original)
            };
            if !resolved.exists() {
                return Err(BundleError::MissingSource(resolved));
            }
            reject_symlink(&resolved)?;
            if !resolved.is_file() {
                return Err(BundleError::MissingSource(resolved));
            }
            let file_name = format!("{}.pdf", drawing.id);
            let relative = PathBuf::from("drawings").join(&file_name);
            let target = destination.join(&relative);
            fs::copy(&resolved, &target)?;
            let size_bytes = fs::metadata(&target)?.len();
            drawing.source_path = relative.to_string_lossy().into_owned();
            manifest_drawings.push(BundleDrawing {
                drawing_id: drawing.id,
                file: relative.to_string_lossy().into_owned(),
                page_count: drawing.page_count,
                size_bytes,
            });
        }

        save_project(&bundled_project, destination.join(PROJECT_FILE))?;
        let manifest = BundleManifest {
            format: "PlanCrawler project bundle".to_owned(),
            bundle_version: BUNDLE_VERSION,
            project_file: PROJECT_FILE.to_owned(),
            drawings: manifest_drawings,
        };
        fs::write(
            destination.join(MANIFEST_FILE),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result
}

/// Validate and import a bundle into a new directory under destination_parent.
/// Existing destinations are never overwritten. Returns the imported .plan path.
pub fn import_project_bundle(
    bundle_directory: impl AsRef<Path>,
    destination_parent: impl AsRef<Path>,
) -> Result<PathBuf, BundleError> {
    let bundle_directory = bundle_directory.as_ref();
    let destination_parent = destination_parent.as_ref();
    reject_symlink(bundle_directory)?;
    let manifest_path = bundle_directory.join(MANIFEST_FILE);
    reject_symlink(&manifest_path)?;
    let manifest: BundleManifest = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    if manifest.format != "PlanCrawler project bundle" || manifest.bundle_version != BUNDLE_VERSION
    {
        return Err(BundleError::Invalid(
            "unsupported bundle format or version".to_owned(),
        ));
    }
    if manifest.project_file != PROJECT_FILE {
        return Err(BundleError::Invalid(
            "unexpected project filename".to_owned(),
        ));
    }

    let project_path = bundle_directory.join(PROJECT_FILE);
    reject_symlink(&project_path)?;
    let project = load_project(&project_path)?;
    if manifest.drawings.len() != project.drawings.len() {
        return Err(BundleError::Invalid(
            "manifest drawing count does not match project".to_owned(),
        ));
    }

    for entry in &manifest.drawings {
        let relative = Path::new(&entry.file);
        if !is_safe_relative_path(relative)
            || relative != Path::new(&format!("drawings/{}.pdf", entry.drawing_id))
        {
            return Err(BundleError::Invalid(format!(
                "unsafe drawing path: {}",
                entry.file
            )));
        }
        let drawing = project
            .drawings
            .iter()
            .find(|d| d.id == entry.drawing_id)
            .ok_or_else(|| {
                BundleError::Invalid("manifest references an unknown drawing".to_owned())
            })?;
        if drawing.page_count != entry.page_count || Path::new(&drawing.source_path) != relative {
            return Err(BundleError::Invalid(
                "manifest drawing metadata does not match project".to_owned(),
            ));
        }
        let source = bundle_directory.join(relative);
        reject_symlink(&source)?;
        let metadata = fs::metadata(&source)?;
        if !metadata.is_file() || metadata.len() != entry.size_bytes {
            return Err(BundleError::Invalid(format!(
                "drawing file is missing or has an unexpected size: {}",
                entry.file
            )));
        }
    }

    // Validate every project reference is accounted for by exactly one manifest entry.
    for drawing in &project.drawings {
        if manifest
            .drawings
            .iter()
            .filter(|e| e.drawing_id == drawing.id)
            .count()
            != 1
        {
            return Err(BundleError::Invalid(
                "duplicate or missing drawing manifest entry".to_owned(),
            ));
        }
    }

    fs::create_dir_all(destination_parent)?;
    let folder_name = safe_folder_name(&project.name);
    let destination = destination_parent.join(folder_name);
    if destination.exists() {
        return Err(BundleError::DestinationExists(destination));
    }
    if let Err(error) = copy_bundle_tree(bundle_directory, &destination) {
        let _ = fs::remove_dir_all(&destination);
        return Err(error);
    }
    let imported_project_path = destination.join(PROJECT_FILE);
    Ok(imported_project_path)
}

fn copy_bundle_tree(source: &Path, destination: &Path) -> Result<(), BundleError> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        reject_symlink(&path)?;
        let file_type = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if file_type.is_dir() {
            copy_bundle_tree(&path, &target)?;
        } else if file_type.is_file() {
            fs::copy(path, target)?;
        } else {
            return Err(BundleError::Invalid(
                "bundle contains a special filesystem entry".to_owned(),
            ));
        }
    }
    Ok(())
}

fn reject_symlink(path: &Path) -> Result<(), BundleError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(BundleError::Invalid(format!(
            "symbolic links are not allowed: {}",
            path.display()
        )));
    }
    Ok(())
}

fn is_safe_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn safe_folder_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches('_');
    if cleaned.is_empty() {
        "Imported_Project".to_owned()
    } else {
        cleaned.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Drawing, TakeoffItem, TakeoffKind};

    fn project_with_pdf(path: &Path) -> Project {
        fs::write(path, b"%PDF-placeholder").unwrap();
        let mut project = Project::new("Civil Site Plan");
        project.add_drawing(Drawing::new(
            "Sheet C1".to_owned(),
            path.to_string_lossy().into_owned(),
            2,
        ));
        project.add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Area));
        project
    }

    #[test]
    fn bundle_round_trip_copies_pdf_and_keeps_project_references_relative() {
        let temp = tempfile::tempdir().unwrap();
        let pdf = temp.path().join("source.pdf");
        let project = project_with_pdf(&pdf);
        let plan = temp.path().join("original.plan");
        save_project(&project, &plan).unwrap();
        let bundle = temp.path().join("bundle");
        export_project_bundle(&project, &plan, &bundle).unwrap();
        let imported_parent = temp.path().join("imports");
        let imported = import_project_bundle(&bundle, &imported_parent).unwrap();
        let loaded = load_project(&imported).unwrap();
        assert_eq!(loaded.drawings.len(), 1);
        assert_eq!(
            loaded.drawings[0].source_path,
            format!("drawings/{}.pdf", project.drawings[0].id)
        );
        assert!(
            imported
                .parent()
                .unwrap()
                .join(&loaded.drawings[0].source_path)
                .is_file()
        );
        assert!(pdf.is_file());
    }

    #[test]
    fn export_rejects_missing_pdf_without_leaving_partial_bundle() {
        let temp = tempfile::tempdir().unwrap();
        let project = project_with_pdf(&temp.path().join("source.pdf"));
        fs::remove_file(temp.path().join("source.pdf")).unwrap();
        let plan = temp.path().join("original.plan");
        save_project(&project, &plan).unwrap();
        let bundle = temp.path().join("bundle");
        assert!(matches!(
            export_project_bundle(&project, &plan, &bundle),
            Err(BundleError::MissingSource(_))
        ));
        assert!(!bundle.exists());
    }

    #[test]
    fn export_never_overwrites_an_existing_destination() {
        let temp = tempfile::tempdir().unwrap();
        let pdf = temp.path().join("source.pdf");
        let project = project_with_pdf(&pdf);
        let plan = temp.path().join("original.plan");
        save_project(&project, &plan).unwrap();
        let bundle = temp.path().join("bundle");
        fs::create_dir(&bundle).unwrap();
        fs::write(bundle.join("keep.txt"), b"keep").unwrap();
        assert!(matches!(
            export_project_bundle(&project, &plan, &bundle),
            Err(BundleError::DestinationExists(_))
        ));
        assert_eq!(fs::read(bundle.join("keep.txt")).unwrap(), b"keep");
    }

    #[test]
    fn import_rejects_path_traversal_in_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let bundle = temp.path().join("bundle");
        fs::create_dir(&bundle).unwrap();
        fs::write(bundle.join(PROJECT_FILE), b"{}").unwrap();
        let manifest = BundleManifest {
            format: "PlanCrawler project bundle".to_owned(),
            bundle_version: BUNDLE_VERSION,
            project_file: PROJECT_FILE.to_owned(),
            drawings: vec![BundleDrawing {
                drawing_id: Uuid::new_v4(),
                file: "../outside.pdf".to_owned(),
                page_count: 1,
                size_bytes: 1,
            }],
        };
        fs::write(
            bundle.join(MANIFEST_FILE),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        assert!(matches!(
            import_project_bundle(&bundle, temp.path().join("imports")),
            Err(BundleError::Storage(_)) | Err(BundleError::Invalid(_))
        ));
    }
}
