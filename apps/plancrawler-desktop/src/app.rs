use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use pdfium_render::prelude::*;
use plancrawler_core::{
    Drawing, Measurement, MeasurementGeometry, PageScale, Point2D, Project, TakeoffItem,
    TakeoffKind, load_project, save_project,
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Select,
    Calibrate,
    Length,
    Area,
    Perimeter,
    Count,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewItemKind {
    Linear,
    Area,
    Count,
    Volume,
}

impl NewItemKind {
    fn takeoff_kind(self) -> TakeoffKind {
        match self {
            Self::Linear => TakeoffKind::Linear,
            Self::Area => TakeoffKind::Area,
            Self::Count => TakeoffKind::Count,
            Self::Volume => TakeoffKind::Volume,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitSystem {
    Metric,
    Imperial,
}

impl UnitSystem {
    fn label(self) -> &'static str {
        match self {
            Self::Metric => "Metric",
            Self::Imperial => "Imperial",
        }
    }

    fn distance_label(self) -> &'static str {
        match self {
            Self::Metric => "m",
            Self::Imperial => "ft",
        }
    }

    fn distance_to_meters(self, distance: f64) -> f64 {
        match self {
            Self::Metric => distance,
            Self::Imperial => distance * 0.3048,
        }
    }

    fn distance_from_meters(self, distance_m: f64) -> f64 {
        match self {
            Self::Metric => distance_m,
            Self::Imperial => distance_m / 0.3048,
        }
    }
}

#[derive(Clone)]
enum MeasurementHistory {
    Added(Measurement),
    Removed(Measurement),
}

struct TextureCache {
    key: String,
    texture: TextureHandle,
    source_size: [usize; 2],
}

pub struct PlanCrawlerApp {
    project: Project,
    project_path: Option<PathBuf>,
    active_drawing_id: Option<Uuid>,
    active_page: usize,
    active_item_id: Option<Uuid>,
    selected_measurement_id: Option<Uuid>,
    mode: ToolMode,
    pending_points: Vec<Point2D>,
    calibration_distance_m: f64,
    calibration_distance_text: String,
    calibration_input_units: UnitSystem,
    new_item_name: String,
    new_item_kind: NewItemKind,
    new_item_depth_m: String,
    unit_system: UnitSystem,
    show_page_list: bool,
    page_clipboard: Vec<Measurement>,
    page_thumbnail_cache: HashMap<(Uuid, usize), TextureHandle>,
    rename_page: Option<(Uuid, usize, String)>,
    confirm_new_project: bool,
    view_zoom: f32,
    view_offset: Vec2,
    undo_stack: Vec<MeasurementHistory>,
    redo_stack: Vec<MeasurementHistory>,
    status: String,
    pdfium: Option<Pdfium>,
    page_texture: Option<TextureCache>,
}

impl PlanCrawlerApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let pdfium = init_pdfium().ok();
        let mut app = Self {
            project: Project::new("Untitled Project"),
            project_path: None,
            active_drawing_id: None,
            active_page: 0,
            active_item_id: None,
            selected_measurement_id: None,
            mode: ToolMode::Select,
            pending_points: Vec::new(),
            calibration_distance_m: 10.0,
            calibration_distance_text: "10.0".to_owned(),
            calibration_input_units: UnitSystem::Metric,
            new_item_name: "Concrete".to_owned(),
            new_item_kind: NewItemKind::Area,
            new_item_depth_m: "0.15".to_owned(),
            unit_system: UnitSystem::Metric,
            show_page_list: true,
            page_clipboard: Vec::new(),
            page_thumbnail_cache: HashMap::new(),
            rename_page: None,
            confirm_new_project: false,
            view_zoom: 1.0,
            view_offset: Vec2::ZERO,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            status: String::new(),
            pdfium,
            page_texture: None,
        };
        app.add_initial_items();
        if app.pdfium.is_none() {
            app.status =
                "PDFium was not found. Install the PDFium runtime to import and view PDFs."
                    .to_owned();
        } else {
            app.status = "Ready — import a PDF to begin a takeoff.".to_owned();
        }
        app
    }

    fn add_initial_items(&mut self) {
        let concrete = self
            .project
            .add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Area));
        self.project
            .add_takeoff_item(TakeoffItem::new("Site concrete", TakeoffKind::Linear));
        self.active_item_id = Some(concrete);
    }

    fn new_project(&mut self) {
        self.project = Project::new("Untitled Project");
        self.project_path = None;
        self.active_drawing_id = None;
        self.active_page = 0;
        self.active_item_id = None;
        self.selected_measurement_id = None;
        self.pending_points.clear();
        self.page_texture = None;
        self.page_thumbnail_cache.clear();
        self.view_zoom = 1.0;
        self.view_offset = Vec2::ZERO;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.page_clipboard.clear();
        self.rename_page = None;
        self.add_initial_items();
        self.status = "Created a new project.".to_owned();
    }

    fn open_project_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PlanCrawler project", &["plan"])
            .pick_file()
        else {
            return;
        };

        match load_project(&path) {
            Ok(project) => {
                self.active_drawing_id = project.drawings.first().map(|drawing| drawing.id);
                self.active_page = 0;
                self.active_item_id = project.takeoff_items.first().map(|item| item.id);
                self.project = project;
                self.project_path = Some(path);
                self.pending_points.clear();
                self.selected_measurement_id = None;
                self.page_texture = None;
                self.page_thumbnail_cache.clear();
                self.view_zoom = 1.0;
                self.view_offset = Vec2::ZERO;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.status = "Project opened.".to_owned();
            }
            Err(error) => self.status = format!("Could not open project: {error}"),
        }
    }

    fn save_project_dialog(&mut self) {
        let initial_name = format!("{}.plan", self.project.name.replace(' ', "_"));
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&initial_name)
            .add_filter("PlanCrawler project", &["plan"])
            .save_file()
        else {
            return;
        };
        self.save_to_path(path);
    }

    fn save_project(&mut self) {
        if let Some(path) = self.project_path.clone() {
            self.save_to_path(path);
        } else {
            self.save_project_dialog();
        }
    }

    fn save_to_path(&mut self, path: PathBuf) {
        self.project.touch();
        match save_project(&self.project, &path) {
            Ok(()) => {
                self.project_path = Some(path);
                self.status = "Project saved.".to_owned();
            }
            Err(error) => self.status = format!("Could not save project: {error}"),
        }
    }

    fn import_pdf_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF documents", &["pdf"])
            .pick_file()
        else {
            return;
        };
        self.import_pdf(path);
    }

    fn import_pdf(&mut self, path: PathBuf) {
        let Some(pdfium) = self.pdfium.as_ref() else {
            self.status =
                "PDFium is unavailable. Install its native runtime library and restart PlanCrawler."
                    .to_owned();
            return;
        };

        let page_count = match pdfium.load_pdf_from_file(&path, None) {
            Ok(document) => document.pages().len() as usize,
            Err(error) => {
                self.status = format!("Could not read PDF: {error}");
                return;
            }
        };

        if page_count == 0 {
            self.status = "The selected PDF contains no pages.".to_owned();
            return;
        }

        let title = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Drawing")
            .to_owned();
        let drawing = Drawing::new(title, path.to_string_lossy().into_owned(), page_count);
        let drawing_id = self.project.add_drawing(drawing);
        self.active_drawing_id = Some(drawing_id);
        self.active_page = 0;
        self.page_texture = None;
        self.pending_points.clear();
        self.selected_measurement_id = None;
        self.view_zoom = 1.0;
        self.view_offset = Vec2::ZERO;
        self.status = format!("Imported PDF with {page_count} page(s). Calibrate the active page.");
    }

    fn active_drawing(&self) -> Option<&Drawing> {
        let id = self.active_drawing_id?;
        self.project
            .drawings
            .iter()
            .find(|drawing| drawing.id == id)
    }

    fn active_item_kind(&self) -> Option<TakeoffKind> {
        let id = self.active_item_id?;
        self.project
            .takeoff_items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.kind)
    }

    fn add_item(&mut self) {
        let name = self.new_item_name.trim();
        if name.is_empty() {
            self.status = "Enter a name for the takeoff item.".to_owned();
            return;
        }

        let kind = self.new_item_kind.takeoff_kind();
        let mut item = TakeoffItem::new(name, kind);
        if kind == TakeoffKind::Volume {
            let depth = match self.new_item_depth_m.trim().parse::<f64>() {
                Ok(depth) if depth.is_finite() && depth > 0.0 => depth,
                _ => {
                    self.status = "Volume items require a positive depth in meters.".to_owned();
                    return;
                }
            };
            item.depth_m = Some(depth);
        }

        let id = self.project.add_takeoff_item(item);
        self.active_item_id = Some(id);
        self.new_item_name.clear();
        self.status = "Takeoff item added.".to_owned();
    }

    fn add_measurement(&mut self, geometry: MeasurementGeometry) {
        let (Some(drawing_id), Some(item_id)) = (self.active_drawing_id, self.active_item_id)
        else {
            self.status = "Select a drawing and takeoff item first.".to_owned();
            return;
        };

        let measurement = Measurement::new(drawing_id, self.active_page, item_id, geometry);
        self.project.add_measurement(measurement.clone());
        self.undo_stack.push(MeasurementHistory::Added(measurement));
        self.redo_stack.clear();
        self.status = "Measurement added.".to_owned();
    }

    fn finish_length(&mut self) {
        if self.pending_points.len() < 2 {
            self.status = "A linear path requires at least two points.".to_owned();
            return;
        }
        if self.active_item_kind() != Some(TakeoffKind::Linear) {
            self.status = "Select a Linear takeoff item before measuring a path.".to_owned();
            return;
        }

        let points = std::mem::take(&mut self.pending_points);
        let geometry = if points.len() == 2 {
            MeasurementGeometry::Line {
                start: points[0],
                end: points[1],
            }
        } else {
            MeasurementGeometry::Polyline { points }
        };
        self.add_measurement(geometry);
    }

    fn finish_area(&mut self) {
        if self.pending_points.len() < 3 {
            self.status = "An area requires at least three vertices.".to_owned();
            return;
        }
        if !matches!(
            self.active_item_kind(),
            Some(TakeoffKind::Area | TakeoffKind::Volume)
        ) {
            self.status =
                "Select an Area or Volume takeoff item before drawing a polygon.".to_owned();
            return;
        }
        let points = std::mem::take(&mut self.pending_points);
        self.add_measurement(MeasurementGeometry::Polygon { points });
    }

    fn finish_perimeter(&mut self) {
        if self.pending_points.len() < 3 {
            self.status = "A perimeter requires at least three vertices.".to_owned();
            return;
        }
        if self.active_item_kind() != Some(TakeoffKind::Linear) {
            self.status = "Select a Linear takeoff item before measuring a perimeter.".to_owned();
            return;
        }
        let points = std::mem::take(&mut self.pending_points);
        self.add_measurement(MeasurementGeometry::Polygon { points });
    }

    fn remove_measurement_by_id(&mut self, id: Uuid) -> Option<Measurement> {
        let index = self
            .project
            .measurements
            .iter()
            .position(|item| item.id == id)?;
        let removed = self.project.measurements.remove(index);
        self.project.touch();
        Some(removed)
    }

    fn delete_selected_measurement(&mut self) {
        let Some(id) = self.selected_measurement_id else {
            self.status = "Select a measurement before deleting it.".to_owned();
            return;
        };
        if let Some(measurement) = self.remove_measurement_by_id(id) {
            self.undo_stack
                .push(MeasurementHistory::Removed(measurement));
            self.redo_stack.clear();
            self.selected_measurement_id = None;
            self.status = "Measurement deleted. Use Undo to restore it.".to_owned();
        } else {
            self.selected_measurement_id = None;
            self.status = "The selected measurement no longer exists.".to_owned();
        }
    }

    fn undo(&mut self) {
        let Some(change) = self.undo_stack.pop() else {
            self.status = "Nothing to undo.".to_owned();
            return;
        };

        match &change {
            MeasurementHistory::Added(measurement) => {
                self.remove_measurement_by_id(measurement.id);
                self.selected_measurement_id = None;
            }
            MeasurementHistory::Removed(measurement) => {
                self.project.add_measurement(measurement.clone());
                self.selected_measurement_id = Some(measurement.id);
            }
        }
        self.redo_stack.push(change);
        self.status = "Undo complete.".to_owned();
    }

    fn redo(&mut self) {
        let Some(change) = self.redo_stack.pop() else {
            self.status = "Nothing to redo.".to_owned();
            return;
        };

        match &change {
            MeasurementHistory::Added(measurement) => {
                self.project.add_measurement(measurement.clone());
                self.selected_measurement_id = Some(measurement.id);
            }
            MeasurementHistory::Removed(measurement) => {
                self.remove_measurement_by_id(measurement.id);
                self.selected_measurement_id = None;
            }
        }
        self.undo_stack.push(change);
        self.status = "Redo complete.".to_owned();
    }

    fn select_measurement_at(&mut self, point: Point2D, tolerance_pixels: f64) {
        let Some(drawing_id) = self.active_drawing_id else {
            self.selected_measurement_id = None;
            return;
        };

        let selected = self
            .project
            .measurements
            .iter()
            .filter(|measurement| {
                measurement.drawing_id == drawing_id && measurement.page_index == self.active_page
            })
            .map(|measurement| {
                (
                    measurement.id,
                    measurement_distance_pixels(&measurement.geometry, point),
                )
            })
            .filter(|(_, distance)| *distance <= tolerance_pixels)
            .min_by(|left, right| left.1.total_cmp(&right.1))
            .map(|(id, _)| id);

        self.selected_measurement_id = selected;
        self.status = if selected.is_some() {
            "Measurement selected. Delete, Undo, or continue measuring.".to_owned()
        } else {
            "No measurement selected.".to_owned()
        };
    }

    fn handle_page_click(&mut self, point: Point2D) {
        match self.mode {
            ToolMode::Select => {}
            ToolMode::Calibrate => {
                if self.pending_points.is_empty() {
                    self.pending_points.push(point);
                    self.status =
                        "Calibration: click the second end of the known distance.".to_owned();
                    return;
                }

                let start = self.pending_points[0];
                self.pending_points.clear();
                let reference_pixels = start.distance_to(point);
                let displayed_distance = match self.calibration_distance_text.trim().parse::<f64>()
                {
                    Ok(value) if value.is_finite() && value > 0.0 => value,
                    _ => {
                        self.status = format!(
                            "Enter a positive calibration distance in {}.",
                            self.unit_system.distance_label()
                        );
                        return;
                    }
                };
                let real_distance_m = self.unit_system.distance_to_meters(displayed_distance);
                self.calibration_distance_m = real_distance_m;

                let scale = match PageScale::new(reference_pixels, real_distance_m) {
                    Ok(scale) => scale,
                    Err(error) => {
                        self.status = format!("Could not set page scale: {error}");
                        return;
                    }
                };

                let Some(drawing_id) = self.active_drawing_id else {
                    return;
                };
                let Some(drawing) = self
                    .project
                    .drawings
                    .iter_mut()
                    .find(|drawing| drawing.id == drawing_id)
                else {
                    return;
                };
                let Some(page) = drawing.page_mut(self.active_page) else {
                    return;
                };
                page.scale = Some(scale);
                self.project.touch();
                self.status = format!(
                    "Page calibrated: {:.4} {} per rendered pixel.",
                    self.unit_system
                        .distance_from_meters(scale.meters_per_pixel()),
                    self.unit_system.distance_label()
                );
            }
            ToolMode::Length => {
                if self.active_item_kind() != Some(TakeoffKind::Linear) {
                    self.status =
                        "Select a Linear takeoff item before measuring a path.".to_owned();
                    return;
                }
                self.pending_points.push(point);
                self.status = format!(
                    "Linear path: {} point(s). Choose Finish path when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Area => {
                if !matches!(
                    self.active_item_kind(),
                    Some(TakeoffKind::Area | TakeoffKind::Volume)
                ) {
                    self.status = "Select an Area or Volume takeoff item before drawing a polygon."
                        .to_owned();
                    return;
                }
                self.pending_points.push(point);
                self.status = format!(
                    "Area: {} point(s) placed. Choose Finish area when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Perimeter => {
                if self.active_item_kind() != Some(TakeoffKind::Linear) {
                    self.status =
                        "Select a Linear takeoff item before measuring a perimeter.".to_owned();
                    return;
                }
                self.pending_points.push(point);
                self.status = format!(
                    "Perimeter: {} point(s). Choose Finish perimeter when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Count => {
                if self.active_item_kind() != Some(TakeoffKind::Count) {
                    self.status =
                        "Select a Count takeoff item before placing count markers.".to_owned();
                    return;
                }
                self.add_measurement(MeasurementGeometry::Count { position: point });
            }
        }
    }

    fn activate_page(&mut self, drawing_id: Uuid, page_index: usize) {
        let page_exists = self
            .project
            .drawings
            .iter()
            .find(|drawing| drawing.id == drawing_id)
            .is_some_and(|drawing| page_index < drawing.page_count);
        if !page_exists {
            return;
        }

        if self.active_drawing_id != Some(drawing_id) || self.active_page != page_index {
            self.active_drawing_id = Some(drawing_id);
            self.active_page = page_index;
            self.page_texture = None;
            self.pending_points.clear();
            self.selected_measurement_id = None;
            self.view_zoom = 1.0;
            self.view_offset = Vec2::ZERO;
        }
    }

    fn copy_page_markups(&mut self, drawing_id: Uuid, page_index: usize) {
        self.page_clipboard = self
            .project
            .measurements
            .iter()
            .filter(|measurement| {
                measurement.drawing_id == drawing_id && measurement.page_index == page_index
            })
            .cloned()
            .collect();
        self.status = format!(
            "Copied {} takeoff markup(s). Paste them onto another page.",
            self.page_clipboard.len()
        );
    }

    fn paste_page_markups(&mut self, drawing_id: Uuid, page_index: usize) {
        if self.page_clipboard.is_empty() {
            self.status =
                "The page clipboard is empty. Copy a page's takeoff markups first.".to_owned();
            return;
        }

        let mut pasted = 0usize;
        for mut measurement in self.page_clipboard.clone() {
            measurement.id = Uuid::new_v4();
            measurement.drawing_id = drawing_id;
            measurement.page_index = page_index;
            self.project.add_measurement(measurement.clone());
            self.undo_stack.push(MeasurementHistory::Added(measurement));
            pasted += 1;
        }
        self.redo_stack.clear();
        self.status = format!("Pasted {pasted} takeoff markup(s). Use Undo to remove them.");
    }

    fn clear_page_markups(&mut self, drawing_id: Uuid, page_index: usize) {
        let ids: Vec<Uuid> = self
            .project
            .measurements
            .iter()
            .filter(|measurement| {
                measurement.drawing_id == drawing_id && measurement.page_index == page_index
            })
            .map(|measurement| measurement.id)
            .collect();

        for id in &ids {
            if let Some(measurement) = self.remove_measurement_by_id(*id) {
                self.undo_stack
                    .push(MeasurementHistory::Removed(measurement));
            }
        }
        if self
            .selected_measurement_id
            .is_some_and(|selected| ids.contains(&selected))
        {
            self.selected_measurement_id = None;
        }
        self.redo_stack.clear();
        self.status = format!(
            "Cleared {} takeoff markup(s). Use Undo to restore them.",
            ids.len()
        );
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if self.confirm_new_project {
            let mut create_project = false;
            let mut cancel = false;
            egui::Window::new("Create a new project?")
                .id(egui::Id::new("confirm_new_project"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("Creating a new project will close the current project.");
                    ui.label("Make sure your work is saved before continuing.");
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                        if ui.button("Create new project").clicked() {
                            create_project = true;
                        }
                    });
                });
            if create_project {
                self.confirm_new_project = false;
                self.new_project();
            } else if cancel {
                self.confirm_new_project = false;
            }
        }

        if self.rename_page.is_some() {
            let mut save_name = false;
            let mut cancel = false;
            egui::Window::new("Rename page")
                .id(egui::Id::new("rename_page"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    if let Some((_, _, name)) = self.rename_page.as_mut() {
                        ui.label("Page name");
                        let response = ui.text_edit_singleline(name);
                        response.request_focus();
                        ui.horizontal(|ui| {
                            if ui.button("Cancel").clicked() {
                                cancel = true;
                            }
                            if ui.button("Rename").clicked() {
                                save_name = true;
                            }
                        });
                    }
                });
            if save_name && let Some((drawing_id, page_index, name)) = self.rename_page.take() {
                let title = name.trim().to_owned();
                if !title.is_empty()
                    && let Some(page) = self
                        .project
                        .drawings
                        .iter_mut()
                        .find(|drawing| drawing.id == drawing_id)
                        .and_then(|drawing| drawing.page_mut(page_index))
                {
                    page.title = title;
                    self.project.touch();
                    self.status = "Page renamed.".to_owned();
                }
            } else if cancel {
                self.rename_page = None;
            }
        }
    }

    fn ensure_page_thumbnail(
        &mut self,
        ctx: &egui::Context,
        drawing_id: Uuid,
        source_path: &str,
        page_index: usize,
    ) -> Option<TextureHandle> {
        let key = (drawing_id, page_index);
        if let Some(texture) = self.page_thumbnail_cache.get(&key) {
            return Some(texture.clone());
        }

        let pdfium = self.pdfium.as_ref()?;
        let image = render_pdf_thumbnail(pdfium, Path::new(source_path), page_index).ok()?;
        let rgba = image.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        let texture = ctx.load_texture(
            format!("thumbnail-{drawing_id}-{page_index}"),
            color_image,
            TextureOptions::LINEAR,
        );
        self.page_thumbnail_cache.insert(key, texture.clone());
        Some(texture)
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.confirm_new_project || self.rename_page.is_some()
        {
            return;
        }

        let shortcuts = ctx.input(|input| {
            let command = input.modifiers.command;
            (
                command && input.key_pressed(egui::Key::N),
                command && input.key_pressed(egui::Key::O),
                command && input.key_pressed(egui::Key::S),
                command && input.key_pressed(egui::Key::Z) && !input.modifiers.shift,
                command
                    && (input.key_pressed(egui::Key::Y)
                        || (input.key_pressed(egui::Key::Z) && input.modifiers.shift)),
                input.key_pressed(egui::Key::Delete),
                input.key_pressed(egui::Key::Escape),
                input.key_pressed(egui::Key::PageUp),
                input.key_pressed(egui::Key::PageDown),
                input.key_pressed(egui::Key::F) && !command,
                input.key_pressed(egui::Key::V) && !command,
                input.key_pressed(egui::Key::K) && !command,
                input.key_pressed(egui::Key::L) && !command,
                input.key_pressed(egui::Key::A) && !command,
                input.key_pressed(egui::Key::P) && !command,
                input.key_pressed(egui::Key::T) && !command,
            )
        });

        let (
            new_project,
            open_project,
            save_project,
            undo,
            redo,
            delete,
            escape,
            previous_page,
            next_page,
            fit_page,
            select_tool,
            calibrate_tool,
            linear_tool,
            area_tool,
            perimeter_tool,
            count_tool,
        ) = shortcuts;

        if new_project {
            self.confirm_new_project = true;
        }
        if open_project {
            self.open_project_dialog();
        }
        if save_project {
            self.save_project();
        }
        if undo {
            self.undo();
        }
        if redo {
            self.redo();
        }
        if delete {
            self.delete_selected_measurement();
        }
        if escape {
            self.pending_points.clear();
            self.selected_measurement_id = None;
            self.rename_page = None;
            self.status = "Selection cleared.".to_owned();
        }
        if previous_page
            && let Some(drawing_id) = self.active_drawing_id
            && self.active_page > 0
        {
            self.activate_page(drawing_id, self.active_page - 1);
        }
        if next_page
            && let Some(drawing_id) = self.active_drawing_id
            && let Some(drawing) = self.active_drawing()
            && self.active_page + 1 < drawing.page_count
        {
            self.activate_page(drawing_id, self.active_page + 1);
        }
        if fit_page {
            self.view_zoom = 1.0;
            self.view_offset = Vec2::ZERO;
        }

        let requested_mode = if select_tool {
            Some(ToolMode::Select)
        } else if calibrate_tool {
            Some(ToolMode::Calibrate)
        } else if linear_tool {
            Some(ToolMode::Length)
        } else if area_tool {
            Some(ToolMode::Area)
        } else if perimeter_tool {
            Some(ToolMode::Perimeter)
        } else if count_tool {
            Some(ToolMode::Count)
        } else {
            None
        };
        if let Some(mode) = requested_mode
            && mode != self.mode
        {
            self.mode = mode;
            self.pending_points.clear();
        }
    }

    fn ensure_page_texture(&mut self, ctx: &egui::Context) {
        let Some(drawing) = self.active_drawing() else {
            self.page_texture = None;
            return;
        };
        let key = format!(
            "{}:{}:{}",
            drawing.id, self.active_page, drawing.source_path
        );
        if self
            .page_texture
            .as_ref()
            .is_some_and(|cache| cache.key == key)
        {
            return;
        }

        let path = PathBuf::from(&drawing.source_path);
        let drawing_title = drawing.title.clone();
        let Some(pdfium) = self.pdfium.as_ref() else {
            self.status = "PDFium is unavailable; install the native PDFium library.".to_owned();
            self.page_texture = None;
            return;
        };

        match render_pdf_page(pdfium, &path, self.active_page) {
            Ok(image) => {
                let rgba = image.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let texture =
                    ctx.load_texture(format!("page-{key}"), color_image, TextureOptions::LINEAR);
                self.page_texture = Some(TextureCache {
                    key,
                    texture,
                    source_size: size,
                });
                self.status = format!("Viewing {drawing_title}, page {}.", self.active_page + 1);
            }
            Err(error) => {
                self.page_texture = None;
                self.status = format!("Could not render PDF page: {error}");
            }
        }
    }

    fn show_top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("New").clicked() {
                    self.confirm_new_project = true;
                }
                if ui.button("Open project").clicked() {
                    self.open_project_dialog();
                }
                if ui.button("Save project").clicked() {
                    self.save_project();
                }
                if ui.button("Import PDF").clicked() {
                    self.import_pdf_dialog();
                }
                ui.menu_button("Preferences", |ui| {
                    ui.label("Quantity display units");
                    ui.separator();
                    ui.radio_value(&mut self.unit_system, UnitSystem::Metric, "Metric");
                    ui.radio_value(&mut self.unit_system, UnitSystem::Imperial, "Imperial");
                });
                ui.separator();
                ui.label(&self.project.name);
                ui.separator();
                ui.label(&self.status);
            });
        });
    }

    fn show_drawings_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("drawings_panel")
            .default_size(255.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.heading("Drawings");
                ui.checkbox(&mut self.show_page_list, "List PDF pages");
                ui.separator();

                let drawings: Vec<(Uuid, String, String, usize, Vec<(usize, String)>)> = self
                    .project
                    .drawings
                    .iter()
                    .map(|drawing| {
                        let pages = (0..drawing.page_count)
                            .map(|page_index| {
                                let title = drawing
                                    .page(page_index)
                                    .map(|page| page.title.trim())
                                    .filter(|title| !title.is_empty())
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| format!("Page {}", page_index + 1));
                                (page_index, title)
                            })
                            .collect();
                        (
                            drawing.id,
                            drawing.title.clone(),
                            drawing.source_path.clone(),
                            drawing.page_count,
                            pages,
                        )
                    })
                    .collect();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (drawing_id, title, source_path, page_count, pages) in drawings {
                        let selected_drawing = self.active_drawing_id == Some(drawing_id);
                        let heading = ui.selectable_label(selected_drawing, &title);
                        if heading.clicked() {
                            self.activate_page(drawing_id, 0);
                        }

                        if self.show_page_list {
                            ui.indent(("drawing_pages", drawing_id), |ui| {
                                for (page_index, page_title) in &pages {
                                    let selected =
                                        selected_drawing && self.active_page == *page_index;
                                    let thumbnail_size = Vec2::new(58.0, 76.0);
                                    let row_area = ui.available_rect_before_wrap();
                                    let thumbnail_visible = ui.clip_rect().intersects(
                                        Rect::from_min_size(row_area.min, thumbnail_size),
                                    );
                                    let thumbnail = if thumbnail_visible {
                                        self.ensure_page_thumbnail(
                                            ui.ctx(),
                                            drawing_id,
                                            &source_path,
                                            *page_index,
                                        )
                                    } else {
                                        None
                                    };

                                    ui.horizontal(|ui| {
                                        if let Some(texture) = thumbnail {
                                            ui.add(egui::Image::new((
                                                texture.id(),
                                                thumbnail_size,
                                            )));
                                        } else {
                                            let (rect, _) = ui.allocate_exact_size(
                                                thumbnail_size,
                                                Sense::hover(),
                                            );
                                            ui.painter().rect_filled(
                                                rect,
                                                2.0,
                                                Color32::from_gray(65),
                                            );
                                            ui.painter().text(
                                                rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                "PDF",
                                                egui::FontId::proportional(11.0),
                                                Color32::LIGHT_GRAY,
                                            );
                                        }

                                        let label =
                                            format!("{:02}  {}", page_index + 1, page_title);
                                        let response = ui.selectable_label(selected, label);
                                        if response.clicked() || response.secondary_clicked() {
                                            self.activate_page(drawing_id, *page_index);
                                        }
                                        response.on_hover_text(
                                            "Click to open this page. Right-click for page actions.",
                                        ).context_menu(|ui| {
                                            ui.label("Takeoff markups");
                                            if ui.button("Rename").clicked() {
                                                self.rename_page = Some((
                                                    drawing_id,
                                                    *page_index,
                                                    page_title.clone(),
                                                ));
                                                ui.close();
                                            }
                                            if ui.button("Copy").clicked() {
                                                self.activate_page(drawing_id, *page_index);
                                                self.copy_page_markups(drawing_id, *page_index);
                                                ui.close();
                                            }
                                            if ui
                                                .add_enabled(
                                                    !self.page_clipboard.is_empty(),
                                                    egui::Button::new("Paste"),
                                                )
                                                .clicked()
                                            {
                                                self.activate_page(drawing_id, *page_index);
                                                self.paste_page_markups(drawing_id, *page_index);
                                                ui.close();
                                            }
                                            ui.separator();
                                            if ui.button("Clear takeoff markups").clicked() {
                                                self.activate_page(drawing_id, *page_index);
                                                self.clear_page_markups(drawing_id, *page_index);
                                                ui.close();
                                            }
                                        });
                                    });
                                }
                            });
                        } else if selected_drawing {
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(self.active_page > 0, egui::Button::new("◀"))
                                    .clicked()
                                {
                                    self.activate_page(drawing_id, self.active_page - 1);
                                }
                                ui.label(format!(
                                    "Page {} of {}",
                                    self.active_page + 1,
                                    page_count
                                ));
                                if ui
                                    .add_enabled(
                                        self.active_page + 1 < page_count,
                                        egui::Button::new("▶"),
                                    )
                                    .clicked()
                                {
                                    self.activate_page(drawing_id, self.active_page + 1);
                                }
                            });
                        }
                        ui.add_space(4.0);
                    }
                });

                if self.project.drawings.is_empty() {
                    ui.label("Import a PDF to add the first drawing.");
                }
            });
    }

    fn show_takeoff_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("takeoff_panel")
            .default_size(285.0)
            .resizable(true)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Takeoff items");
                    ui.small(format!(
                        "Display units: {} (Preferences)",
                        self.unit_system.label()
                    ));

                    for row in self.project.schedule() {
                        let selected = self.active_item_id == Some(row.item_id);
                        let (quantity, unit) =
                            display_quantity(row.kind, row.quantity, self.unit_system);
                        let (waste_quantity, _) = display_quantity(
                            row.kind,
                            row.waste_adjusted_quantity,
                            self.unit_system,
                        );
                        ui.group(|ui| {
                            if ui.selectable_label(selected, &row.name).clicked() {
                                self.active_item_id = Some(row.item_id);
                                self.selected_measurement_id = None;
                            }
                            ui.label(format!(
                                "{:.2} {}  (+waste: {:.2} {})",
                                quantity, unit, waste_quantity, unit
                            ));
                            ui.small(format!("{} measurement(s) included", row.measured_count));
                            if row.unscaled_count > 0 {
                                ui.small(format!(
                                    "{} measurement(s) not counted — page scale missing",
                                    row.unscaled_count
                                ));
                            }
                        });
                    }

                    ui.separator();
                    ui.label("Add item");
                    ui.text_edit_singleline(&mut self.new_item_name);
                    egui::ComboBox::from_label("Measurement")
                        .selected_text(match self.new_item_kind {
                            NewItemKind::Linear => "Linear",
                            NewItemKind::Area => "Area",
                            NewItemKind::Count => "Count",
                            NewItemKind::Volume => "Volume",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.new_item_kind,
                                NewItemKind::Linear,
                                "Linear",
                            );
                            ui.selectable_value(&mut self.new_item_kind, NewItemKind::Area, "Area");
                            ui.selectable_value(
                                &mut self.new_item_kind,
                                NewItemKind::Count,
                                "Count",
                            );
                            ui.selectable_value(
                                &mut self.new_item_kind,
                                NewItemKind::Volume,
                                "Volume",
                            );
                        });
                    if self.new_item_kind == NewItemKind::Volume {
                        ui.horizontal(|ui| {
                            ui.label("Depth (m)");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.new_item_depth_m)
                                    .desired_width(70.0),
                            );
                        });
                    }
                    if ui.button("Add takeoff item").clicked() {
                        self.add_item();
                    }

                    if let Some(item_id) = self.active_item_id
                        && let Some(item) = self
                            .project
                            .takeoff_items
                            .iter_mut()
                            .find(|item| item.id == item_id)
                    {
                        ui.separator();
                        ui.label(format!("Selected: {}", item.name));
                        let waste_changed = ui
                            .add(
                                egui::Slider::new(&mut item.waste_percent, 0.0..=100.0)
                                    .text("Waste %"),
                            )
                            .changed();

                        let depth_changed = if item.kind == TakeoffKind::Volume {
                            let needs_default = item.depth_m.is_none();
                            let mut depth = item.depth_m.unwrap_or(0.15);
                            let changed = ui
                                .add(
                                    egui::DragValue::new(&mut depth)
                                        .speed(0.01)
                                        .range(0.001..=10.0),
                                )
                                .changed();
                            if changed || needs_default {
                                item.depth_m = Some(depth);
                            }
                            changed || needs_default
                        } else {
                            false
                        };

                        if waste_changed || depth_changed {
                            self.project.touch();
                        }
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label("Selected measurement");
                        ui.add_enabled_ui(self.selected_measurement_id.is_some(), |ui| {
                            if ui.button("Delete").clicked() {
                                self.delete_selected_measurement();
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Undo").clicked() {
                            self.undo();
                        }
                        if ui.button("Redo").clicked() {
                            self.redo();
                        }
                    });
                });
            });
    }

    fn show_canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.calibration_input_units != self.unit_system {
            self.calibration_distance_text = format!(
                "{:.4}",
                self.unit_system
                    .distance_from_meters(self.calibration_distance_m)
            );
            self.calibration_input_units = self.unit_system;
        }
        self.ensure_page_texture(&ctx);

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let old_mode = self.mode;
                ui.selectable_value(&mut self.mode, ToolMode::Select, "Select / Pan");
                ui.selectable_value(&mut self.mode, ToolMode::Calibrate, "Calibrate");
                ui.selectable_value(&mut self.mode, ToolMode::Length, "Linear path");
                ui.selectable_value(&mut self.mode, ToolMode::Area, "Area / Volume");
                ui.selectable_value(&mut self.mode, ToolMode::Perimeter, "Perimeter");
                ui.selectable_value(&mut self.mode, ToolMode::Count, "Count");
                if old_mode != self.mode {
                    self.pending_points.clear();
                }

                if ui.button("Finish path").clicked() {
                    self.finish_length();
                }
                if ui.button("Finish area").clicked() {
                    self.finish_area();
                }
                if ui.button("Finish perimeter").clicked() {
                    self.finish_perimeter();
                }
                if ui.button("Undo point").clicked() && !self.pending_points.is_empty() {
                    self.pending_points.pop();
                }
                if self.mode == ToolMode::Calibrate {
                    ui.separator();
                    ui.label(format!(
                        "Known distance ({}):",
                        self.unit_system.distance_label()
                    ));
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.calibration_distance_text)
                            .desired_width(85.0),
                    );
                    if response.changed()
                        && let Ok(value) = self.calibration_distance_text.trim().parse::<f64>()
                        && value.is_finite()
                        && value > 0.0
                    {
                        self.calibration_distance_m = self.unit_system.distance_to_meters(value);
                    }
                }

                ui.separator();
                if ui.button("Fit page").clicked() {
                    self.view_zoom = 1.0;
                    self.view_offset = Vec2::ZERO;
                }
                ui.add(
                    egui::Slider::new(&mut self.view_zoom, 0.25..=4.0)
                        .text("Zoom")
                        .logarithmic(true),
                );
            });
            ui.separator();

            if let Some(cache) = self.page_texture.as_ref() {
                let source_size = cache.source_size;
                let texture_id = cache.texture.id();
                let available = ui.available_size();
                let (viewport_rect, response) =
                    ui.allocate_exact_size(available, Sense::click_and_drag());

                let source_width = source_size[0].max(1) as f32;
                let source_height = source_size[1].max(1) as f32;
                let fit_scale = (available.x / source_width)
                    .min(available.y / source_height)
                    .clamp(0.05, 1.0);
                let display_size = Vec2::new(
                    source_width * fit_scale * self.view_zoom,
                    source_height * fit_scale * self.view_zoom,
                );
                let image_rect =
                    Rect::from_center_size(viewport_rect.center() + self.view_offset, display_size);
                let painter = ui.painter().with_clip_rect(viewport_rect);

                painter.rect_filled(viewport_rect, 0.0, Color32::from_gray(45));
                painter.image(
                    texture_id,
                    image_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );

                let middle_button_down = ctx.input(|input| {
                    input.pointer.button_down(egui::PointerButton::Middle)
                });
                if response.hovered() && middle_button_down {
                    self.view_offset += ctx.input(|input| input.pointer.delta());
                } else if self.mode == ToolMode::Select && response.dragged() {
                    self.view_offset += ctx.input(|input| input.pointer.delta());
                }

                let scroll_y = ctx.input(|input| input.smooth_scroll_delta.y);
                if response.hovered() && scroll_y.abs() > f32::EPSILON {
                    let pointer = ctx
                        .input(|input| input.pointer.hover_pos())
                        .unwrap_or(viewport_rect.center());
                    let zoom_factor = (scroll_y * 0.0015).exp();
                    let next_zoom = (self.view_zoom * zoom_factor).clamp(0.25, 4.0);
                    let zoom_ratio = next_zoom / self.view_zoom;
                    let cursor_from_center = pointer - viewport_rect.center();
                    self.view_offset =
                        cursor_from_center - (cursor_from_center - self.view_offset) * zoom_ratio;
                    self.view_zoom = next_zoom;
                }

                if response.clicked_by(egui::PointerButton::Primary)
                    && let Some(position) = response.interact_pointer_pos()
                    && image_rect.contains(position)
                {
                    let point = Point2D::new(
                        ((position.x - image_rect.left()) / image_rect.width() * source_width)
                            as f64,
                        ((position.y - image_rect.top()) / image_rect.height() * source_height)
                            as f64,
                    );

                    if self.mode == ToolMode::Select {
                        let screen_scale = image_rect.width() / source_width;
                        self.select_measurement_at(point, 12.0 / screen_scale as f64);
                    } else {
                        self.handle_page_click(point);
                    }
                }

                self.paint_measurements(&painter, image_rect, source_size);
            } else if self.active_drawing_id.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("PlanCrawler");
                        ui.label("Import a PDF to start reviewing and measuring a plan set.");
                        if ui.button("Import PDF").clicked() {
                            self.import_pdf_dialog();
                        }
                    });
                });
            } else {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        "The page is not available. Check that the source PDF exists and PDFium is installed.",
                    );
                });
            }
        });
    }

    fn paint_measurements(&self, painter: &egui::Painter, rect: Rect, source_size: [usize; 2]) {
        let Some(drawing_id) = self.active_drawing_id else {
            return;
        };
        let width = source_size[0].max(1) as f64;
        let height = source_size[1].max(1) as f64;
        let to_screen = |point: Point2D| {
            Pos2::new(
                rect.left() + (point.x / width) as f32 * rect.width(),
                rect.top() + (point.y / height) as f32 * rect.height(),
            )
        };

        for measurement in self.project.measurements.iter().filter(|measurement| {
            measurement.drawing_id == drawing_id && measurement.page_index == self.active_page
        }) {
            let Some(item) = self
                .project
                .takeoff_items
                .iter()
                .find(|item| item.id == measurement.takeoff_item_id)
            else {
                continue;
            };
            let selected = self.selected_measurement_id == Some(measurement.id);
            let color = if selected {
                Color32::YELLOW
            } else {
                Color32::from_rgb(item.color[0], item.color[1], item.color[2])
            };
            let stroke = Stroke::new(if selected { 4.0 } else { 2.5 }, color);

            match &measurement.geometry {
                MeasurementGeometry::Line { start, end } => {
                    painter.line_segment([to_screen(*start), to_screen(*end)], stroke);
                }
                MeasurementGeometry::Polyline { points } => {
                    let screen_points: Vec<Pos2> = points.iter().copied().map(to_screen).collect();
                    if screen_points.len() >= 2 {
                        painter.add(egui::Shape::line(screen_points, stroke));
                    }
                }
                MeasurementGeometry::Polygon { points } => {
                    let screen_points: Vec<Pos2> = points.iter().copied().map(to_screen).collect();
                    if screen_points.len() >= 3 {
                        painter.add(egui::Shape::closed_line(screen_points, stroke));
                    }
                }
                MeasurementGeometry::Count { position } => {
                    let center = to_screen(*position);
                    painter.circle_filled(center, 5.0, color);
                    painter.circle_stroke(center, 8.0, Stroke::new(1.5, Color32::WHITE));
                }
            }
        }

        if !self.pending_points.is_empty() {
            let points: Vec<Pos2> = self.pending_points.iter().copied().map(to_screen).collect();
            for point in &points {
                painter.circle_filled(*point, 4.0, Color32::YELLOW);
            }
            if points.len() >= 2 {
                let pending_shape = match self.mode {
                    ToolMode::Area | ToolMode::Perimeter if points.len() >= 3 => {
                        egui::Shape::closed_line(points, Stroke::new(1.5, Color32::YELLOW))
                    }
                    _ => egui::Shape::line(points, Stroke::new(1.5, Color32::YELLOW)),
                };
                painter.add(pending_shape);
            }
        }
    }
}

