use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use pdfium_render::prelude::*;
use plancrawler_core::{
    load_project, save_project, Drawing, Measurement, MeasurementGeometry, PageScale,
    Point2D, Project, TakeoffItem, TakeoffKind,
};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Select,
    Calibrate,
    Length,
    Area,
    Count,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewItemKind {
    Linear,
    Area,
    Count,
}

impl NewItemKind {
    fn takeoff_kind(self) -> TakeoffKind {
        match self {
            Self::Linear => TakeoffKind::Linear,
            Self::Area => TakeoffKind::Area,
            Self::Count => TakeoffKind::Count,
        }
    }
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
    mode: ToolMode,
    pending_points: Vec<Point2D>,
    calibration_distance_m: String,
    new_item_name: String,
    new_item_kind: NewItemKind,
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
            mode: ToolMode::Select,
            pending_points: Vec::new(),
            calibration_distance_m: "10.0".to_owned(),
            new_item_name: "Concrete".to_owned(),
            new_item_kind: NewItemKind::Area,
            status: String::new(),
            pdfium,
            page_texture: None,
        };
        app.add_initial_items();
        if app.pdfium.is_none() {
            app.status = "PDFium was not found. Install the PDFium runtime to import and view PDFs."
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
        self.pending_points.clear();
        self.page_texture = None;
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
                self.page_texture = None;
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
        self.status = format!("Imported PDF with {page_count} page(s). Calibrate the active page.");
    }

    fn active_drawing(&self) -> Option<&Drawing> {
        let id = self.active_drawing_id?;
        self.project.drawings.iter().find(|drawing| drawing.id == id)
    }

    fn active_item_kind(&self) -> Option<TakeoffKind> {
        let id = self.active_item_id?;
        self.project
            .takeoff_items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.kind)
    }

    fn set_mode(&mut self, mode: ToolMode) {
        self.mode = mode;
        self.pending_points.clear();
    }

    fn add_item(&mut self) {
        let name = self.new_item_name.trim();
        if name.is_empty() {
            self.status = "Enter a name for the takeoff item.".to_owned();
            return;
        }
        let item = TakeoffItem::new(name, self.new_item_kind.takeoff_kind());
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
        self.project.add_measurement(Measurement::new(
            drawing_id,
            self.active_page,
            item_id,
            geometry,
        ));
        self.status = "Measurement added.".to_owned();
    }

    fn finish_area(&mut self) {
        if self.pending_points.len() < 3 {
            self.status = "An area requires at least three vertices.".to_owned();
            return;
        }
        if self.active_item_kind() != Some(TakeoffKind::Area) {
            self.status = "Select an Area takeoff item before drawing a polygon.".to_owned();
            return;
        }
        let points = std::mem::take(&mut self.pending_points);
        self.add_measurement(MeasurementGeometry::Polygon { points });
    }

    fn handle_page_click(&mut self, point: Point2D) {
        match self.mode {
            ToolMode::Select => {}
            ToolMode::Calibrate => {
                if self.pending_points.is_empty() {
                    self.pending_points.push(point);
                    self.status = "Calibration: click the second end of the known distance."
                        .to_owned();
                    return;
                }

                let start = self.pending_points[0];
                self.pending_points.clear();
                let reference_pixels = start.distance_to(point);
                let real_distance_m = match self.calibration_distance_m.trim().parse::<f64>() {
                    Ok(value) if value.is_finite() && value > 0.0 => value,
                    _ => {
                        self.status = "Enter a positive calibration distance in meters.".to_owned();
                        return;
                    }
                };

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
                    "Page calibrated: {:.4} m per rendered pixel.",
                    scale.meters_per_pixel()
                );
            }
            ToolMode::Length => {
                if self.active_item_kind() != Some(TakeoffKind::Linear) {
                    self.status = "Select a Linear takeoff item before measuring a length.".to_owned();
                    return;
                }
                if self.pending_points.is_empty() {
                    self.pending_points.push(point);
                    self.status = "Length: click the end point.".to_owned();
                } else {
                    let start = self.pending_points[0];
                    self.pending_points.clear();
                    self.add_measurement(MeasurementGeometry::Line { start, end: point });
                }
            }
            ToolMode::Area => {
                if self.active_item_kind() != Some(TakeoffKind::Area) {
                    self.status = "Select an Area takeoff item before drawing a polygon.".to_owned();
                    return;
                }
                self.pending_points.push(point);
                self.status = format!(
                    "Area: {} point(s) placed. Choose Finish area when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Count => {
                if self.active_item_kind() != Some(TakeoffKind::Count) {
                    self.status = "Select a Count takeoff item before placing count markers.".to_owned();
                    return;
                }
                self.add_measurement(MeasurementGeometry::Count { position: point });
            }
        }
    }

    fn ensure_page_texture(&mut self, ctx: &egui::Context) {
        let Some(drawing) = self.active_drawing() else {
            self.page_texture = None;
            return;
        };
        let key = format!("{}:{}:{}", drawing.id, self.active_page, drawing.source_path);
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
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let texture = ctx.load_texture(
                    format!("page-{key}"),
                    color_image,
                    TextureOptions::LINEAR,
                );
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

    fn show_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("New").clicked() {
                    self.new_project();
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
                ui.separator();
                ui.label(&self.project.name);
                ui.separator();
                ui.label(&self.status);
            });
        });
    }

    fn show_drawings_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("drawings_panel")
            .default_width(235.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("Drawings");
                ui.separator();

                let drawings: Vec<(Uuid, String, usize)> = self
                    .project
                    .drawings
                    .iter()
                    .map(|drawing| {
                        (drawing.id, drawing.title.clone(), drawing.page_count)
                    })
                    .collect();

                for (drawing_id, title, page_count) in drawings {
                    let selected = self.active_drawing_id == Some(drawing_id);
                    if ui.selectable_label(selected, title).clicked() {
                        self.active_drawing_id = Some(drawing_id);
                        self.active_page = 0;
                        self.page_texture = None;
                        self.pending_points.clear();
                    }
                    if selected {
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(self.active_page > 0, egui::Button::new("◀"))
                                .clicked()
                            {
                                self.active_page -= 1;
                                self.page_texture = None;
                                self.pending_points.clear();
                            }
                            ui.label(format!("Page {} of {}", self.active_page + 1, page_count));
                            if ui
                                .add_enabled(
                                    self.active_page + 1 < page_count,
                                    egui::Button::new("▶"),
                                )
                                .clicked()
                            {
                                self.active_page += 1;
                                self.page_texture = None;
                                self.pending_points.clear();
                            }
                        });
                    }
                }

                if self.project.drawings.is_empty() {
                    ui.label("Import a PDF to add the first drawing.");
                }
            });
    }

    fn show_takeoff_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("takeoff_panel")
            .default_width(275.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.heading("Takeoff items");
                ui.separator();

                let schedule = self.project.schedule();
                for row in schedule {
                    let selected = self.active_item_id == Some(row.item_id);
                    ui.group(|ui| {
                        if ui.selectable_label(selected, &row.name).clicked() {
                            self.active_item_id = Some(row.item_id);
                        }
                        ui.label(format!(
                            "{:.2} {}  (+waste: {:.2} {})",
                            row.quantity,
                            row.unit,
                            row.waste_adjusted_quantity,
                            row.unit
                        ));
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
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.new_item_kind,
                            NewItemKind::Linear,
                            "Linear",
                        );
                        ui.selectable_value(
                            &mut self.new_item_kind,
                            NewItemKind::Area,
                            "Area",
                        );
                        ui.selectable_value(
                            &mut self.new_item_kind,
                            NewItemKind::Count,
                            "Count",
                        );
                    });
                if ui.button("Add takeoff item").clicked() {
                    self.add_item();
                }

                if let Some(item_id) = self.active_item_id {
                    if let Some(item) = self
                        .project
                        .takeoff_items
                        .iter_mut()
                        .find(|item| item.id == item_id)
                    {
                        ui.separator();
                        ui.label(format!("Selected: {}", item.name));
                        let changed = ui
                            .add(
                                egui::Slider::new(&mut item.waste_percent, 0.0..=100.0)
                                    .text("Waste %"),
                            )
                            .changed();
                        if changed {
                            self.project.touch();
                        }
                    }
                }
            });
    }

    fn show_canvas(&mut self, ctx: &egui::Context) {
        self.ensure_page_texture(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.mode, ToolMode::Select, "Select");
                ui.selectable_value(&mut self.mode, ToolMode::Calibrate, "Calibrate");
                ui.selectable_value(&mut self.mode, ToolMode::Length, "Length");
                ui.selectable_value(&mut self.mode, ToolMode::Area, "Area");
                ui.selectable_value(&mut self.mode, ToolMode::Count, "Count");
                if ui.button("Finish area").clicked() {
                    self.finish_area();
                }
                if ui.button("Undo point").clicked() && !self.pending_points.is_empty() {
                    self.pending_points.pop();
                }
                if self.mode == ToolMode::Calibrate {
                    ui.separator();
                    ui.label("Known distance (m):");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.calibration_distance_m)
                            .desired_width(70.0),
                    );
                }
            });
            ui.separator();

            if let Some(cache) = self.page_texture.as_ref() {
                let source_size = cache.source_size;
                let texture_id = cache.texture.id();
                let available = ui.available_size();
                let source_width = source_size[0].max(1) as f32;
                let source_height = source_size[1].max(1) as f32;
                let fit = (available.x / source_width)
                    .min(available.y / source_height)
                    .min(1.0)
                    .max(0.05);
                let display_size =
                    Vec2::new(source_width * fit, source_height * fit);
                let (rect, response) =
                    ui.allocate_exact_size(display_size, Sense::click());
                ui.painter().image(
                    texture_id,
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );

                if response.clicked() {
                    if let Some(position) = response.interact_pointer_pos() {
                        let point = Point2D::new(
                            ((position.x - rect.left()) / rect.width() * source_width) as f64,
                            ((position.y - rect.top()) / rect.height() * source_height) as f64,
                        );
                        self.handle_page_click(point);
                    }
                }

                self.paint_measurements(ui.painter(), rect, source_size);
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
            let color = Color32::from_rgb(item.color[0], item.color[1], item.color[2]);
            let stroke = Stroke::new(2.5, color);

            match &measurement.geometry {
                MeasurementGeometry::Line { start, end } => {
                    painter.line_segment([to_screen(*start), to_screen(*end)], stroke);
                }
                MeasurementGeometry::Polyline { points } => {
                    let screen_points: Vec<Pos2> =
                        points.iter().copied().map(to_screen).collect();
                    if screen_points.len() >= 2 {
                        painter.add(egui::Shape::line(screen_points, stroke));
                    }
                }
                MeasurementGeometry::Polygon { points } => {
                    let screen_points: Vec<Pos2> =
                        points.iter().copied().map(to_screen).collect();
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
                painter.add(egui::Shape::line(
                    points,
                    Stroke::new(1.5, Color32::YELLOW),
                ));
            }
        }
    }
}

impl eframe::App for PlanCrawlerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.show_top_bar(ctx);
        self.show_drawings_panel(ctx);
        self.show_takeoff_panel(ctx);
        self.show_canvas(ctx);
    }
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
    let document = pdfium
        .load_pdf_from_file(path, None)
        .map_err(|error| error.to_string())?;
    let page = document
        .pages()
        .get(page_index as _)
        .map_err(|error| error.to_string())?;
    let config = PdfRenderConfig::new()
        .set_target_width(1600)
        .set_maximum_height(2200);
    page.render_with_config(&config)
        .and_then(|bitmap| bitmap.as_image())
        .map_err(|error| error.to_string())
}