impl eframe::App for PlanCrawlerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keyboard_shortcuts(&ctx);
        self.show_top_bar(ui);
        self.show_drawings_panel(ui);
        self.show_takeoff_panel(ui);
        self.show_canvas(ui);
        self.show_dialogs(&ctx);
    }
}

fn display_quantity(kind: TakeoffKind, quantity: f64, unit_system: UnitSystem) -> (f64, String) {
    match unit_system {
        UnitSystem::Metric => (quantity, kind.unit_label().to_owned()),
        UnitSystem::Imperial => match kind {
            TakeoffKind::Linear => (quantity * 3.280_839_895, "ft".to_owned()),
            TakeoffKind::Area => (quantity * 10.763_910_417, "ft²".to_owned()),
            TakeoffKind::Count => (quantity, "ea".to_owned()),
            TakeoffKind::Volume => (quantity * 1.307_950_62, "yd³".to_owned()),
        },
    }
}

fn measurement_distance_pixels(geometry: &MeasurementGeometry, point: Point2D) -> f64 {
    match geometry {
        MeasurementGeometry::Line { start, end } => distance_to_segment(point, *start, *end),
        MeasurementGeometry::Polyline { points } => path_distance(point, points, false),
        MeasurementGeometry::Polygon { points } => path_distance(point, points, true),
        MeasurementGeometry::Count { position } => point.distance_to(*position),
    }
}

fn path_distance(point: Point2D, points: &[Point2D], closed: bool) -> f64 {
    if points.len() < 2 {
        return f64::INFINITY;
    }
    let mut distance = points
        .windows(2)
        .map(|pair| distance_to_segment(point, pair[0], pair[1]))
        .fold(f64::INFINITY, f64::min);

    if closed && points.len() >= 3 {
        distance = distance.min(distance_to_segment(
            point,
            *points.last().expect("at least three points"),
            points[0],
        ));
    }
    distance
}

fn distance_to_segment(point: Point2D, start: Point2D, end: Point2D) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length_squared = dx * dx + dy * dy;
    if length_squared <= f64::EPSILON {
        return point.distance_to(start);
    }

    let projection =
        (((point.x - start.x) * dx + (point.y - start.y) * dy) / length_squared).clamp(0.0, 1.0);
    let closest = Point2D::new(start.x + projection * dx, start.y + projection * dy);
    point.distance_to(closest)
}

fn init_pdfium() -> Result<Pdfium, String> {
    let library_path = Pdfium::pdfium_platform_library_name_at_path("./");
    let bindings = Pdfium::bind_to_library(library_path)
        .or_else(|_| Pdfium::bind_to_system_library())
        .map_err(|error| error.to_string())?;
    Ok(Pdfium::new(bindings))
}

fn render_pdf_page(
    pdfium: &Pdfium,
    path: &Path,
    page_index: usize,
) -> Result<image::DynamicImage, String> {
    render_pdf_page_at_size(pdfium, path, page_index, 1600, 2200)
}

fn render_pdf_thumbnail(
    pdfium: &Pdfium,
    path: &Path,
    page_index: usize,
) -> Result<image::DynamicImage, String> {
    render_pdf_page_at_size(pdfium, path, page_index, 120, 160)
}

fn render_pdf_page_at_size(
    pdfium: &Pdfium,
    path: &Path,
    page_index: usize,
    target_width: i32,
    maximum_height: i32,
) -> Result<image::DynamicImage, String> {
    let document = pdfium
        .load_pdf_from_file(path, None)
        .map_err(|error| error.to_string())?;
    let page = document
        .pages()
        .get(page_index as _)
        .map_err(|error| error.to_string())?;
    let config = PdfRenderConfig::new()
        .set_target_width(target_width)
        .set_maximum_height(maximum_height);
    page.render_with_config(&config)
        .and_then(|bitmap| bitmap.as_image())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imperial_quantity_display_converts_metric_core_values() {
        let (linear, linear_unit) =
            display_quantity(TakeoffKind::Linear, 10.0, UnitSystem::Imperial);
        assert!((linear - 32.80839895).abs() < 1e-6);
        assert_eq!(linear_unit, "ft");

        let (area, area_unit) = display_quantity(TakeoffKind::Area, 10.0, UnitSystem::Imperial);
        assert!((area - 107.63910417).abs() < 1e-6);
        assert_eq!(area_unit, "ft²");

        let (volume, volume_unit) =
            display_quantity(TakeoffKind::Volume, 1.0, UnitSystem::Imperial);
        assert!((volume - 1.30795062).abs() < 1e-8);
        assert_eq!(volume_unit, "yd³");
    }

    #[test]
    fn calibration_distance_units_round_trip_between_metric_and_imperial() {
        let meters = UnitSystem::Imperial.distance_to_meters(32.80839895);
        assert!((meters - 10.0).abs() < 1e-8);
        let feet = UnitSystem::Imperial.distance_from_meters(meters);
        assert!((feet - 32.80839895).abs() < 1e-8);
        assert_eq!(UnitSystem::Imperial.distance_label(), "ft");
        assert_eq!(UnitSystem::Metric.distance_label(), "m");
    }

    #[test]
    fn polygon_hit_test_includes_the_closing_edge() {
        let polygon = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
            ],
        };
        assert!(measurement_distance_pixels(&polygon, Point2D::new(50.0, 50.0)) < 1e-9);
        assert!(measurement_distance_pixels(&polygon, Point2D::new(100.0, 50.0)) < 1e-9);
    }

    #[test]
    fn open_linear_path_hit_test_uses_each_segment() {
        let path = MeasurementGeometry::Polyline {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(50.0, 0.0),
                Point2D::new(50.0, 50.0),
            ],
        };
        assert!(measurement_distance_pixels(&path, Point2D::new(50.0, 25.0)) < 1e-9);
    }
}
