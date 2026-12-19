use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2};
use pdfium_render::prelude::*;
use plancrawler_core::{
    AssemblyComponent, AssemblyFormula, AssemblyParameter, Drawing, LineType, MarkupBounds,
    Measurement, MeasurementGeometry, ObjectStyle, PageMarkup, PageMarkupGeometry, PageScale,
    Point2D, Project, RecoverySettings, RecoverySnapshot, TakeoffAssembly, TakeoffItem,
    TakeoffKind, export_project_bundle, import_project_bundle, list_recovery_snapshots,
    load_project, load_recovery_settings, load_recovery_snapshot, remove_recovery_snapshot,
    save_project, save_recovery_settings, save_recovery_snapshot,
};
use uuid::Uuid;
use crate::xlsx_export::export_estimate_workbook;

use crate::{
    panel_ui::{dock_button, float_button, redock_tab, reorder_tab, tab_button},
    pdf_snap::{SnapKind, SnapMatch, SnapSettings, VectorSnapIndex},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToolMode {
    Select,
    Calibrate,
    Length,
    Area,
    Perimeter,
    Count,
    Dimension,
    Pen,
    RevisionCloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ShortcutAction {
    NewProject,
    OpenProject,
    SaveProject,
    Undo,
    Redo,
    RedoAlternate,
    Delete,
    Copy,
    Cut,
    Paste,
    EscapeToSelect,
    PreviousPage,
    NextPage,
    FitPage,
    SelectTool,
    CalibrateTool,
    LinearTool,
    AreaTool,
    PerimeterTool,
    CountTool,
    PenTool,
    RevisionCloudTool,
    FinishOrStart,
    ArcPoint,
    DimensionTool,
}

impl ShortcutAction {
    const ALL: [Self; 25] = [
        Self::NewProject,
        Self::OpenProject,
        Self::SaveProject,
        Self::Undo,
        Self::Redo,
        Self::RedoAlternate,
        Self::Delete,
        Self::Copy,
        Self::Cut,
        Self::Paste,
        Self::EscapeToSelect,
        Self::PreviousPage,
        Self::NextPage,
        Self::FitPage,
        Self::SelectTool,
        Self::CalibrateTool,
        Self::LinearTool,
        Self::AreaTool,
        Self::PerimeterTool,
        Self::CountTool,
        Self::PenTool,
        Self::RevisionCloudTool,
        Self::FinishOrStart,
        Self::ArcPoint,
        Self::DimensionTool,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::NewProject => "new_project",
            Self::OpenProject => "open_project",
            Self::SaveProject => "save_project",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::RedoAlternate => "redo_alternate",
            Self::Delete => "delete",
            Self::Copy => "copy",
            Self::Cut => "cut",
            Self::Paste => "paste",
            Self::EscapeToSelect => "escape_to_select",
            Self::PreviousPage => "previous_page",
            Self::NextPage => "next_page",
            Self::FitPage => "fit_page",
            Self::SelectTool => "select_tool",
            Self::CalibrateTool => "calibrate_tool",
            Self::LinearTool => "linear_tool",
            Self::AreaTool => "area_tool",
            Self::PerimeterTool => "perimeter_tool",
            Self::CountTool => "count_tool",
            Self::PenTool => "pen_tool",
            Self::RevisionCloudTool => "revision_cloud_tool",
            Self::FinishOrStart => "finish_or_start",
            Self::ArcPoint => "arc_point",
            Self::DimensionTool => "dimension_tool",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.id() == id)
    }

    fn label(self) -> &'static str {
        match self {
            Self::NewProject => "New Project",
            Self::OpenProject => "Open Project",
            Self::SaveProject => "Save Project",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::RedoAlternate => "Redo (alternate)",
            Self::Delete => "Delete Selection",
            Self::Copy => "Copy",
            Self::Cut => "Cut",
            Self::Paste => "Paste",
            Self::EscapeToSelect => "Cancel / activate Pan-Selection tool",
            Self::PreviousPage => "Previous PDF Page",
            Self::NextPage => "Next PDF Page",
            Self::FitPage => "Fit Page",
            Self::SelectTool => "Pan / Selection tool",
            Self::CalibrateTool => "Calibrate tool",
            Self::LinearTool => "Linear takeoff tool",
            Self::AreaTool => "Area / Volume takeoff tool (when idle)",
            Self::PerimeterTool => "Perimeter takeoff tool",
            Self::CountTool => "Count takeoff tool",
            Self::PenTool => "Pen markup tool",
            Self::RevisionCloudTool => "Revision cloud tool",
            Self::FinishOrStart => "Finish / start drawing (W behavior)",
            Self::ArcPoint => "Insert arc midpoint (while drawing)",
            Self::DimensionTool => "Dimension annotation tool",
        }
    }

    fn default_binding(self) -> Option<KeyBinding> {
        let (key, command, shift, alt) = match self {
            Self::NewProject => ("N", true, false, false),
            Self::OpenProject => ("O", true, false, false),
            Self::SaveProject => ("S", true, false, false),
            Self::Undo => ("Z", true, false, false),
            Self::Redo => ("Y", true, false, false),
            Self::RedoAlternate => ("Z", true, true, false),
            Self::Delete => ("Delete", false, false, false),
            Self::Copy => ("C", true, false, false),
            Self::Cut => ("X", true, false, false),
            Self::Paste => ("V", true, false, false),
            Self::EscapeToSelect => ("Escape", false, false, false),
            Self::PreviousPage => ("PageUp", false, false, false),
            Self::NextPage => ("PageDown", false, false, false),
            Self::FitPage => ("F", false, false, false),
            Self::SelectTool => ("V", false, false, false),
            Self::CalibrateTool => ("K", false, false, false),
            Self::LinearTool => ("L", false, false, false),
            Self::AreaTool => ("A", false, false, false),
            Self::PerimeterTool => ("P", false, false, false),
            Self::CountTool => ("T", false, false, false),
            Self::PenTool => ("B", false, false, false),
            Self::RevisionCloudTool => ("R", false, false, false),
            Self::FinishOrStart => ("W", false, false, false),
            Self::ArcPoint => ("A", false, false, false),
            Self::DimensionTool => return None,
        };
        Some(KeyBinding::new(key, command, shift, alt))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyBinding {
    /// egui Key's Debug name, allowing all egui keyboard keys without a
    /// hand-maintained enum conversion table in the settings file.
    key: String,
    command: bool,
    shift: bool,
    alt: bool,
}

impl KeyBinding {
    fn new(key: &str, command: bool, shift: bool, alt: bool) -> Self {
        Self {
            key: key.to_owned(),
            command,
            shift,
            alt,
        }
    }

    fn from_event(event: &egui::Event) -> Option<Self> {
        match event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } => Some(Self {
                key: format!("{key:?}"),
                command: modifiers.command,
                shift: modifiers.shift,
                alt: modifiers.alt,
            }),
            _ => None,
        }
    }

    fn matches_event(&self, event: &egui::Event) -> bool {
        Self::from_event(event).is_some_and(|pressed| pressed == *self)
    }

    fn matches_input(&self, input: &egui::InputState) -> bool {
        input.events.iter().any(|event| self.matches_event(event))
    }

    fn label(&self) -> String {
        let mut pieces = Vec::new();
        if self.command {
            pieces.push("Ctrl/Cmd".to_owned());
        }
        if self.shift {
            pieces.push("Shift".to_owned());
        }
        if self.alt {
            pieces.push("Alt".to_owned());
        }
        pieces.push(self.key.clone());
        pieces.join("+")
    }
}

fn default_key_bindings() -> HashMap<ShortcutAction, Option<KeyBinding>> {
    ShortcutAction::ALL
        .into_iter()
        .map(|action| (action, action.default_binding()))
        .collect()
}

fn contextual_shortcut_pair(left: ShortcutAction, right: ShortcutAction) -> bool {
    matches!(
        (left, right),
        (ShortcutAction::AreaTool, ShortcutAction::ArcPoint)
            | (ShortcutAction::ArcPoint, ShortcutAction::AreaTool)
    )
}

fn shortcut_binding_conflict(
    action: ShortcutAction,
    binding: &KeyBinding,
    bindings: &HashMap<ShortcutAction, Option<KeyBinding>>,
) -> Option<ShortcutAction> {
    ShortcutAction::ALL.into_iter().find(|other| {
        *other != action
            && !contextual_shortcut_pair(action, *other)
            && bindings.get(other).and_then(Option::as_ref) == Some(binding)
    })
}

fn key_bindings_path(recovery_directory: &Path) -> PathBuf {
    recovery_directory
        .parent()
        .unwrap_or(recovery_directory)
        .join("keyboard-shortcuts.tsv")
}

fn load_key_bindings(path: &Path) -> std::io::Result<HashMap<ShortcutAction, Option<KeyBinding>>> {
    let mut bindings = default_key_bindings();
    let contents = match std::fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(bindings),
        Err(error) => return Err(error),
    };

    for line in contents
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 5 {
            continue;
        }
        let Some(action) = ShortcutAction::from_id(fields[0]) else {
            continue;
        };
        let (Ok(command), Ok(shift), Ok(alt)) = (
            fields[2].parse::<bool>(),
            fields[3].parse::<bool>(),
            fields[4].parse::<bool>(),
        ) else {
            continue;
        };
        let binding = if fields[1].is_empty() {
            None
        } else {
            Some(KeyBinding::new(fields[1], command, shift, alt))
        };
        bindings.insert(action, binding);
    }
    Ok(bindings)
}

fn save_key_bindings(
    bindings: &HashMap<ShortcutAction, Option<KeyBinding>>,
    path: &Path,
) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut contents = String::from("# PlanCrawler keyboard shortcuts v1\n");
    for action in ShortcutAction::ALL {
        let binding = bindings.get(&action).and_then(Option::as_ref);
        let (key, command, shift, alt) = binding
            .map(|binding| {
                (
                    binding.key.as_str(),
                    binding.command,
                    binding.shift,
                    binding.alt,
                )
            })
            .unwrap_or(("", false, false, false));
        contents.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            action.id(),
            key,
            command,
            shift,
            alt
        ));
    }

    let temporary_path = path.with_extension("tmp");
    std::fs::write(&temporary_path, contents)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    if let Err(error) = std::fs::rename(&temporary_path, path) {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(error);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WShortcutAction {
    FinishLength,
    FinishArea,
    FinishPerimeter,
    FinishPenMarkup,
    FinishRevisionCloud,
    AwaitCalibrationEndpoint,
    AwaitDimensionPlacement,
    StartSelectedTakeoff,
}

fn drawing_tool_for_takeoff_kind(kind: TakeoffKind) -> ToolMode {
    match kind {
        TakeoffKind::Linear => ToolMode::Length,
        TakeoffKind::Area | TakeoffKind::Volume => ToolMode::Area,
        TakeoffKind::Count => ToolMode::Count,
    }
}

fn takeoff_kind_for_tool(mode: ToolMode) -> Option<TakeoffKind> {
    match mode {
        ToolMode::Length | ToolMode::Perimeter => Some(TakeoffKind::Linear),
        ToolMode::Area => Some(TakeoffKind::Area),
        ToolMode::Count => Some(TakeoffKind::Count),
        ToolMode::Select
        | ToolMode::Calibrate
        | ToolMode::Dimension
        | ToolMode::Pen
        | ToolMode::RevisionCloud => None,
    }
}

fn takeoff_kind_matches_tool(mode: ToolMode, kind: TakeoffKind) -> bool {
    match mode {
        ToolMode::Length | ToolMode::Perimeter => kind == TakeoffKind::Linear,
        ToolMode::Area => matches!(kind, TakeoffKind::Area | TakeoffKind::Volume),
        ToolMode::Count => kind == TakeoffKind::Count,
        ToolMode::Select
        | ToolMode::Calibrate
        | ToolMode::Dimension
        | ToolMode::Pen
        | ToolMode::RevisionCloud => true,
    }
}

fn next_automatic_takeoff_name(project: &Project, kind: TakeoffKind) -> String {
    let base = match kind {
        TakeoffKind::Linear => "Linear takeoff",
        TakeoffKind::Area => "Area takeoff",
        TakeoffKind::Count => "Count takeoff",
        TakeoffKind::Volume => "Volume takeoff",
    };
    if !project
        .takeoff_items
        .iter()
        .any(|item| item.name.eq_ignore_ascii_case(base))
    {
        return base.to_owned();
    }
    let mut suffix = 2_u32;
    loop {
        let candidate = format!("{base} {suffix}");
        if !project
            .takeoff_items
            .iter()
            .any(|item| item.name.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
        suffix += 1;
    }
}

fn dimension_offset(start: Point2D, end: Point2D, position: Point2D) -> Option<Point2D> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = dx.hypot(dy);
    if !length.is_finite() || length <= f64::EPSILON {
        return None;
    }
    let normal_x = -dy / length;
    let normal_y = dx / length;
    let midpoint_x = (start.x + end.x) * 0.5;
    let midpoint_y = (start.y + end.y) * 0.5;
    let distance = (position.x - midpoint_x) * normal_x + (position.y - midpoint_y) * normal_y;
    if !distance.is_finite() || distance.abs() <= 1.0e-6 {
        return None;
    }
    Some(Point2D::new(normal_x * distance, normal_y * distance))
}

fn dimension_handles(start: Point2D, end: Point2D, offset: Point2D) -> [Point2D; 3] {
    [
        start,
        end,
        Point2D::new(
            (start.x + end.x) * 0.5 + offset.x,
            (start.y + end.y) * 0.5 + offset.y,
        ),
    ]
}

fn w_shortcut_action(
    mode: ToolMode,
    has_pending_points: bool,
    markup_drag_active: bool,
) -> WShortcutAction {
    match mode {
        ToolMode::Length if has_pending_points => WShortcutAction::FinishLength,
        ToolMode::Area if has_pending_points => WShortcutAction::FinishArea,
        ToolMode::Perimeter if has_pending_points => WShortcutAction::FinishPerimeter,
        ToolMode::Pen if has_pending_points || markup_drag_active => {
            WShortcutAction::FinishPenMarkup
        }
        ToolMode::RevisionCloud if has_pending_points => WShortcutAction::FinishRevisionCloud,
        ToolMode::Calibrate if has_pending_points => WShortcutAction::AwaitCalibrationEndpoint,
        ToolMode::Dimension if has_pending_points => WShortcutAction::AwaitDimensionPlacement,
        _ => WShortcutAction::StartSelectedTakeoff,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ScalePreset {
    #[default]
    Custom,
    Engineering5,
    Engineering10,
    Engineering20,
    Engineering30,
    Engineering40,
    Engineering50,
    Engineering60,
    Engineering100,
    Engineering200,
    ArchitecturalSixteenth,
    ArchitecturalEighth,
    ArchitecturalThreeSixteenths,
    ArchitecturalQuarter,
    ArchitecturalThreeEighths,
    ArchitecturalHalf,
    ArchitecturalThreeQuarters,
    ArchitecturalOne,
    ArchitecturalOneAndHalf,
    ArchitecturalThree,
}
impl ScalePreset {
    fn label(self) -> &'static str {
        match self {
            Self::Custom => "Custom",
            Self::Engineering5 => "Engineering 1\" = 5'",
            Self::Engineering10 => "Engineering 1\" = 10'",
            Self::Engineering20 => "Engineering 1\" = 20'",
            Self::Engineering30 => "Engineering 1\" = 30'",
            Self::Engineering40 => "Engineering 1\" = 40'",
            Self::Engineering50 => "Engineering 1\" = 50'",
            Self::Engineering60 => "Engineering 1\" = 60'",
            Self::Engineering100 => "Engineering 1\" = 100'",
            Self::Engineering200 => "Engineering 1\" = 200'",
            Self::ArchitecturalSixteenth => "Architectural 1/16\" = 1'",
            Self::ArchitecturalEighth => "Architectural 1/8\" = 1'",
            Self::ArchitecturalThreeSixteenths => "Architectural 3/16\" = 1'",
            Self::ArchitecturalQuarter => "Architectural 1/4\" = 1'",
            Self::ArchitecturalThreeEighths => "Architectural 3/8\" = 1'",
            Self::ArchitecturalHalf => "Architectural 1/2\" = 1'",
            Self::ArchitecturalThreeQuarters => "Architectural 3/4\" = 1'",
            Self::ArchitecturalOne => "Architectural 1\" = 1'",
            Self::ArchitecturalOneAndHalf => "Architectural 1 1/2\" = 1'",
            Self::ArchitecturalThree => "Architectural 3\" = 1'",
        }
    }
    fn feet_per_paper_inch(self) -> Option<f64> {
        match self {
            Self::Custom => None,
            Self::Engineering5 => Some(5.0),
            Self::Engineering10 => Some(10.0),
            Self::Engineering20 => Some(20.0),
            Self::Engineering30 => Some(30.0),
            Self::Engineering40 => Some(40.0),
            Self::Engineering50 => Some(50.0),
            Self::Engineering60 => Some(60.0),
            Self::Engineering100 => Some(100.0),
            Self::Engineering200 => Some(200.0),
            Self::ArchitecturalSixteenth => Some(16.0),
            Self::ArchitecturalEighth => Some(8.0),
            Self::ArchitecturalThreeSixteenths => Some(16.0 / 3.0),
            Self::ArchitecturalQuarter => Some(4.0),
            Self::ArchitecturalThreeEighths => Some(8.0 / 3.0),
            Self::ArchitecturalHalf => Some(2.0),
            Self::ArchitecturalThreeQuarters => Some(4.0 / 3.0),
            Self::ArchitecturalOne => Some(1.0),
            Self::ArchitecturalOneAndHalf => Some(2.0 / 3.0),
            Self::ArchitecturalThree => Some(1.0 / 3.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkupColor {
    Red,
    Blue,
    Green,
    Orange,
    Purple,
    Black,
}
impl MarkupColor {
    fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Orange => "Orange",
            Self::Purple => "Purple",
            Self::Black => "Black",
        }
    }
    fn rgb(self) -> [u8; 3] {
        match self {
            Self::Red => [220, 45, 45],
            Self::Blue => [35, 105, 220],
            Self::Green => [25, 155, 80],
            Self::Orange => [235, 125, 30],
            Self::Purple => [155, 75, 190],
            Self::Black => [25, 25, 25],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum RightDockTab {
    TakeoffItems,
    Properties,
}

impl RightDockTab {
    fn title(self) -> &'static str {
        match self {
            Self::TakeoffItems => "Takeoff Items",
            Self::Properties => "Properties",
        }
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    fn visuals(self) -> egui::Visuals {
        match self {
            Self::Dark => egui::Visuals::dark(),
            Self::Light => egui::Visuals::light(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum CursorType {
    #[default]
    Arrow,
    Crosshair,
    Hand,
    Move,
    Text,
}

impl CursorType {
    fn label(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Crosshair => "Crosshair",
            Self::Hand => "Hand",
            Self::Move => "Move",
            Self::Text => "Text",
        }
    }

    fn icon(self) -> egui::CursorIcon {
        match self {
            Self::Arrow => egui::CursorIcon::Default,
            Self::Crosshair => egui::CursorIcon::Crosshair,
            Self::Hand => egui::CursorIcon::PointingHand,
            Self::Move => egui::CursorIcon::Move,
            Self::Text => egui::CursorIcon::Text,
        }
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectedElement {
    Measurement(Uuid),
    Markup(Uuid),
}

#[derive(Clone)]
enum ElementClipboard {
    Measurement(Measurement),
    Markup(PageMarkup),
}

#[derive(Clone)]
enum DragState {
    Pan,
    Measurement {
        id: Uuid,
        vertex_index: Option<usize>,
        before: Measurement,
        last_point: Point2D,
    },
    Markup {
        id: Uuid,
        vertex_index: Option<usize>,
        before: PageMarkup,
        last_point: Point2D,
    },
}

#[derive(Clone)]
enum ProjectHistory {
    MeasurementAdded(Measurement),
    MeasurementRemoved(Measurement),
    MeasurementEdited {
        before: Measurement,
        after: Measurement,
    },
    MarkupAdded(PageMarkup),
    MarkupRemoved(PageMarkup),
    MarkupEdited {
        before: PageMarkup,
        after: PageMarkup,
    },
}

struct TextureCache {
    key: String,
    /// The worker owns the parsed vector scene and a bounded LRU of rendered
    /// vector tiles. The UI owns only the visible GPU texture subset.
    render_tx: Sender<VectorTileRequest>,
    render_rx: Receiver<VectorTileResult>,
    snap_rx: Receiver<Arc<VectorSnapIndex>>,
    snap_index: Option<Arc<VectorSnapIndex>>,
    tile_textures: HashMap<VectorTileKey, TextureHandle>,
    tile_lru: VecDeque<VectorTileKey>,
    requested_tiles: HashSet<VectorTileKey>,
    last_visible_tiles: Vec<VectorTileKey>,
    /// Last fully available visible tile set, kept as a scaled preview while
    /// the next zoom/pan region is being rasterized.
    fallback_tiles: Vec<VectorTileKey>,
    logical_size: [usize; 2],
    svg_width: f32,
    svg_height: f32,
    /// View transform used by the cached tile set, for a correctly aligned page preview.
    last_view_zoom: f32,
    last_view_offset: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct VectorTileKey {
    scale_bucket: i16,
    x: i32,
    y: i32,
}

struct VectorTileRequest {
    /// The complete set of tiles currently wanted by the viewport.
    /// A newer request replaces queued work from older views.
    tiles: Vec<VectorTileKey>,
}

struct VectorTileResult {
    key: VectorTileKey,
    pixels: Arc<Vec<u8>>,
}

const VECTOR_TILE_SIZE: u32 = 512;
const VECTOR_TILE_GUTTER: u32 = 1;
const VECTOR_TILE_PIXELS: u32 = VECTOR_TILE_SIZE + VECTOR_TILE_GUTTER * 2;
const VECTOR_WORKER_CACHE_BYTES: usize = 16 * 1024 * 1024;
const VECTOR_GPU_TILE_LIMIT: usize = 12;
const MAX_CACHED_PAGE_TEXTURES: usize = 2;

/// Use quarter-octave render buckets instead of eighth-octave buckets. This
/// avoids rerendering on every small wheel movement while limiting temporary
/// texture resampling to roughly a 9% scale deviation at bucket boundaries.
fn vector_tile_scale_bucket(scale: f32) -> i16 {
    (scale.log2() * 4.0).round().clamp(-32.0, 16.0) as i16 * 2
}

/// Replace queued work with one complete, deduplicated viewport request.
fn replace_pending_tile_request(pending: &mut VecDeque<VectorTileKey>, tiles: Vec<VectorTileKey>) {
    pending.clear();
    let mut seen = HashSet::with_capacity(tiles.len());
    for key in tiles {
        if seen.insert(key) {
            pending.push_back(key);
        }
    }
}

/// Render tiles nearest the center of the visible page region first.
fn prioritize_tiles_near_center(
    tiles: &mut [VectorTileKey],
    center_tile_x: f32,
    center_tile_y: f32,
) {
    let distance_squared = |key: &VectorTileKey| {
        let dx = key.x as f32 + 0.5 - center_tile_x;
        let dy = key.y as f32 + 0.5 - center_tile_y;
        dx.mul_add(dx, dy * dy)
    };
    tiles.sort_by(|left, right| distance_squared(left).total_cmp(&distance_squared(right)));
}

fn same_tile_set(left: &[VectorTileKey], right: &[VectorTileKey]) -> bool {
    left.len() == right.len() && left.iter().all(|key| right.contains(key))
}

/// Paint the last available vector tiles for a page into its page-space rect.
/// Missing tiles are skipped; callers can use an older page as a temporary
/// backdrop until the incoming page has a complete visible tile set.
fn paint_cached_vector_page(painter: &egui::Painter, cache: &TextureCache, image_rect: Rect) {
    let display_scale = image_rect.width() / cache.svg_width.max(1.0);
    for key in cache
        .fallback_tiles
        .iter()
        .chain(cache.last_visible_tiles.iter())
    {
        let Some(texture) = cache.tile_textures.get(key) else {
            continue;
        };
        let bucket_scale = 2.0_f32.powf(key.scale_bucket as f32 / 8.0);
        let tile_origin_x = key.x as f32 * VECTOR_TILE_SIZE as f32 / bucket_scale;
        let tile_origin_y = key.y as f32 * VECTOR_TILE_SIZE as f32 / bucket_scale;
        let gutter = VECTOR_TILE_GUTTER as f32 / bucket_scale;
        let tile_extent = VECTOR_TILE_PIXELS as f32 / bucket_scale;
        let tile_rect = Rect::from_min_size(
            image_rect.min
                + Vec2::new(
                    (tile_origin_x - gutter) * display_scale,
                    (tile_origin_y - gutter) * display_scale,
                ),
            Vec2::splat(tile_extent * display_scale),
        );
        painter.image(
            texture.id(),
            tile_rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

const VECTOR_SCENE_GRID_CELL_SIZE: f32 = 256.0;
const VECTOR_SCENE_MAX_CELLS_PER_ITEM: i64 = 64;
const VECTOR_SCENE_MAX_QUERY_CELLS: i64 = 4096;

#[derive(Clone, Copy, Debug)]
struct VectorSceneBounds {
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
}

impl VectorSceneBounds {
    fn from_rect(x: f32, y: f32, width: f32, height: f32) -> Option<Self> {
        let bounds = Self {
            min_x: x,
            min_y: y,
            max_x: x + width,
            max_y: y + height,
        };
        bounds.is_valid().then_some(bounds)
    }

    fn is_valid(self) -> bool {
        [self.min_x, self.min_y, self.max_x, self.max_y]
            .iter()
            .all(|value| value.is_finite())
            && self.min_x <= self.max_x
            && self.min_y <= self.max_y
    }

    fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    fn intersects(self, other: Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    fn cell_range(self) -> Option<(i32, i32, i32, i32)> {
        let min_x = (self.min_x / VECTOR_SCENE_GRID_CELL_SIZE).floor();
        let min_y = (self.min_y / VECTOR_SCENE_GRID_CELL_SIZE).floor();
        let max_x = (self.max_x / VECTOR_SCENE_GRID_CELL_SIZE).floor();
        let max_y = (self.max_y / VECTOR_SCENE_GRID_CELL_SIZE).floor();
        if ![min_x, min_y, max_x, max_y]
            .iter()
            .all(|value| value.is_finite())
            || min_x < i32::MIN as f32
            || min_y < i32::MIN as f32
            || max_x > i32::MAX as f32
            || max_y > i32::MAX as f32
        {
            return None;
        }
        Some((min_x as i32, min_y as i32, max_x as i32, max_y as i32))
    }
}

struct VectorSceneItem {
    /// Child indices from Tree::root(), identifying a renderable node without
    /// cloning the retained SVG tree or retaining raw pointers into it.
    child_path: Vec<usize>,
    /// Transform inherited from non-isolated ancestors. The node's own group
    /// transform remains with the node so resvg can apply it with its effects.
    parent_transform: resvg::tiny_skia::Transform,
    /// Conservative page-space bounds. None means it must never be culled.
    bounds: Option<VectorSceneBounds>,
}

#[derive(Default)]
struct VectorSceneIndex {
    /// Items remain in SVG paint order. Candidate IDs are sorted before drawing.
    items: Vec<VectorSceneItem>,
    cells: HashMap<(i32, i32), Vec<usize>>,
    overflow: Vec<usize>,
}

impl VectorSceneIndex {
    fn build(tree: &resvg::usvg::Tree) -> Self {
        let mut index = Self::default();
        let mut child_path = Vec::new();
        index.collect_group(
            tree.root(),
            resvg::tiny_skia::Transform::identity(),
            &mut child_path,
        );
        index
    }

    fn collect_group(
        &mut self,
        group: &resvg::usvg::Group,
        parent_transform: resvg::tiny_skia::Transform,
        child_path: &mut Vec<usize>,
    ) {
        for (child_index, node) in group.children().iter().enumerate() {
            child_path.push(child_index);
            match node {
                resvg::usvg::Node::Group(child_group) if !child_group.should_isolate() => {
                    // Ordinary groups only contribute a transform. Descend into
                    // their children so each path/image/text can be culled alone.
                    let child_transform = parent_transform.pre_concat(child_group.transform());
                    self.collect_group(child_group, child_transform, child_path);
                }
                _ => self.push_item(node, parent_transform, child_path),
            }
            child_path.pop();
        }
    }

    fn push_item(
        &mut self,
        node: &resvg::usvg::Node,
        parent_transform: resvg::tiny_skia::Transform,
        child_path: &[usize],
    ) {
        let layer_bounds = node.abs_layer_bounding_box().and_then(|bounds| {
            VectorSceneBounds::from_rect(bounds.x(), bounds.y(), bounds.width(), bounds.height())
        });
        let stroke_bounds = node.abs_stroke_bounding_box().and_then(|bounds| {
            VectorSceneBounds::from_rect(bounds.x(), bounds.y(), bounds.width(), bounds.height())
        });
        let bounds = match (layer_bounds, stroke_bounds) {
            (Some(layer), Some(stroke)) => Some(layer.union(stroke)),
            (Some(layer), None) => Some(layer),
            (None, Some(stroke)) => Some(stroke),
            (None, None) => None,
        };

        let item_id = self.items.len();
        self.items.push(VectorSceneItem {
            child_path: child_path.to_vec(),
            parent_transform,
            bounds,
        });

        let Some(bounds) = bounds else {
            // Unknown or degenerate bounds are included in every query. This
            // trades a little speed for avoiding false-negative visual culling.
            self.overflow.push(item_id);
            return;
        };
        let Some((min_x, min_y, max_x, max_y)) = bounds.cell_range() else {
            self.overflow.push(item_id);
            return;
        };
        let cell_count = (i64::from(max_x) - i64::from(min_x) + 1)
            .saturating_mul(i64::from(max_y) - i64::from(min_y) + 1);
        if cell_count <= 0 || cell_count > VECTOR_SCENE_MAX_CELLS_PER_ITEM {
            // Large fills/backgrounds are cheaper to check as a small global
            // overflow list than to duplicate across hundreds of grid cells.
            self.overflow.push(item_id);
            return;
        }

        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                self.cells
                    .entry((cell_x, cell_y))
                    .or_default()
                    .push(item_id);
            }
        }
    }

    fn query(&self, bounds: VectorSceneBounds) -> Vec<usize> {
        let mut candidates = self.overflow.clone();
        let Some((min_x, min_y, max_x, max_y)) = bounds.cell_range() else {
            return (0..self.items.len()).collect();
        };
        let cell_count = (i64::from(max_x) - i64::from(min_x) + 1)
            .saturating_mul(i64::from(max_y) - i64::from(min_y) + 1);
        if cell_count <= 0 || cell_count > VECTOR_SCENE_MAX_QUERY_CELLS {
            return self
                .items
                .iter()
                .enumerate()
                .filter_map(|(item_id, item)| {
                    item.bounds
                        .is_none_or(|item_bounds| item_bounds.intersects(bounds))
                        .then_some(item_id)
                })
                .collect();
        }

        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                if let Some(items) = self.cells.get(&(cell_x, cell_y)) {
                    candidates.extend(items.iter().copied());
                }
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        candidates.retain(|item_id| {
            self.items[*item_id]
                .bounds
                .is_none_or(|item_bounds| item_bounds.intersects(bounds))
        });
        candidates
    }

    fn resolve_node<'a>(
        &self,
        tree: &'a resvg::usvg::Tree,
        item: &VectorSceneItem,
    ) -> Option<&'a resvg::usvg::Node> {
        let mut parent = tree.root();
        let mut current = None;
        for (depth, child_index) in item.child_path.iter().copied().enumerate() {
            let node = parent.children().get(child_index)?;
            current = Some(node);
            if depth + 1 < item.child_path.len() {
                let resvg::usvg::Node::Group(group) = node else {
                    return None;
                };
                parent = group;
            }
        }
        current
    }

    #[cfg(test)]
    fn contains_node_id(&self, tree: &resvg::usvg::Tree, id: &str) -> bool {
        self.items.iter().any(|item| {
            self.resolve_node(tree, item)
                .is_some_and(|node| node.id() == id)
        })
    }
}

/// Rasterize only SVG nodes whose conservative page-space bounds intersect
/// this tile. Isolated groups remain intact so clipping, masks, filters,
/// opacity, blend modes, and internal paint order are preserved by resvg.
fn render_indexed_vector_tile(
    tree: &resvg::usvg::Tree,
    index: &VectorSceneIndex,
    key: VectorTileKey,
) -> Option<Arc<Vec<u8>>> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(VECTOR_TILE_PIXELS, VECTOR_TILE_PIXELS)?;
    let tile_scale = 2.0_f32.powf(key.scale_bucket as f32 / 8.0);
    let translate_x = -(key.x as f32 * VECTOR_TILE_SIZE as f32) + VECTOR_TILE_GUTTER as f32;
    let translate_y = -(key.y as f32 * VECTOR_TILE_SIZE as f32) + VECTOR_TILE_GUTTER as f32;
    let tile_transform = resvg::tiny_skia::Transform::from_scale(tile_scale, tile_scale)
        .post_translate(translate_x, translate_y);
    let gutter_in_page_units = VECTOR_TILE_GUTTER as f32 / tile_scale;
    let tile_span = VECTOR_TILE_SIZE as f32 / tile_scale;
    let tile_left = key.x as f32 * tile_span - gutter_in_page_units;
    let tile_top = key.y as f32 * tile_span - gutter_in_page_units;
    let tile_bounds = VectorSceneBounds {
        min_x: tile_left,
        min_y: tile_top,
        max_x: tile_left + tile_span + gutter_in_page_units * 2.0,
        max_y: tile_top + tile_span + gutter_in_page_units * 2.0,
    };

    for item_id in index.query(tile_bounds) {
        let item = &index.items[item_id];
        let Some(node) = index.resolve_node(tree, item) else {
            continue;
        };
        let Some(layer_bounds) = node.abs_layer_bounding_box() else {
            continue;
        };

        // resvg::render_node normalizes the node's absolute layer-bounds origin
        // internally. Add that origin here so the normalization cancels out,
        // leaving the same page-to-tile transform used by full-tree rendering.
        let transform = tile_transform
            .pre_concat(item.parent_transform)
            .pre_translate(layer_bounds.x(), layer_bounds.y());
        let _ = resvg::render_node(node, transform, &mut pixmap.as_mut());
    }

    Some(Arc::new(pixmap.data().to_vec()))
}

fn spawn_vector_render_worker(
    svg_tree: resvg::usvg::Tree,
    logical_scale: [f64; 2],
) -> (
    Sender<VectorTileRequest>,
    Receiver<VectorTileResult>,
    Receiver<Arc<VectorSnapIndex>>,
) {
    let (request_tx, request_rx) = mpsc::channel::<VectorTileRequest>();
    let (result_tx, result_rx) = mpsc::channel::<VectorTileResult>();
    let (snap_tx, snap_rx) = mpsc::channel::<Arc<VectorSnapIndex>>();
    let svg_tree = Arc::new(svg_tree);

    // The retained usvg tree is immutable and shareable. Build snapping geometry
    // on its own worker so the first visible PDF tiles are not delayed by it.
    let snap_tree = Arc::clone(&svg_tree);
    std::thread::Builder::new()
        .name("plancrawler-vector-snaps".to_owned())
        .spawn(move || {
            let index = Arc::new(VectorSnapIndex::build(&snap_tree, logical_scale));
            let _ = snap_tx.send(index);
        })
        .expect("could not start PDF vector snap-index worker");

    std::thread::Builder::new()
        .name("plancrawler-vector-tiles".to_owned())
        .spawn(move || {
            // Build the spatial index away from the UI thread. It traverses the
            // retained scene once; subsequent tile renders only visit candidates.
            let scene_index = VectorSceneIndex::build(&svg_tree);
            let mut tile_cache: HashMap<VectorTileKey, Arc<Vec<u8>>> = HashMap::new();
            let mut tile_lru = VecDeque::<VectorTileKey>::new();
            let mut cache_bytes = 0usize;

            while let Ok(first_request) = request_rx.recv() {
                // Coalesce briefly, but always keep only the newest complete
                // viewport request. Older queued tiles are obsolete, not useful
                // background work, once the user has moved or zoomed again.
                let mut pending = VecDeque::<VectorTileKey>::new();
                replace_pending_tile_request(&mut pending, first_request.tiles);
                let coalesce_deadline = Instant::now() + Duration::from_millis(8);
                loop {
                    let remaining = coalesce_deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    let Ok(newer) = request_rx.recv_timeout(remaining) else {
                        break;
                    };
                    replace_pending_tile_request(&mut pending, newer.tiles);
                }

                while let Some(key) = pending.pop_front() {
                    let pixels = if let Some(cached) = tile_cache.get(&key).cloned() {
                        if let Some(index) = tile_lru.iter().position(|candidate| *candidate == key)
                        {
                            let _ = tile_lru.remove(index);
                        }
                        tile_lru.push_back(key);
                        cached
                    } else {
                        let Some(pixels) = render_indexed_vector_tile(&svg_tree, &scene_index, key)
                        else {
                            continue;
                        };
                        cache_bytes = cache_bytes.saturating_add(pixels.len());
                        tile_cache.insert(key, pixels.clone());
                        if let Some(index) = tile_lru.iter().position(|candidate| *candidate == key)
                        {
                            let _ = tile_lru.remove(index);
                        }
                        tile_lru.push_back(key);

                        while cache_bytes > VECTOR_WORKER_CACHE_BYTES {
                            let Some(oldest) = tile_lru.pop_front() else {
                                break;
                            };
                            if let Some(removed) = tile_cache.remove(&oldest) {
                                cache_bytes = cache_bytes.saturating_sub(removed.len());
                            }
                        }
                        pixels
                    };

                    if result_tx.send(VectorTileResult { key, pixels }).is_err() {
                        return;
                    }

                    // The current tile is allowed to finish, but queued work
                    // is replaced immediately when a newer viewport arrives.
                    // This prevents high-zoom tiles from an abandoned gesture
                    // consuming time after the user has already zoomed elsewhere.
                    while let Ok(newer) = request_rx.try_recv() {
                        replace_pending_tile_request(&mut pending, newer.tiles);
                    }
                }
            }
        })
        .expect("could not start PDF vector tile worker");

    (request_tx, result_rx, snap_rx)
}

type DrawingPanelEntry = (Uuid, String, String, usize, Vec<(usize, String)>);

pub struct PlanCrawlerApp {
    project: Project,
    project_path: Option<PathBuf>,
    recovery_directory: Option<PathBuf>,
    recovery_settings: RecoverySettings,
    recovery_candidates: Vec<PathBuf>,
    show_recovery_prompt: bool,
    last_autosaved_modified_at: chrono::DateTime<chrono::Utc>,
    recovery_dirty_since: Option<Instant>,
    active_drawing_id: Option<Uuid>,
    active_page: usize,
    active_item_id: Option<Uuid>,
    selected_measurement_id: Option<Uuid>,
    selected_markup_id: Option<Uuid>,
    selected_vertex: Option<usize>,
    add_vector_point_mode: bool,
    active_drag: Option<DragState>,
    mode: ToolMode,
    pending_points: Vec<Point2D>,
    calibration_distance_m: f64,
    calibration_distance_text: String,
    calibration_input_units: UnitSystem,
    scale_preset: ScalePreset,
    scale_apply_x: bool,
    scale_apply_y: bool,
    new_item_name: String,
    new_item_kind: NewItemKind,
    new_item_depth_m: String,
    new_item_assembly_id: Option<Uuid>,
    show_assembly_editor: bool,
    assembly_editor_selection: Option<Uuid>,
    assembly_editor_draft: Option<TakeoffAssembly>,
    assembly_preview_quantity: f64,
    confirm_delete_assembly: bool,
    unit_system: UnitSystem,
    theme_mode: ThemeMode,
    key_bindings: HashMap<ShortcutAction, Option<KeyBinding>>,
    key_binding_capture: Option<ShortcutAction>,
    show_key_bindings_window: bool,
    show_orthogonal_crosshairs: bool,
    crosshair_color: [u8; 3],
    crosshair_line_weight: f32,
    cursor_type: CursorType,
    show_tool_buttons: bool,
    show_finish_buttons: bool,
    show_edit_buttons: bool,
    show_scale_controls: bool,
    show_markup_controls: bool,
    show_navigation_controls: bool,
    pending_arc_points: Vec<usize>,
    mark_next_point_as_arc: bool,
    show_page_list: bool,
    drawings_panel_floating: bool,
    right_dock_tabs: Vec<RightDockTab>,
    active_right_dock_tab: RightDockTab,
    dragged_right_dock_tab: Option<RightDockTab>,
    floating_right_dock_tabs: Vec<RightDockTab>,
    page_clipboard: Vec<Measurement>,
    markup_clipboard: Vec<PageMarkup>,
    element_clipboard: Option<ElementClipboard>,
    markup_color: MarkupColor,
    markup_drag_active: bool,
    pen_ignore_until_release: bool,
    last_cursor_page: Option<Point2D>,
    page_thumbnail_cache: HashMap<(Uuid, usize), TextureHandle>,
    rename_page: Option<(Uuid, usize, String)>,
    confirm_new_project: bool,
    view_zoom: f32,
    view_offset: Vec2,
    undo_stack: Vec<ProjectHistory>,
    redo_stack: Vec<ProjectHistory>,
    status: String,
    pdfium: Option<Pdfium>,
    snap_settings: SnapSettings,
    /// Tile cache and retained SVG worker for the currently selected page.
    page_texture: Option<TextureCache>,
    /// Last displayed page, kept underneath a new page until its visible tiles are ready.
    page_preview_texture: Option<TextureCache>,
    /// Small LRU of recently viewed pages, including their parsed SVG scenes and visible tiles.
    cached_page_textures: VecDeque<TextureCache>,
}

const BASE_PDF_RENDER_WIDTH: usize = 1600;

fn resolve_project_drawing_paths(project: &mut Project, project_path: Option<&Path>) -> usize {
    if let Some(parent) = project_path.and_then(Path::parent) {
        for drawing in &mut project.drawings {
            let source = PathBuf::from(&drawing.source_path);
            if !source.is_absolute() {
                let candidate = parent.join(&source);
                if candidate.is_file() {
                    drawing.source_path = candidate.to_string_lossy().into_owned();
                }
            }
        }
    }
    project
        .drawings
        .iter()
        .filter(|drawing| !Path::new(&drawing.source_path).is_file())
        .count()
}

impl PlanCrawlerApp {
    fn snap_drawing_point(&self, point: Point2D, shift_held: bool) -> Point2D {
        if !shift_held
            || (self.mode == ToolMode::Dimension && self.pending_points.len() >= 2)
            || !matches!(
                self.mode,
                ToolMode::Calibrate
                    | ToolMode::Length
                    | ToolMode::Area
                    | ToolMode::Perimeter
                    | ToolMode::Dimension
            )
        {
            return point;
        }
        let Some(origin) = self.pending_points.last().copied() else {
            return point;
        };
        let (meters_per_pixel_x, meters_per_pixel_y) = self
            .active_drawing()
            .and_then(|drawing| drawing.page(self.active_page))
            .and_then(|page| page.scale)
            .map(|scale| (scale.meters_per_pixel_x(), scale.meters_per_pixel_y()))
            .unwrap_or((1.0, 1.0));
        snap_point_to_45_degrees(origin, point, meters_per_pixel_x, meters_per_pixel_y)
    }

    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(ThemeMode::Dark.visuals());
        let pdfium = init_pdfium().ok();
        let recovery_directory = recovery_directory();
        let (recovery_settings, recovery_settings_error) = recovery_directory
            .as_ref()
            .map(
                |directory| match load_recovery_settings(recovery_settings_path(directory)) {
                    Ok(settings) => (settings, None),
                    Err(error) => (RecoverySettings::default(), Some(error.to_string())),
                },
            )
            .unwrap_or((RecoverySettings::default(), None));
        let (key_bindings, key_bindings_error) = recovery_directory
            .as_ref()
            .map(
                |directory| match load_key_bindings(&key_bindings_path(directory)) {
                    Ok(bindings) => (bindings, None),
                    Err(error) => (default_key_bindings(), Some(error.to_string())),
                },
            )
            .unwrap_or((default_key_bindings(), None));
        let mut app = Self {
            project: Project::new("Untitled Project"),
            project_path: None,
            recovery_directory,
            recovery_settings,
            recovery_candidates: Vec::new(),
            show_recovery_prompt: false,
            last_autosaved_modified_at: chrono::Utc::now(),
            recovery_dirty_since: None,
            active_drawing_id: None,
            active_page: 0,
            active_item_id: None,
            selected_measurement_id: None,
            selected_markup_id: None,
            selected_vertex: None,
            add_vector_point_mode: false,
            active_drag: None,
            mode: ToolMode::Select,
            pending_points: Vec::new(),
            calibration_distance_m: 3.048,
            calibration_distance_text: "10.0".to_owned(),
            calibration_input_units: UnitSystem::Imperial,
            scale_preset: ScalePreset::Custom,
            scale_apply_x: true,
            scale_apply_y: true,
            new_item_name: "Concrete".to_owned(),
            new_item_kind: NewItemKind::Area,
            new_item_depth_m: "0.15".to_owned(),
            new_item_assembly_id: None,
            show_assembly_editor: false,
            assembly_editor_selection: None,
            assembly_editor_draft: None,
            assembly_preview_quantity: 100.0,
            confirm_delete_assembly: false,
            unit_system: UnitSystem::Imperial,
            theme_mode: ThemeMode::Dark,
            key_bindings,
            key_binding_capture: None,
            show_key_bindings_window: false,
            show_orthogonal_crosshairs: false,
            crosshair_color: [255, 255, 255],
            crosshair_line_weight: 1.0,
            cursor_type: CursorType::Arrow,
            show_tool_buttons: true,
            show_finish_buttons: true,
            show_edit_buttons: true,
            show_scale_controls: true,
            show_markup_controls: true,
            show_navigation_controls: true,
            pending_arc_points: Vec::new(),
            mark_next_point_as_arc: false,
            show_page_list: true,
            drawings_panel_floating: false,
            right_dock_tabs: vec![RightDockTab::TakeoffItems, RightDockTab::Properties],
            active_right_dock_tab: RightDockTab::TakeoffItems,
            dragged_right_dock_tab: None,
            floating_right_dock_tabs: Vec::new(),
            page_clipboard: Vec::new(),
            markup_clipboard: Vec::new(),
            element_clipboard: None,
            markup_color: MarkupColor::Red,
            markup_drag_active: false,
            pen_ignore_until_release: false,
            last_cursor_page: None,
            page_thumbnail_cache: HashMap::new(),
            rename_page: None,
            confirm_new_project: false,
            view_zoom: 1.0,
            view_offset: Vec2::ZERO,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            status: String::new(),
            pdfium,
            snap_settings: SnapSettings::default(),
            page_texture: None,
            page_preview_texture: None,
            cached_page_textures: VecDeque::new(),
        };
        app.add_initial_items();
        app.last_autosaved_modified_at = app.project.modified_at;
        if let Some(directory) = app.recovery_directory.as_ref() {
            match list_recovery_snapshots(directory) {
                Ok(paths) => app.recovery_candidates = paths,
                Err(error) => app.status = format!("Could not scan recovery snapshots: {error}"),
            }
        }
        app.show_recovery_prompt = !app.recovery_candidates.is_empty();
        if app.pdfium.is_none() {
            app.status =
                "PDFium was not found. Install the PDFium runtime to import and view PDFs."
                    .to_owned();
        } else {
            app.status = "Ready — import a PDF to begin a takeoff.".to_owned();
        }
        if let Some(error) = recovery_settings_error {
            app.status =
                format!("Recovery settings could not be loaded; defaults are active: {error}");
        }
        if let Some(error) = key_bindings_error {
            app.status =
                format!("Keyboard shortcuts could not be loaded; defaults are active: {error}");
        }
        app
    }

    fn snap_active_page_point(&self, point: Point2D, tolerance_page: f64) -> Option<SnapMatch> {
        if !self.snap_settings.enabled {
            return None;
        }
        self.page_texture.as_ref()?.snap_index.as_ref()?.snap(
            point,
            tolerance_page,
            self.snap_settings,
        )
    }

    fn resolve_drawing_point(
        &self,
        point: Point2D,
        shift_held: bool,
        tolerance_page: f64,
    ) -> (Point2D, Option<SnapMatch>) {
        // Shift/polar constraints are applied first; an enabled object snap
        // then takes precedence when a real PDF geometry candidate is nearby.
        let constrained = self.snap_drawing_point(point, shift_held);
        if let Some(snap) = self.snap_active_page_point(constrained, tolerance_page) {
            (snap.point, Some(snap))
        } else {
            (constrained, None)
        }
    }

    fn add_initial_items(&mut self) {
        let concrete = self
            .project
            .add_takeoff_item(TakeoffItem::new("Concrete", TakeoffKind::Area));
        self.project
            .add_takeoff_item(TakeoffItem::new("Site concrete", TakeoffKind::Linear));
        self.active_item_id = Some(concrete);
    }

    fn clear_page_texture_caches(&mut self) {
        self.page_texture = None;
        self.page_preview_texture = None;
        self.cached_page_textures.clear();
    }

    fn store_cached_page_texture(&mut self, mut cache: TextureCache) {
        // Inactive pages only need the tiles from their last visible viewport.
        // Retaining those gives fast back-and-forth navigation without keeping
        // all off-screen tiles for every visited sheet in GPU memory.
        let retained: HashSet<VectorTileKey> = cache.last_visible_tiles.iter().copied().collect();
        cache.tile_textures.retain(|key, _| retained.contains(key));
        cache.tile_lru.retain(|key| retained.contains(key));
        cache.fallback_tiles.clear();
        cache.last_visible_tiles.clear();
        cache.requested_tiles.clear();
        // Do not keep rasterizing a page after it has been moved to the
        // inactive-page cache. Its retained GPU tiles are enough for a hit;
        // missing tiles will be requested again if the page is revisited.
        let _ = cache
            .render_tx
            .send(VectorTileRequest { tiles: Vec::new() });

        if let Some(index) = self
            .cached_page_textures
            .iter()
            .position(|existing| existing.key == cache.key)
        {
            let _ = self.cached_page_textures.remove(index);
        }
        self.cached_page_textures.push_back(cache);
        while self.cached_page_textures.len() > MAX_CACHED_PAGE_TEXTURES {
            let _ = self.cached_page_textures.pop_front();
        }
    }

    fn select_page_texture(&mut self, key: &str) {
        if self
            .page_texture
            .as_ref()
            .is_some_and(|cache| cache.key == key)
        {
            return;
        }

        // Returning directly to the page currently serving as the preview is
        // a cache hit too. Preserve any partially rendered page in the LRU.
        if self
            .page_preview_texture
            .as_ref()
            .is_some_and(|cache| cache.key == key)
        {
            if let Some(current) = self.page_texture.take() {
                self.store_cached_page_texture(current);
            }
            self.page_texture = self.page_preview_texture.take();
            if let Some(cache) = self.page_texture.as_ref() {
                self.view_zoom = cache.last_view_zoom;
                self.view_offset = cache.last_view_offset;
            }
            return;
        }

        let cached_index = self
            .cached_page_textures
            .iter()
            .position(|cache| cache.key == key);
        let next_page = cached_index.and_then(|index| self.cached_page_textures.remove(index));

        // Keep the oldest still-visible page as the backdrop if the current
        // page is itself still loading. Otherwise the current page becomes
        // the backdrop for the incoming page.
        let previous_preview = self.page_preview_texture.take();
        let current_page = self.page_texture.take();
        if let Some(previous_preview) = previous_preview {
            if let Some(current_page) = current_page {
                self.store_cached_page_texture(current_page);
            }
            self.page_preview_texture = Some(previous_preview);
        } else {
            self.page_preview_texture = current_page;
        }
        self.page_texture = next_page;
        if let Some(cache) = self.page_texture.as_ref() {
            self.view_zoom = cache.last_view_zoom;
            self.view_offset = cache.last_view_offset;
        }
    }

    fn prepare_page_texture_for_active_page(&mut self) {
        // Capture the outgoing page's live view before changing its cache role.
        if let Some(cache) = self.page_texture.as_mut() {
            cache.last_view_zoom = self.view_zoom;
            cache.last_view_offset = self.view_offset;
        }
        // New pages start at the fit view; selecting an already cached page
        // below replaces these defaults with its own saved transform.
        self.view_zoom = 1.0;
        self.view_offset = Vec2::ZERO;
        let key = self.active_drawing().map(|drawing| {
            format!(
                "{}:{}:{}",
                drawing.id, self.active_page, drawing.source_path
            )
        });
        if let Some(key) = key {
            self.select_page_texture(&key);
        } else {
            self.clear_page_texture_caches();
        }
    }

    fn cache_page_preview_when_ready(&mut self) {
        let incoming_page_is_ready = self.page_texture.as_ref().is_some_and(|cache| {
            !cache.last_visible_tiles.is_empty()
                && cache
                    .last_visible_tiles
                    .iter()
                    .all(|key| cache.tile_textures.contains_key(key))
        });
        if incoming_page_is_ready && let Some(preview) = self.page_preview_texture.take() {
            self.store_cached_page_texture(preview);
        }
    }

    fn new_project(&mut self) {
        self.project = Project::new("Untitled Project");
        self.project_path = None;
        self.active_drawing_id = None;
        self.active_page = 0;
        self.active_item_id = None;
        self.selected_measurement_id = None;
        self.selected_markup_id = None;
        self.selected_vertex = None;
        self.add_vector_point_mode = false;
        self.active_drag = None;
        self.pending_points.clear();
        self.pending_arc_points.clear();
        self.mark_next_point_as_arc = false;
        self.clear_page_texture_caches();
        self.page_thumbnail_cache.clear();
        self.view_zoom = 1.0;
        self.view_offset = Vec2::ZERO;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.page_clipboard.clear();
        self.markup_clipboard.clear();
        self.element_clipboard = None;
        self.markup_drag_active = false;
        self.pen_ignore_until_release = false;
        self.last_cursor_page = None;
        self.mode = ToolMode::Select;
        self.scale_preset = ScalePreset::Custom;
        self.scale_apply_x = true;
        self.scale_apply_y = true;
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
            Ok(mut project) => {
                let missing_sources = resolve_project_drawing_paths(&mut project, Some(&path));
                self.active_drawing_id = project.drawings.first().map(|drawing| drawing.id);
                self.active_page = 0;
                self.active_item_id = project.takeoff_items.first().map(|item| item.id);
                self.project = project;
                self.project_path = Some(path);
                self.last_autosaved_modified_at = self.project.modified_at;
                self.recovery_dirty_since = None;
                self.mode = ToolMode::Select;
                self.scale_preset = ScalePreset::Custom;
                self.pending_points.clear();
                self.pending_arc_points.clear();
                self.mark_next_point_as_arc = false;
                self.page_clipboard.clear();
                self.markup_clipboard.clear();
                self.element_clipboard = None;
                self.markup_drag_active = false;
                self.pen_ignore_until_release = false;
                self.last_cursor_page = None;
                self.selected_measurement_id = None;
                self.selected_markup_id = None;
                self.selected_vertex = None;
                self.add_vector_point_mode = false;
                self.active_drag = None;
                self.clear_page_texture_caches();
                self.page_thumbnail_cache.clear();
                self.view_zoom = 1.0;
                self.view_offset = Vec2::ZERO;
                self.undo_stack.clear();
                self.redo_stack.clear();
                self.status = if missing_sources == 0 {
                    "Project opened.".to_owned()
                } else {
                    format!(
                        "{missing_sources} drawing PDF reference(s) are missing. Use Relink PDF in the Drawings panel."
                    )
                };
            }
            Err(error) => self.status = format!("Could not open project: {error}"),
        }
    }

    fn export_project_bundle_dialog(&mut self) {
        let Some(source_path) = self.project_path.clone() else {
            self.status = "Save the project before exporting a portable bundle.".to_owned();
            return;
        };
        let Some(parent) = rfd::FileDialog::new()
            .set_title("Choose bundle destination folder")
            .pick_folder()
        else {
            return;
        };
        let folder: String = self
            .project
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let destination = parent.join(format!("{}.planbundle", folder.trim_matches('_')));
        match export_project_bundle(&self.project, source_path, &destination) {
            Ok(()) => {
                self.status = format!(
                    "Portable project bundle exported to {}.",
                    destination.display()
                )
            }
            Err(error) => self.status = format!("Could not export project bundle: {error}"),
        }
    }

    fn import_project_bundle_dialog(&mut self) {
        let Some(bundle) = rfd::FileDialog::new()
            .set_title("Select PlanCrawler bundle folder")
            .pick_folder()
        else {
            return;
        };
        let Some(parent) = rfd::FileDialog::new()
            .set_title("Choose import destination folder")
            .pick_folder()
        else {
            return;
        };
        match import_project_bundle(&bundle, &parent) {
            Ok(path) => match load_project(&path) {
                Ok(mut project) => {
                    let missing_sources = resolve_project_drawing_paths(&mut project, Some(&path));
                    self.active_drawing_id = project.drawings.first().map(|drawing| drawing.id);
                    self.active_page = 0;
                    self.active_item_id = project.takeoff_items.first().map(|item| item.id);
                    self.project = project;
                    self.project_path = Some(path);
                    self.last_autosaved_modified_at = self.project.modified_at;
                    self.recovery_dirty_since = None;
                    self.mode = ToolMode::Select;
                    self.pending_points.clear();
                    self.pending_arc_points.clear();
                    self.mark_next_point_as_arc = false;
                    self.selected_measurement_id = None;
                    self.selected_markup_id = None;
                    self.selected_vertex = None;
                    self.active_drag = None;
                    self.clear_page_texture_caches();
                    self.page_thumbnail_cache.clear();
                    self.undo_stack.clear();
                    self.redo_stack.clear();
                    self.status = if missing_sources == 0 {
                        "Portable project bundle imported.".to_owned()
                    } else {
                        format!("{missing_sources} bundled PDF reference(s) are missing.")
                    };
                }
                Err(error) => {
                    self.status =
                        format!("Bundle was copied but its project could not be opened: {error}")
                }
            },
            Err(error) => self.status = format!("Could not import project bundle: {error}"),
        }
    }

    fn relink_drawing_source(&mut self, drawing_id: Uuid) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF drawings", &["pdf"])
            .pick_file()
        else {
            return;
        };
        let page_count = {
            let Some(pdfium) = self.pdfium.as_ref() else {
                self.status =
                    "PDFium is unavailable; cannot validate the replacement PDF.".to_owned();
                return;
            };
            let _pdfium_guard = pdfium_api_lock();
            match pdfium.load_pdf_from_file(&path, None) {
                Ok(document) => document.pages().len() as usize,
                Err(error) => {
                    self.status = format!("Could not open replacement PDF: {error}");
                    return;
                }
            }
        };
        let Some(drawing) = self
            .project
            .drawings
            .iter_mut()
            .find(|drawing| drawing.id == drawing_id)
        else {
            self.status = "Drawing no longer exists in this project.".to_owned();
            return;
        };
        if page_count != drawing.page_count {
            self.status = format!(
                "Replacement PDF has {page_count} pages; this drawing expects {}. The reference was not changed.",
                drawing.page_count
            );
            return;
        }
        let resolved_path = path.canonicalize().unwrap_or(path);
        drawing.source_path = resolved_path.to_string_lossy().into_owned();
        let drawing_title = drawing.title.clone();
        self.project.touch();
        self.clear_page_texture_caches();
        self.page_thumbnail_cache
            .retain(|(id, _), _| *id != drawing_id);
        self.status = format!(
            "PDF source relinked for {drawing_title}. Save the project to keep the repaired reference."
        );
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
                if let Some(directory) = self.recovery_directory.as_ref() {
                    let snapshot =
                        plancrawler_core::recovery_snapshot_path(directory, self.project.id);
                    let _ = remove_recovery_snapshot(snapshot);
                }
                self.last_autosaved_modified_at = self.project.modified_at;
                self.recovery_dirty_since = None;
                self.status = "Project saved.".to_owned();
            }
            Err(error) => self.status = format!("Could not save project: {error}"),
        }
    }

    fn persist_recovery_settings(&mut self) {
        let Some(directory) = self.recovery_directory.as_ref() else {
            self.status =
                "Recovery preferences cannot be saved: application data directory is unavailable."
                    .to_owned();
            return;
        };
        match save_recovery_settings(&self.recovery_settings, recovery_settings_path(directory)) {
            Ok(()) => self.status = "Recovery preferences saved.".to_owned(),
            Err(error) => self.status = format!("Could not save recovery preferences: {error}"),
        }
    }

    fn persist_key_bindings(&mut self) {
        let Some(directory) = self.recovery_directory.as_ref() else {
            self.status =
                "Keyboard shortcuts cannot be saved: application data directory is unavailable."
                    .to_owned();
            return;
        };
        match save_key_bindings(&self.key_bindings, &key_bindings_path(directory)) {
            Ok(()) => self.status = "Keyboard shortcuts saved.".to_owned(),
            Err(error) => self.status = format!("Could not save keyboard shortcuts: {error}"),
        }
    }

    fn show_key_bindings_window(&mut self, ctx: &egui::Context) {
        if !self.show_key_bindings_window {
            return;
        }

        let mut open = self.show_key_bindings_window;
        egui::Window::new("Keyboard Shortcuts")
            .open(&mut open)
            .resizable(true)
            .default_width(560.0)
            .show(ctx, |ui| {
                ui.label("Select Change, then press the new key or key combination.");
                ui.label("Ctrl/Cmd means the platform's primary Control or Command key.");
                ui.label("A is context-sensitive: Area while idle, arc midpoint while drawing.");
                ui.separator();

                if let Some(action) = self.key_binding_capture
                    && let Some(binding) =
                        ui.input(|input| input.events.iter().find_map(KeyBinding::from_event))
                {
                    if let Some(conflict) =
                        shortcut_binding_conflict(action, &binding, &self.key_bindings)
                    {
                        self.status = format!(
                            "{} is already assigned to {}.",
                            binding.label(),
                            conflict.label()
                        );
                    } else {
                        self.key_bindings.insert(action, Some(binding));
                        self.persist_key_bindings();
                    }
                    self.key_binding_capture = None;
                }

                egui::ScrollArea::vertical()
                    .max_height(480.0)
                    .show(ui, |ui| {
                        egui::Grid::new("keyboard_shortcuts_grid")
                            .num_columns(4)
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong("Action");
                                ui.strong("Current binding");
                                ui.strong("Change");
                                ui.strong("Clear");
                                ui.end_row();

                                for action in ShortcutAction::ALL {
                                    let binding = self
                                        .key_bindings
                                        .get(&action)
                                        .and_then(Option::as_ref)
                                        .map(KeyBinding::label)
                                        .unwrap_or_else(|| "Unassigned".to_owned());
                                    ui.label(action.label());
                                    ui.label(binding);

                                    if self.key_binding_capture == Some(action) {
                                        ui.strong("Press a key...");
                                        if ui.small_button("Cancel").clicked() {
                                            self.key_binding_capture = None;
                                        }
                                    } else if ui.small_button("Change").clicked() {
                                        self.key_binding_capture = Some(action);
                                    }

                                    let assigned =
                                        self.key_bindings.get(&action).is_some_and(Option::is_some);
                                    if assigned
                                        && self.key_binding_capture != Some(action)
                                        && ui.small_button("Clear").clicked()
                                    {
                                        self.key_bindings.insert(action, None);
                                        self.persist_key_bindings();
                                    } else if !assigned {
                                        ui.label("—");
                                    }
                                    ui.end_row();
                                }
                            });
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Restore defaults").clicked() {
                        self.key_bindings = default_key_bindings();
                        self.key_binding_capture = None;
                        self.persist_key_bindings();
                    }
                    if self.key_binding_capture.is_some() {
                        ui.label("Waiting for a key press. Use Cancel to stop.");
                    }
                });
            });
        self.show_key_bindings_window = open;
        if !open {
            self.key_binding_capture = None;
        }
    }

    fn autosave_recovery_if_needed(&mut self, ctx: &egui::Context) {
        if !self.recovery_settings.autosave_enabled {
            self.recovery_dirty_since = None;
            return;
        }
        if self.project.modified_at != self.last_autosaved_modified_at
            && self.recovery_dirty_since.is_none()
        {
            self.recovery_dirty_since = Some(Instant::now());
        }
        let Some(dirty_since) = self.recovery_dirty_since else {
            return;
        };
        if dirty_since.elapsed() < Duration::from_secs(self.recovery_settings.debounce_seconds) {
            ctx.request_repaint_after(Duration::from_millis(500));
            return;
        }
        let Some(directory) = self.recovery_directory.as_ref() else {
            self.status = "Recovery autosave unavailable: application data directory could not be determined.".to_owned();
            self.recovery_dirty_since = None;
            return;
        };
        let snapshot = RecoverySnapshot::new(self.project.clone(), self.project_path.clone());
        match save_recovery_snapshot(&snapshot, directory) {
            Ok(path) => {
                self.last_autosaved_modified_at = self.project.modified_at;
                self.recovery_dirty_since = None;
                if !self.recovery_candidates.contains(&path) {
                    self.recovery_candidates.push(path);
                }
                self.status = "Recovery snapshot updated.".to_owned();
            }
            Err(error) => {
                self.status = format!("Recovery autosave failed: {error}");
                self.recovery_dirty_since = Some(Instant::now() - Duration::from_secs(1));
                ctx.request_repaint_after(Duration::from_secs(1));
            }
        }
    }

    fn restore_recovery_candidate(&mut self, path: &Path) {
        match load_recovery_snapshot(path) {
            Ok(mut snapshot) => {
                let missing_sources = resolve_project_drawing_paths(
                    &mut snapshot.project,
                    snapshot.source_path.as_deref(),
                );
                self.active_drawing_id =
                    snapshot.project.drawings.first().map(|drawing| drawing.id);
                self.active_page = 0;
                self.active_item_id = snapshot.project.takeoff_items.first().map(|item| item.id);
                self.project = snapshot.project;
                self.project_path = snapshot.source_path;
                self.last_autosaved_modified_at = self.project.modified_at;
                self.recovery_dirty_since = None;
                self.pending_points.clear();
                self.pending_arc_points.clear();
                self.mark_next_point_as_arc = false;
                self.selected_measurement_id = None;
                self.selected_markup_id = None;
                self.selected_vertex = None;
                self.clear_page_texture_caches();
                self.page_thumbnail_cache.clear();
                self.undo_stack.clear();
                self.redo_stack.clear();
                // Keep the snapshot until the user explicitly saves the recovered project.
                self.recovery_candidates
                    .retain(|candidate| candidate != path);
                self.show_recovery_prompt = !self.recovery_candidates.is_empty();
                self.status = if missing_sources == 0 {
                    "Recovered the most recent project snapshot. Save the project to update its .plan file.".to_owned()
                } else {
                    format!(
                        "Recovered the project, but {missing_sources} drawing PDF reference(s) are missing. Relink them in the Drawings panel; the original .plan file remains untouched."
                    )
                };
            }
            Err(error) => self.status = format!("Could not restore recovery snapshot: {error}"),
        }
    }

    fn export_takeoff_csv_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("takeoff-summary.csv")
            .add_filter("CSV files", &["csv"])
            .save_file()
        else {
            return;
        };

        let mut csv = String::from(
            "Item,Kind,Quantity,Unit,Waste-adjusted quantity,Measurement count,Unscaled count\n",
        );
        for row in self.project.schedule() {
            let (quantity, unit) = display_quantity(row.kind, row.quantity, self.unit_system);
            let (waste_adjusted, _) =
                display_quantity(row.kind, row.waste_adjusted_quantity, self.unit_system);
            csv.push_str(&format!(
                "{},{},{quantity:.6},{},{waste_adjusted:.6},{},{}\n",
                csv_escape_field(&row.name),
                csv_escape_field(&format!("{:?}", row.kind)),
                csv_escape_field(&unit),
                row.measured_count,
                row.unscaled_count,
            ));
        }
        let assembly_rows = match self.project.assembly_schedule() {
            Ok(rows) => rows,
            Err(error) => {
                self.status = format!("Could not calculate takeoff assemblies: {error}");
                return;
            }
        };
        for row in assembly_rows {
            let (quantity, unit) =
                display_assembly_quantity(row.quantity, &row.unit, self.unit_system);
            let (waste_adjusted, _) =
                display_assembly_quantity(row.waste_adjusted_quantity, &row.unit, self.unit_system);
            csv.push_str(&format!(
                "{},{},{quantity:.6},{},{waste_adjusted:.6},{},{}\n",
                csv_escape_field(&row.item_name),
                csv_escape_field(&format!("{}: {}", row.assembly_name, row.component_name)),
                csv_escape_field(&unit),
                row.measured_count,
                row.unscaled_count,
            ));
        }

        match std::fs::write(&path, csv) {
            Ok(()) => self.status = format!("Takeoff schedule exported to {}.", path.display()),
            Err(error) => self.status = format!("Could not export takeoff schedule: {error}"),
        }
    }

    fn export_takeoff_xlsx_dialog(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("takeoff-estimate.xlsx")
            .add_filter("Excel workbooks", &["xlsx"])
            .save_file()
        else {
            return;
        };

        match export_estimate_workbook(
            &self.project,
            self.unit_system == UnitSystem::Imperial,
            &path,
        ) {
            Ok(()) => {
                self.status = format!("Estimate workbook exported to {}.", path.display());
            }
            Err(error) => {
                self.status = format!("Could not export estimate workbook: {error}");
            }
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

        let file_size = std::fs::metadata(&path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        log_pdf_import_stage("import started", format!("file_size_bytes={file_size}"));
        let page_count = {
            let _pdfium_guard = pdfium_api_lock();
            log_pdf_import_stage("opening PDF", "calling PDFium load_pdf_from_file");
            let document = match pdfium.load_pdf_from_file(&path, None) {
                Ok(document) => {
                    log_pdf_import_stage("PDF opened", "PDFium returned a document");
                    document
                }
                Err(error) => {
                    log_pdf_import_stage("PDF open failed", error.to_string());
                    self.status = format!("Could not read PDF: {error}");
                    return;
                }
            };
            log_pdf_import_stage("reading page count", "calling PDFium pages().len()");
            let page_count = document.pages().len() as usize;
            log_pdf_import_stage("page count read", format!("pages={page_count}"));
            log_pdf_import_stage("closing imported PDF", "dropping PDFium document handle");
            drop(document);
            log_pdf_import_stage("import PDF closed", "PDFium document handle dropped");
            page_count
        };
        log_pdf_import_stage("import metadata complete", format!("pages={page_count}"));

        if page_count == 0 {
            self.status = "The selected PDF contains no pages.".to_owned();
            return;
        }

        let title = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("Drawing")
            .to_owned();
        log_pdf_import_stage("creating drawing model", format!("pages={page_count}"));
        let drawing = Drawing::new(title, path.to_string_lossy().into_owned(), page_count);
        log_pdf_import_stage(
            "drawing model created",
            format!("pages={}", drawing.pages.len()),
        );
        let drawing_id = self.project.add_drawing(drawing);
        log_pdf_import_stage(
            "drawing added to project",
            format!("drawing_id={drawing_id}"),
        );
        self.active_drawing_id = Some(drawing_id);
        self.active_page = 0;
        self.prepare_page_texture_for_active_page();
        self.pending_points.clear();
        self.pending_arc_points.clear();
        self.mark_next_point_as_arc = false;
        self.selected_measurement_id = None;
        self.selected_markup_id = None;
        self.selected_vertex = None;
        self.add_vector_point_mode = false;
        self.active_drag = None;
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

    fn ensure_takeoff_item_for_tool(&mut self, tool: ToolMode) -> bool {
        let Some(kind) = takeoff_kind_for_tool(tool) else {
            return true;
        };
        if self
            .active_item_kind()
            .is_some_and(|active_kind| takeoff_kind_matches_tool(tool, active_kind))
        {
            return true;
        }
        if self.active_drawing_id.is_none() {
            return false;
        }
        let name = next_automatic_takeoff_name(&self.project, kind);
        let id = self.project.add_takeoff_item(TakeoffItem::new(&name, kind));
        self.active_item_id = Some(id);
        self.selected_measurement_id = None;
        self.selected_markup_id = None;
        self.selected_vertex = None;
        self.status = format!("Created \"{name}\" to match the selected drawing tool.");
        true
    }

    fn dimension_label(&self, start: Point2D, end: Point2D) -> String {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let Some(scale) = self
            .active_drawing()
            .and_then(|drawing| drawing.page(self.active_page))
            .and_then(|page| page.scale)
        else {
            return format!("{:.1} px (uncalibrated)", start.distance_to(end));
        };
        let distance_m = (dx * scale.meters_per_pixel_x()).hypot(dy * scale.meters_per_pixel_y());
        match self.unit_system {
            UnitSystem::Metric => format!("{distance_m:.3} m"),
            UnitSystem::Imperial => format!(
                "{:.2} ft",
                self.unit_system.distance_from_meters(distance_m)
            ),
        }
    }

    fn add_item(&mut self) {
        let name = self.new_item_name.trim();
        if name.is_empty() {
            self.status = "Enter a name for the takeoff item.".to_owned();
            return;
        }

        let kind = self.new_item_kind.takeoff_kind();
        let mut item = TakeoffItem::new(name, kind);
        if let Some(assembly_id) = self.new_item_assembly_id
            && self
                .project
                .assemblies
                .iter()
                .any(|assembly| assembly.id == assembly_id && assembly.geometry_kind == kind)
        {
            item.assembly_id = Some(assembly_id);
        }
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

        let mut measurement = Measurement::new(drawing_id, self.active_page, item_id, geometry);
        if let Some(item) = self
            .project
            .takeoff_items
            .iter()
            .find(|item| item.id == item_id)
        {
            measurement.style.line_color = Some(item.color);
        }
        self.project.add_measurement(measurement.clone());
        self.undo_stack
            .push(ProjectHistory::MeasurementAdded(measurement));
        self.redo_stack.clear();
        self.status = "Measurement added.".to_owned();
    }
    fn add_markup(&mut self, geometry: PageMarkupGeometry) {
        let Some(drawing_id) = self.active_drawing_id else {
            self.status = "Select a drawing before adding a markup.".to_owned();
            return;
        };
        let mut markup = PageMarkup::new(
            drawing_id,
            self.active_page,
            geometry,
            self.markup_color.rgb(),
        );
        markup.style.line_color = Some(markup.color);
        self.project.add_markup(markup.clone());
        self.undo_stack.push(ProjectHistory::MarkupAdded(markup));
        self.redo_stack.clear();
        self.status = "Drawing markup added.".to_owned();
    }
    fn push_pending_point(&mut self, point: Point2D) {
        self.pending_points.push(point);
        if self.mark_next_point_as_arc && self.pending_points.len() >= 2 {
            self.pending_arc_points.push(self.pending_points.len() - 1);
        }
        self.mark_next_point_as_arc = false;
    }

    fn finish_pen_markup(&mut self) {
        self.markup_drag_active = false;
        if self.pending_points.is_empty() {
            return;
        }
        let points = std::mem::take(&mut self.pending_points);
        self.add_markup(PageMarkupGeometry::Pen { points });
    }

    fn start_drawing_for_selected_item(&mut self) {
        if self.active_drawing_id.is_none() {
            self.status = "Select a drawing before starting takeoff linework.".to_owned();
            return;
        }
        let selected_kind = self.active_item_kind();
        let kind = if let Some(expected_kind) = takeoff_kind_for_tool(self.mode) {
            if selected_kind
                .is_some_and(|active_kind| takeoff_kind_matches_tool(self.mode, active_kind))
            {
                selected_kind.expect("checked selected takeoff kind")
            } else {
                let _ = self.ensure_takeoff_item_for_tool(self.mode);
                expected_kind
            }
        } else if let Some(selected_kind) = selected_kind {
            selected_kind
        } else {
            self.status =
                "Select a takeoff item or choose a takeoff drawing tool first.".to_owned();
            return;
        };
        self.mode = drawing_tool_for_takeoff_kind(kind);
        self.pending_points.clear();
        self.pending_arc_points.clear();
        self.mark_next_point_as_arc = false;
        self.markup_drag_active = false;
        self.pen_ignore_until_release = false;
        self.cancel_element_drag();
        self.add_vector_point_mode = false;
        self.status = match kind {
            TakeoffKind::Linear => {
                "Ready: click points to draw a new linear path. Press W to finish and save it."
                    .to_owned()
            }
            TakeoffKind::Area => {
                "Ready: click points to draw a new area. Press W to finish and save it.".to_owned()
            }
            TakeoffKind::Volume => {
                "Ready: click points to draw a new volume area. Press W to finish and save it."
                    .to_owned()
            }
            TakeoffKind::Count => {
                "Count tool ready: click the drawing to add count markers.".to_owned()
            }
        };
    }

    fn finish_revision_cloud_at_cursor(&mut self) {
        let Some(first) = self.pending_points.first().copied() else {
            return;
        };
        let Some(cursor) = self.last_cursor_page else {
            self.status =
                "Move the cursor onto the drawing, then press W to finish the revision cloud."
                    .to_owned();
            return;
        };
        self.pending_points.clear();
        self.pending_arc_points.clear();
        self.mark_next_point_as_arc = false;
        self.add_markup(PageMarkupGeometry::RevisionCloud {
            bounds: MarkupBounds::from_corners(first, cursor),
        });
    }

    fn handle_w_shortcut(&mut self) {
        match w_shortcut_action(
            self.mode,
            !self.pending_points.is_empty(),
            self.markup_drag_active,
        ) {
            WShortcutAction::FinishLength => self.finish_length(),
            WShortcutAction::FinishArea => self.finish_area(),
            WShortcutAction::FinishPerimeter => self.finish_perimeter(),
            WShortcutAction::FinishPenMarkup => {
                self.finish_pen_markup();
                // The current mouse drag has been committed. Ignore its remaining
                // movement until release so it cannot start a second accidental stroke.
                self.pen_ignore_until_release = true;
            }
            WShortcutAction::FinishRevisionCloud => self.finish_revision_cloud_at_cursor(),
            WShortcutAction::AwaitCalibrationEndpoint => {
                self.status = "Calibration is still in progress; click its second endpoint or press Escape to cancel.".to_owned();
            }
            WShortcutAction::AwaitDimensionPlacement => {
                self.status = "Dimension is not complete; click to position its dimension line or press Escape to cancel.".to_owned();
            }
            WShortcutAction::StartSelectedTakeoff => self.start_drawing_for_selected_item(),
        }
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

        let raw_points = std::mem::take(&mut self.pending_points);
        let arc_points = std::mem::take(&mut self.pending_arc_points);
        self.mark_next_point_as_arc = false;
        let points = expand_arc_midpoints(&raw_points, &arc_points);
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
        let raw_points = std::mem::take(&mut self.pending_points);
        let arc_points = std::mem::take(&mut self.pending_arc_points);
        self.mark_next_point_as_arc = false;
        let points = expand_arc_midpoints(&raw_points, &arc_points);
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
        let raw_points = std::mem::take(&mut self.pending_points);
        let arc_points = std::mem::take(&mut self.pending_arc_points);
        self.mark_next_point_as_arc = false;
        let points = expand_arc_midpoints(&raw_points, &arc_points);
        self.add_measurement(MeasurementGeometry::Polygon { points });
    }

    fn remove_markup_by_id(&mut self, id: Uuid) -> Option<PageMarkup> {
        let index = self
            .project
            .markups
            .iter()
            .position(|markup| markup.id == id)?;
        let removed = self.project.markups.remove(index);
        self.project.touch();
        Some(removed)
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

    fn replace_measurement(&mut self, value: Measurement) {
        if let Some(slot) = self
            .project
            .measurements
            .iter_mut()
            .find(|measurement| measurement.id == value.id)
        {
            *slot = value;
            self.project.touch();
        }
    }

    fn replace_markup(&mut self, value: PageMarkup) {
        if let Some(slot) = self
            .project
            .markups
            .iter_mut()
            .find(|markup| markup.id == value.id)
        {
            *slot = value;
            self.project.touch();
        }
    }

    fn select_element_at(
        &mut self,
        point: Point2D,
        tolerance_pixels: f64,
    ) -> Option<SelectedElement> {
        let Some(drawing_id) = self.active_drawing_id else {
            self.selected_measurement_id = None;
            self.selected_markup_id = None;
            self.selected_vertex = None;
            return None;
        };

        let measurement_hit = self
            .project
            .measurements
            .iter()
            .filter(|measurement| {
                measurement.drawing_id == drawing_id && measurement.page_index == self.active_page
            })
            .map(|measurement| {
                (
                    SelectedElement::Measurement(measurement.id),
                    measurement_distance_pixels(&measurement.geometry, point),
                )
            })
            .filter(|(_, distance)| *distance <= tolerance_pixels)
            .min_by(|left, right| left.1.total_cmp(&right.1));

        let markup_hit = self
            .project
            .markups
            .iter()
            .filter(|markup| {
                markup.drawing_id == drawing_id && markup.page_index == self.active_page
            })
            .map(|markup| {
                (
                    SelectedElement::Markup(markup.id),
                    markup_distance_pixels(&markup.geometry, point),
                )
            })
            .filter(|(_, distance)| *distance <= tolerance_pixels)
            .min_by(|left, right| left.1.total_cmp(&right.1));

        let selected = match (measurement_hit, markup_hit) {
            (Some(measurement), Some(markup)) => {
                if measurement.1 <= markup.1 {
                    Some(measurement.0)
                } else {
                    Some(markup.0)
                }
            }
            (Some(measurement), None) => Some(measurement.0),
            (None, Some(markup)) => Some(markup.0),
            (None, None) => None,
        };

        self.selected_measurement_id = None;
        self.selected_markup_id = None;
        self.selected_vertex = None;
        match selected {
            Some(SelectedElement::Measurement(id)) => {
                self.selected_measurement_id = Some(id);
                self.selected_vertex = self
                    .project
                    .measurements
                    .iter()
                    .find(|measurement| measurement.id == id)
                    .and_then(|measurement| {
                        nearest_measurement_vertex(&measurement.geometry, point, tolerance_pixels)
                    })
                    .map(|(index, _)| index);
                self.status =
                    "Takeoff element selected. Drag it or one of its points to edit.".to_owned();
            }
            Some(SelectedElement::Markup(id)) => {
                self.selected_markup_id = Some(id);
                self.selected_vertex = self
                    .project
                    .markups
                    .iter()
                    .find(|markup| markup.id == id)
                    .and_then(|markup| {
                        nearest_markup_vertex(&markup.geometry, point, tolerance_pixels)
                    })
                    .map(|(index, _)| index);
                self.status =
                    "Drawing markup selected. Drag it or one of its points to edit.".to_owned();
            }
            None => {
                self.status = "No PlanCrawler element at that location.".to_owned();
            }
        }
        selected
    }

    fn begin_element_drag(&mut self, point: Point2D, tolerance_pixels: f64) {
        let Some(selected) = self.select_element_at(point, tolerance_pixels) else {
            self.active_drag = Some(DragState::Pan);
            return;
        };
        self.active_drag = match selected {
            SelectedElement::Measurement(id) => self
                .project
                .measurements
                .iter()
                .find(|measurement| measurement.id == id)
                .cloned()
                .map(|before| DragState::Measurement {
                    id,
                    vertex_index: self.selected_vertex,
                    before,
                    last_point: point,
                }),
            SelectedElement::Markup(id) => self
                .project
                .markups
                .iter()
                .find(|markup| markup.id == id)
                .cloned()
                .map(|before| DragState::Markup {
                    id,
                    vertex_index: self.selected_vertex,
                    before,
                    last_point: point,
                }),
        };
    }

    fn update_element_drag(&mut self, point: Point2D) {
        let Some(mut drag) = self.active_drag.take() else {
            return;
        };
        match &mut drag {
            DragState::Pan => {}
            DragState::Measurement {
                id,
                vertex_index,
                last_point,
                ..
            } => {
                let delta = point_delta(point, *last_point);
                if let Some(measurement) = self
                    .project
                    .measurements
                    .iter_mut()
                    .find(|measurement| measurement.id == *id)
                {
                    if let Some(index) = vertex_index {
                        set_measurement_vertex(&mut measurement.geometry, *index, point);
                    } else {
                        translate_measurement_geometry(&mut measurement.geometry, delta);
                    }
                }
                *last_point = point;
            }
            DragState::Markup {
                id,
                vertex_index,
                last_point,
                ..
            } => {
                let delta = point_delta(point, *last_point);
                if let Some(markup) = self
                    .project
                    .markups
                    .iter_mut()
                    .find(|markup| markup.id == *id)
                {
                    if let Some(index) = vertex_index {
                        set_markup_vertex(&mut markup.geometry, *index, point);
                    } else {
                        translate_markup_geometry(&mut markup.geometry, delta);
                    }
                }
                *last_point = point;
            }
        }
        self.active_drag = Some(drag);
    }

    fn finish_element_drag(&mut self) {
        let Some(drag) = self.active_drag.take() else {
            return;
        };
        match drag {
            DragState::Pan => {}
            DragState::Measurement { id, before, .. } => {
                if let Some(after) = self
                    .project
                    .measurements
                    .iter()
                    .find(|measurement| measurement.id == id)
                    .cloned()
                    && before.geometry != after.geometry
                {
                    self.project.touch();
                    self.undo_stack
                        .push(ProjectHistory::MeasurementEdited { before, after });
                    self.redo_stack.clear();
                    self.status = "Takeoff element updated. Undo is available.".to_owned();
                }
            }
            DragState::Markup { id, before, .. } => {
                if let Some(after) = self
                    .project
                    .markups
                    .iter()
                    .find(|markup| markup.id == id)
                    .cloned()
                    && before.geometry != after.geometry
                {
                    self.project.touch();
                    self.undo_stack
                        .push(ProjectHistory::MarkupEdited { before, after });
                    self.redo_stack.clear();
                    self.status = "Drawing markup updated. Undo is available.".to_owned();
                }
            }
        }
    }

    fn cancel_element_drag(&mut self) {
        match self.active_drag.take() {
            Some(DragState::Measurement { before, .. }) => {
                self.replace_measurement(before);
            }
            Some(DragState::Markup { before, .. }) => {
                self.replace_markup(before);
            }
            Some(DragState::Pan) | None => {}
        }
    }

    fn add_vector_point_at(&mut self, point: Point2D, tolerance_pixels: f64) {
        if let Some(id) = self.selected_measurement_id {
            let Some(before) = self
                .project
                .measurements
                .iter()
                .find(|m| m.id == id)
                .cloned()
            else {
                return;
            };
            let mut after = before.clone();
            let Some(index) =
                insert_measurement_vertex(&mut after.geometry, point, tolerance_pixels)
            else {
                self.status =
                    "Click near a segment of the selected path to add a point.".to_owned();
                return;
            };
            self.replace_measurement(after.clone());
            self.undo_stack
                .push(ProjectHistory::MeasurementEdited { before, after });
            self.redo_stack.clear();
            self.selected_vertex = Some(index);
            self.add_vector_point_mode = false;
            self.status = "Vector point added. Drag the highlighted point to adjust it.".to_owned();
        } else if let Some(id) = self.selected_markup_id {
            let Some(before) = self.project.markups.iter().find(|m| m.id == id).cloned() else {
                return;
            };
            let mut after = before.clone();
            let Some(index) = insert_markup_vertex(&mut after.geometry, point, tolerance_pixels)
            else {
                self.status = "Click near a pen-stroke segment to add a point.".to_owned();
                return;
            };
            self.replace_markup(after.clone());
            self.undo_stack
                .push(ProjectHistory::MarkupEdited { before, after });
            self.redo_stack.clear();
            self.selected_vertex = Some(index);
            self.add_vector_point_mode = false;
            self.status = "Vector point added. Drag the highlighted point to adjust it.".to_owned();
        } else {
            self.status = "Select a path or pen stroke before adding a vector point.".to_owned();
            self.add_vector_point_mode = false;
        }
    }

    fn remove_selected_vector_point(&mut self) {
        let Some(index) = self.selected_vertex else {
            self.status = "Select a vector point handle before removing it.".to_owned();
            return;
        };
        if let Some(id) = self.selected_measurement_id {
            let Some(before) = self
                .project
                .measurements
                .iter()
                .find(|m| m.id == id)
                .cloned()
            else {
                return;
            };
            let mut after = before.clone();
            if !remove_measurement_vertex(&mut after.geometry, index) {
                self.status =
                    "This element needs at least two path points or three polygon points."
                        .to_owned();
                return;
            }
            self.replace_measurement(after.clone());
            self.undo_stack
                .push(ProjectHistory::MeasurementEdited { before, after });
            self.redo_stack.clear();
            self.selected_vertex = None;
            self.status = "Vector point removed. Undo is available.".to_owned();
        } else if let Some(id) = self.selected_markup_id {
            let Some(before) = self.project.markups.iter().find(|m| m.id == id).cloned() else {
                return;
            };
            let mut after = before.clone();
            if !remove_markup_vertex(&mut after.geometry, index) {
                self.status = "This pen stroke needs at least two points.".to_owned();
                return;
            }
            self.replace_markup(after.clone());
            self.undo_stack
                .push(ProjectHistory::MarkupEdited { before, after });
            self.redo_stack.clear();
            self.selected_vertex = None;
            self.status = "Vector point removed. Undo is available.".to_owned();
        } else {
            self.status = "Select a vector element first.".to_owned();
        }
    }

    fn selected_element_can_add_point(&self) -> bool {
        if let Some(id) = self.selected_measurement_id {
            return self
                .project
                .measurements
                .iter()
                .find(|measurement| measurement.id == id)
                .is_some_and(|measurement| {
                    matches!(
                        &measurement.geometry,
                        MeasurementGeometry::Line { .. }
                            | MeasurementGeometry::Polyline { .. }
                            | MeasurementGeometry::Polygon { .. }
                    )
                });
        }
        if let Some(id) = self.selected_markup_id {
            return self
                .project
                .markups
                .iter()
                .find(|markup| markup.id == id)
                .is_some_and(|markup| matches!(&markup.geometry, PageMarkupGeometry::Pen { .. }));
        }
        false
    }

    fn selected_vertex_can_be_removed(&self) -> bool {
        let Some(index) = self.selected_vertex else {
            return false;
        };
        if let Some(id) = self.selected_measurement_id {
            return self
                .project
                .measurements
                .iter()
                .find(|measurement| measurement.id == id)
                .is_some_and(|measurement| match &measurement.geometry {
                    MeasurementGeometry::Polyline { points } => {
                        points.len() > 2 && index < points.len()
                    }
                    MeasurementGeometry::Polygon { points } => {
                        points.len() > 3 && index < points.len()
                    }
                    MeasurementGeometry::Line { .. } | MeasurementGeometry::Count { .. } => false,
                });
        }
        if let Some(id) = self.selected_markup_id {
            return self
                .project
                .markups
                .iter()
                .find(|markup| markup.id == id)
                .is_some_and(|markup| match &markup.geometry {
                    PageMarkupGeometry::Pen { points } => points.len() > 2 && index < points.len(),
                    PageMarkupGeometry::RevisionCloud { .. }
                    | PageMarkupGeometry::Dimension { .. } => false,
                });
        }
        false
    }

    fn delete_selected_measurement(&mut self) {
        if let Some(id) = self.selected_measurement_id {
            if let Some(measurement) = self.remove_measurement_by_id(id) {
                self.undo_stack
                    .push(ProjectHistory::MeasurementRemoved(measurement));
                self.redo_stack.clear();
                self.selected_measurement_id = None;
                self.selected_vertex = None;
                self.status = "Takeoff element deleted. Undo is available.".to_owned();
            }
        } else if let Some(id) = self.selected_markup_id {
            if let Some(markup) = self.remove_markup_by_id(id) {
                self.undo_stack.push(ProjectHistory::MarkupRemoved(markup));
                self.redo_stack.clear();
                self.selected_markup_id = None;
                self.selected_vertex = None;
                self.status = "Drawing markup deleted. Undo is available.".to_owned();
            }
        } else {
            self.status = "Select an element before deleting it.".to_owned();
        }
    }

    fn has_selected_element(&self) -> bool {
        self.selected_measurement_id.is_some() || self.selected_markup_id.is_some()
    }

    fn copy_selected_element(&mut self) {
        if let Some(id) = self.selected_measurement_id {
            self.element_clipboard = self
                .project
                .measurements
                .iter()
                .find(|measurement| measurement.id == id)
                .cloned()
                .map(ElementClipboard::Measurement);
        } else if let Some(id) = self.selected_markup_id {
            self.element_clipboard = self
                .project
                .markups
                .iter()
                .find(|markup| markup.id == id)
                .cloned()
                .map(ElementClipboard::Markup);
        } else {
            self.status = "Select an element before copying.".to_owned();
            return;
        }
        self.status = if self.element_clipboard.is_some() {
            "Selected element copied. Paste to place a duplicate.".to_owned()
        } else {
            "The selected element could not be copied.".to_owned()
        };
    }

    fn cut_selected_element(&mut self) {
        if !self.has_selected_element() {
            self.status = "Select an element before cutting.".to_owned();
            return;
        }
        self.copy_selected_element();
        if self.element_clipboard.is_some() {
            self.delete_selected_measurement();
        }
    }

    fn paste_element(&mut self) {
        let Some(drawing_id) = self.active_drawing_id else {
            self.status = "Open a drawing page before pasting an element.".to_owned();
            return;
        };
        let Some(clipboard) = self.element_clipboard.clone() else {
            self.status = "The element clipboard is empty.".to_owned();
            return;
        };
        let offset = Point2D::new(24.0, 24.0);
        match clipboard {
            ElementClipboard::Measurement(mut measurement) => {
                measurement.id = Uuid::new_v4();
                measurement.drawing_id = drawing_id;
                measurement.page_index = self.active_page;
                translate_measurement_geometry(&mut measurement.geometry, offset);
                self.project.add_measurement(measurement.clone());
                self.undo_stack
                    .push(ProjectHistory::MeasurementAdded(measurement.clone()));
                self.selected_measurement_id = Some(measurement.id);
                self.selected_markup_id = None;
            }
            ElementClipboard::Markup(mut markup) => {
                markup.id = Uuid::new_v4();
                markup.drawing_id = drawing_id;
                markup.page_index = self.active_page;
                translate_markup_geometry(&mut markup.geometry, offset);
                self.project.add_markup(markup.clone());
                self.undo_stack
                    .push(ProjectHistory::MarkupAdded(markup.clone()));
                self.selected_markup_id = Some(markup.id);
                self.selected_measurement_id = None;
            }
        }
        self.selected_vertex = None;
        self.redo_stack.clear();
        self.status =
            "Element pasted with a small page-space offset. Undo is available.".to_owned();
    }

    fn undo(&mut self) {
        let Some(change) = self.undo_stack.pop() else {
            self.status = "Nothing to undo.".to_owned();
            return;
        };

        match &change {
            ProjectHistory::MeasurementAdded(measurement) => {
                self.remove_measurement_by_id(measurement.id);
                self.selected_measurement_id = None;
                self.selected_markup_id = None;
                self.selected_vertex = None;
            }
            ProjectHistory::MeasurementRemoved(measurement) => {
                self.project.add_measurement(measurement.clone());
                self.selected_measurement_id = Some(measurement.id);
                self.selected_markup_id = None;
            }
            ProjectHistory::MeasurementEdited { before, .. } => {
                self.replace_measurement(before.clone());
                self.selected_measurement_id = Some(before.id);
                self.selected_markup_id = None;
            }
            ProjectHistory::MarkupEdited { before, .. } => {
                self.replace_markup(before.clone());
                self.selected_markup_id = Some(before.id);
                self.selected_measurement_id = None;
            }
            ProjectHistory::MarkupAdded(markup) => {
                self.remove_markup_by_id(markup.id);
                self.selected_markup_id = None;
                self.selected_measurement_id = None;
                self.selected_vertex = None;
            }
            ProjectHistory::MarkupRemoved(markup) => {
                self.project.add_markup(markup.clone());
                self.selected_markup_id = Some(markup.id);
                self.selected_measurement_id = None;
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
            ProjectHistory::MeasurementAdded(measurement) => {
                self.project.add_measurement(measurement.clone());
                self.selected_measurement_id = Some(measurement.id);
                self.selected_markup_id = None;
            }
            ProjectHistory::MeasurementEdited { after, .. } => {
                self.replace_measurement(after.clone());
                self.selected_measurement_id = Some(after.id);
                self.selected_markup_id = None;
            }
            ProjectHistory::MarkupEdited { after, .. } => {
                self.replace_markup(after.clone());
                self.selected_markup_id = Some(after.id);
                self.selected_measurement_id = None;
            }
            ProjectHistory::MeasurementRemoved(measurement) => {
                self.remove_measurement_by_id(measurement.id);
                self.selected_measurement_id = None;
                self.selected_vertex = None;
            }
            ProjectHistory::MarkupAdded(markup) => {
                self.project.add_markup(markup.clone());
                self.selected_markup_id = Some(markup.id);
                self.selected_measurement_id = None;
            }
            ProjectHistory::MarkupRemoved(markup) => {
                self.remove_markup_by_id(markup.id);
                self.selected_markup_id = None;
                self.selected_vertex = None;
            }
        }
        self.undo_stack.push(change);
        self.status = "Redo complete.".to_owned();
    }

    fn handle_page_click(&mut self, point: Point2D) {
        match self.mode {
            ToolMode::Select => {}
            ToolMode::Calibrate => {
                if !self.scale_apply_x && !self.scale_apply_y {
                    self.status =
                        "Select the X axis, Y axis, or both before calibrating.".to_owned();
                    return;
                }
                if self.pending_points.is_empty() {
                    self.pending_points.push(point);
                    self.status =
                        "Calibration: click the second end of the known distance.".to_owned();
                    return;
                }

                let start = self.pending_points[0];
                self.pending_points.clear();
                self.pending_arc_points.clear();
                self.mark_next_point_as_arc = false;
                let delta_x = (point.x - start.x).abs();
                let delta_y = (point.y - start.y).abs();
                if self.scale_apply_x && !self.scale_apply_y && delta_y > delta_x * 0.05 {
                    self.status =
                        "For X-only calibration, draw the reference line horizontally.".to_owned();
                    return;
                }
                if self.scale_apply_y && !self.scale_apply_x && delta_x > delta_y * 0.05 {
                    self.status =
                        "For Y-only calibration, draw the reference line vertically.".to_owned();
                    return;
                }
                let reference_pixels = if self.scale_apply_x && self.scale_apply_y {
                    start.distance_to(point)
                } else if self.scale_apply_x {
                    delta_x
                } else {
                    delta_y
                };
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
                if reference_pixels <= f64::EPSILON {
                    self.status = if self.scale_apply_x && !self.scale_apply_y {
                        "For an X-only calibration, draw a horizontal reference line.".to_owned()
                    } else if self.scale_apply_y && !self.scale_apply_x {
                        "For a Y-only calibration, draw a vertical reference line.".to_owned()
                    } else {
                        "Draw a longer reference line to calibrate this page.".to_owned()
                    };
                    return;
                }
                let existing = self
                    .active_drawing()
                    .and_then(|drawing| drawing.page(self.active_page))
                    .and_then(|page| page.scale);
                let uniform = real_distance_m / reference_pixels;
                let base_x = existing
                    .map(PageScale::meters_per_pixel_x)
                    .unwrap_or(uniform);
                let base_y = existing
                    .map(PageScale::meters_per_pixel_y)
                    .unwrap_or(uniform);
                let x_mpp = if self.scale_apply_x {
                    if self.scale_apply_y {
                        uniform
                    } else {
                        real_distance_m / delta_x
                    }
                } else {
                    base_x
                };
                let y_mpp = if self.scale_apply_y {
                    if self.scale_apply_x {
                        uniform
                    } else {
                        real_distance_m / delta_y
                    }
                } else {
                    base_y
                };
                let scale = match PageScale::from_axis_meters_per_pixel(x_mpp, y_mpp) {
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
                    "Page calibrated — X: {:.6}, Y: {:.6} {} per rendered pixel.",
                    self.unit_system
                        .distance_from_meters(scale.meters_per_pixel_x()),
                    self.unit_system
                        .distance_from_meters(scale.meters_per_pixel_y()),
                    self.unit_system.distance_label()
                );
            }
            ToolMode::Length => {
                if !self.ensure_takeoff_item_for_tool(ToolMode::Length) {
                    self.status =
                        "Open a PDF drawing before measuring a linear takeoff.".to_owned();
                    return;
                }
                if self.active_item_kind() != Some(TakeoffKind::Linear) {
                    self.status =
                        "Select a Linear takeoff item before measuring a path.".to_owned();
                    return;
                }
                self.push_pending_point(point);
                self.status = format!(
                    "Linear path: {} point(s). Press W or choose Finish path when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Area => {
                if !self.ensure_takeoff_item_for_tool(ToolMode::Area) {
                    self.status = "Open a PDF drawing before measuring an area takeoff.".to_owned();
                    return;
                }
                if !matches!(
                    self.active_item_kind(),
                    Some(TakeoffKind::Area | TakeoffKind::Volume)
                ) {
                    self.status = "Select an Area or Volume takeoff item before drawing a polygon."
                        .to_owned();
                    return;
                }
                self.push_pending_point(point);
                self.status = format!(
                    "Area: {} point(s) placed. Press W or choose Finish area when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Perimeter => {
                if !self.ensure_takeoff_item_for_tool(ToolMode::Perimeter) {
                    self.status =
                        "Open a PDF drawing before measuring a perimeter takeoff.".to_owned();
                    return;
                }
                if self.active_item_kind() != Some(TakeoffKind::Linear) {
                    self.status =
                        "Select a Linear takeoff item before measuring a perimeter.".to_owned();
                    return;
                }
                self.push_pending_point(point);
                self.status = format!(
                    "Perimeter: {} point(s). Press W or choose Finish perimeter when complete.",
                    self.pending_points.len()
                );
            }
            ToolMode::Dimension => match self.pending_points.len() {
                0 => {
                    self.pending_points.push(point);
                    self.status = "Dimension: select the second measurement endpoint.".to_owned();
                }
                1 => {
                    let start = self.pending_points[0];
                    if start.distance_to(point) <= f64::EPSILON {
                        self.status = "Choose a second endpoint away from the first.".to_owned();
                        return;
                    }
                    self.pending_points.push(point);
                    self.status =
                        "Dimension: move the cursor and click to place the dimension line."
                            .to_owned();
                }
                _ => {
                    let start = self.pending_points[0];
                    let end = self.pending_points[1];
                    let Some(offset) = dimension_offset(start, end, point) else {
                        self.status =
                            "Place the dimension line to either side of the measured points."
                                .to_owned();
                        return;
                    };
                    self.pending_points.clear();
                    self.add_markup(PageMarkupGeometry::Dimension { start, end, offset });
                }
            },
            ToolMode::RevisionCloud => {
                if self.pending_points.is_empty() {
                    self.pending_points.push(point);
                    self.status =
                        "Revision cloud: click the opposite corner of the cloud.".to_owned();
                } else {
                    let first = self.pending_points[0];
                    self.pending_points.clear();
                    self.pending_arc_points.clear();
                    self.mark_next_point_as_arc = false;
                    self.add_markup(PageMarkupGeometry::RevisionCloud {
                        bounds: MarkupBounds::from_corners(first, point),
                    });
                }
            }
            ToolMode::Pen => {}
            ToolMode::Count => {
                if !self.ensure_takeoff_item_for_tool(ToolMode::Count) {
                    self.status = "Open a PDF drawing before placing count markers.".to_owned();
                    return;
                }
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
            self.cancel_element_drag();
            self.active_drawing_id = Some(drawing_id);
            self.active_page = page_index;
            self.scale_preset = ScalePreset::Custom;
            self.prepare_page_texture_for_active_page();
            self.pending_points.clear();
            self.pending_arc_points.clear();
            self.mark_next_point_as_arc = false;
            self.pen_ignore_until_release = false;
            self.last_cursor_page = None;
            self.selected_measurement_id = None;
            self.selected_markup_id = None;
            self.selected_vertex = None;
            self.add_vector_point_mode = false;
            self.active_drag = None;
        }
    }

    fn copy_page_markups(&mut self, drawing_id: Uuid, page_index: usize) {
        self.page_clipboard = self
            .project
            .measurements
            .iter()
            .filter(|m| m.drawing_id == drawing_id && m.page_index == page_index)
            .cloned()
            .collect();
        self.markup_clipboard = self
            .project
            .markups
            .iter()
            .filter(|m| m.drawing_id == drawing_id && m.page_index == page_index)
            .cloned()
            .collect();
        self.status = format!(
            "Copied {} takeoff measurement(s) and {} drawing markup(s).",
            self.page_clipboard.len(),
            self.markup_clipboard.len()
        );
    }

    fn paste_page_markups(&mut self, drawing_id: Uuid, page_index: usize) {
        if self.page_clipboard.is_empty() && self.markup_clipboard.is_empty() {
            self.status = "The page clipboard is empty. Copy page markups first.".to_owned();
            return;
        }

        let mut pasted_measurements = 0usize;
        for mut measurement in self.page_clipboard.clone() {
            measurement.id = Uuid::new_v4();
            measurement.drawing_id = drawing_id;
            measurement.page_index = page_index;
            self.project.add_measurement(measurement.clone());
            self.undo_stack
                .push(ProjectHistory::MeasurementAdded(measurement));
            pasted_measurements += 1;
        }
        let mut pasted_markups = 0usize;
        for mut markup in self.markup_clipboard.clone() {
            markup.id = Uuid::new_v4();
            markup.drawing_id = drawing_id;
            markup.page_index = page_index;
            self.project.add_markup(markup.clone());
            self.undo_stack.push(ProjectHistory::MarkupAdded(markup));
            pasted_markups += 1;
        }
        self.redo_stack.clear();
        self.status = format!(
            "Pasted {pasted_measurements} takeoff measurement(s) and {pasted_markups} drawing markup(s). Use Undo to remove them."
        );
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
                    .push(ProjectHistory::MeasurementRemoved(measurement));
            }
        }
        if self
            .selected_measurement_id
            .is_some_and(|selected| ids.contains(&selected))
        {
            self.selected_measurement_id = None;
        }
        let markup_ids: Vec<Uuid> = self
            .project
            .markups
            .iter()
            .filter(|m| m.drawing_id == drawing_id && m.page_index == page_index)
            .map(|m| m.id)
            .collect();
        for id in &markup_ids {
            if let Some(markup) = self.remove_markup_by_id(*id) {
                self.undo_stack.push(ProjectHistory::MarkupRemoved(markup));
            }
        }
        self.redo_stack.clear();
        self.status = format!(
            "Cleared {} takeoff measurement(s) and {} drawing markup(s). Use Undo to restore them.",
            ids.len(),
            markup_ids.len()
        );
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        if self.show_recovery_prompt && !self.recovery_candidates.is_empty() {
            let candidate = self.recovery_candidates[0].clone();
            let snapshot = load_recovery_snapshot(&candidate);
            let mut restore = false;
            let mut discard = false;
            egui::Window::new("Project recovery available")
                .id(egui::Id::unique("project_recovery_prompt"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    match &snapshot {
                        Ok(snapshot) => {
                            ui.label(format!("A recovery snapshot is available for ‘{}’. ", snapshot.project.name));
                            ui.label(format!("Last project edit: {}", snapshot.project.modified_at));
                            ui.label(format!("Recovery copy created: {}", snapshot.snapshot_at));
                            ui.label("Restoring loads the recovery copy in memory; it does not overwrite the saved .plan file.");
                            ui.horizontal(|ui| {
                                if ui.button("Restore recovery copy").clicked() { restore = true; }
                                if ui.button("Discard recovery copy").clicked() { discard = true; }
                            });
                        }
                        Err(error) => {
                            ui.label(format!("This recovery file cannot be loaded: {error}"));
                            if ui.button("Discard invalid recovery file").clicked() { discard = true; }
                        }
                    }
                });
            if restore {
                self.restore_recovery_candidate(&candidate);
            } else if discard {
                let _ = remove_recovery_snapshot(&candidate);
                self.recovery_candidates.remove(0);
                self.show_recovery_prompt = !self.recovery_candidates.is_empty();
            }
        }
        if self.confirm_new_project {
            let mut create_project = false;
            let mut cancel = false;
            egui::Window::new("Create a new project?")
                .id(egui::Id::unique("confirm_new_project"))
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
                .id(egui::Id::unique("rename_page"))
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
        log_pdf_import_stage("thumbnail requested", format!("page={}", page_index + 1));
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
        // During key capture the selected key must not trigger an application
        // action in the same frame.
        if self.key_binding_capture.is_some()
            || self.show_key_bindings_window
            || ctx.egui_wants_keyboard_input()
            || self.confirm_new_project
            || self.show_recovery_prompt
            || self.rename_page.is_some()
        {
            return;
        }

        let shortcuts = ctx.input(|input| {
            self.key_bindings
                .iter()
                .filter_map(|(action, binding)| {
                    binding
                        .as_ref()
                        .filter(|binding| binding.matches_input(input))
                        .map(|_| *action)
                })
                .collect::<HashSet<_>>()
        });
        let pressed = |action| shortcuts.contains(&action);

        let new_project = pressed(ShortcutAction::NewProject);
        let open_project = pressed(ShortcutAction::OpenProject);
        let save_project = pressed(ShortcutAction::SaveProject);
        let undo = pressed(ShortcutAction::Undo);
        let redo = pressed(ShortcutAction::Redo) || pressed(ShortcutAction::RedoAlternate);
        let delete = pressed(ShortcutAction::Delete);
        let copy = pressed(ShortcutAction::Copy);
        let cut = pressed(ShortcutAction::Cut);
        let paste = pressed(ShortcutAction::Paste);
        let escape = pressed(ShortcutAction::EscapeToSelect);
        let previous_page = pressed(ShortcutAction::PreviousPage);
        let next_page = pressed(ShortcutAction::NextPage);
        let fit_page = pressed(ShortcutAction::FitPage);
        let select_tool = pressed(ShortcutAction::SelectTool);
        let calibrate_tool = pressed(ShortcutAction::CalibrateTool);
        let linear_tool = pressed(ShortcutAction::LinearTool);
        let area_tool = pressed(ShortcutAction::AreaTool)
            && (!matches!(
                self.mode,
                ToolMode::Length | ToolMode::Area | ToolMode::Perimeter
            ) || self.pending_points.is_empty());
        let perimeter_tool = pressed(ShortcutAction::PerimeterTool);
        let count_tool = pressed(ShortcutAction::CountTool);
        let pen_tool = pressed(ShortcutAction::PenTool);
        let cloud_tool = pressed(ShortcutAction::RevisionCloudTool);
        let finish_or_start_shortcut = pressed(ShortcutAction::FinishOrStart);
        let arc_point_shortcut = pressed(ShortcutAction::ArcPoint)
            && matches!(
                self.mode,
                ToolMode::Length | ToolMode::Area | ToolMode::Perimeter
            )
            && !self.pending_points.is_empty();
        let dimension_tool = pressed(ShortcutAction::DimensionTool);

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
        if copy {
            self.copy_selected_element();
        }
        if cut {
            self.cut_selected_element();
        }
        if paste {
            self.paste_element();
        }
        if finish_or_start_shortcut {
            self.handle_w_shortcut();
        }
        if arc_point_shortcut {
            self.mark_next_point_as_arc = true;
            self.status =
                "Arc point mode: the next placed point will be the midpoint of an arc.".to_owned();
        }
        if escape {
            self.pending_points.clear();
            self.pending_arc_points.clear();
            self.mark_next_point_as_arc = false;
            self.selected_measurement_id = None;
            self.selected_markup_id = None;
            self.selected_vertex = None;
            self.add_vector_point_mode = false;
            self.active_drag = None;
            self.pen_ignore_until_release = false;
            self.rename_page = None;
            self.mode = ToolMode::Select;
            self.status = "Command cancelled; Pan/Selection tool active.".to_owned();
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
        } else if pen_tool {
            Some(ToolMode::Pen)
        } else if cloud_tool {
            Some(ToolMode::RevisionCloud)
        } else if dimension_tool {
            Some(ToolMode::Dimension)
        } else {
            None
        };
        if let Some(mode) = requested_mode
            && mode != self.mode
        {
            self.mode = mode;
            self.pending_points.clear();
            self.pending_arc_points.clear();
            self.mark_next_point_as_arc = false;
            self.pen_ignore_until_release = false;
            self.cancel_element_drag();
            self.add_vector_point_mode = false;
        }
    }

    fn active_page_dimensions_points(&self) -> Option<(f64, f64)> {
        let drawing = self.active_drawing()?;
        let plan_page = drawing.page(self.active_page)?;
        if let (Some(width), Some(height)) =
            (plan_page.page_width_points, plan_page.page_height_points)
        {
            return Some((width, height));
        }
        let pdfium = self.pdfium.as_ref()?;
        let _pdfium_guard = pdfium_api_lock();
        let document = pdfium.load_pdf_from_file(&drawing.source_path, None).ok()?;
        let page = document.pages().get(self.active_page as _).ok()?;
        Some((page.width().value as f64, page.height().value as f64))
    }

    fn apply_standard_scale(&mut self, preset: ScalePreset) {
        let Some(feet_per_paper_inch) = preset.feet_per_paper_inch() else {
            return;
        };
        if !self.scale_apply_x && !self.scale_apply_y {
            self.status = "Select X, Y, or both axes before applying a scale.".to_owned();
            return;
        }
        let Some((page_width_points, page_height_points)) = self.active_page_dimensions_points()
        else {
            self.status =
                "Standard scale unavailable: PDF page dimensions could not be read.".to_owned();
            return;
        };
        let Some(logical_size) = self.page_texture.as_ref().map(|cache| cache.logical_size) else {
            self.status = "Render the active PDF page before applying its scale.".to_owned();
            return;
        };
        let standard_x =
            page_width_points / logical_size[0].max(1) as f64 / 72.0 * feet_per_paper_inch * 0.3048;
        let standard_y = page_height_points / logical_size[1].max(1) as f64 / 72.0
            * feet_per_paper_inch
            * 0.3048;
        let old = self
            .active_drawing()
            .and_then(|d| d.page(self.active_page))
            .and_then(|p| p.scale);
        let x_mpp = if self.scale_apply_x {
            standard_x
        } else {
            old.map(PageScale::meters_per_pixel_x).unwrap_or(standard_x)
        };
        let y_mpp = if self.scale_apply_y {
            standard_y
        } else {
            old.map(PageScale::meters_per_pixel_y).unwrap_or(standard_y)
        };
        let scale = match PageScale::from_axis_meters_per_pixel(x_mpp, y_mpp) {
            Ok(scale) => scale,
            Err(error) => {
                self.status = format!("Could not apply standard scale: {error}");
                return;
            }
        };
        if let Some(drawing) = self
            .project
            .drawings
            .iter_mut()
            .find(|d| Some(d.id) == self.active_drawing_id)
            && let Some(page) = drawing.page_mut(self.active_page)
        {
            page.scale = Some(scale);
            self.project.touch();
            self.status = format!("Applied {} to the active page.", preset.label());
        }
    }

    fn ensure_page_texture(&mut self, _ctx: &egui::Context) {
        let Some((drawing_id, source_path, drawing_title)) = self.active_drawing().map(|drawing| {
            (
                drawing.id,
                drawing.source_path.clone(),
                drawing.title.clone(),
            )
        }) else {
            self.clear_page_texture_caches();
            return;
        };
        let key = format!("{}:{}:{}", drawing_id, self.active_page, source_path);
        self.select_page_texture(&key);
        if self
            .page_texture
            .as_ref()
            .is_some_and(|cache| cache.key == key)
        {
            return;
        }

        let path = PathBuf::from(source_path);
        match render_pdf_page_svg(&path, self.active_page) {
            Ok((svg_size, svg_tree)) => {
                // Preserve the legacy logical page extent used by .plan
                // measurements and calibration. SVG page coordinates are
                // mapped into this stable aspect-ratio-equivalent extent.
                let scale = (BASE_PDF_RENDER_WIDTH as f64 / svg_size[0]).min(2200.0 / svg_size[1]);
                let logical_size = [
                    (svg_size[0] * scale).round().max(1.0) as usize,
                    (svg_size[1] * scale).round().max(1.0) as usize,
                ];
                let svg_size = svg_tree.size();
                let logical_scale = [
                    logical_size[0] as f64 / f64::from(svg_size.width()),
                    logical_size[1] as f64 / f64::from(svg_size.height()),
                ];
                let (render_tx, render_rx, snap_rx) =
                    spawn_vector_render_worker(svg_tree, logical_scale);
                self.page_texture = Some(TextureCache {
                    key,
                    render_tx,
                    render_rx,
                    snap_rx,
                    snap_index: None,
                    tile_textures: HashMap::new(),
                    tile_lru: VecDeque::new(),
                    requested_tiles: HashSet::new(),
                    last_visible_tiles: Vec::new(),
                    fallback_tiles: Vec::new(),
                    logical_size,
                    svg_width: svg_size.width(),
                    svg_height: svg_size.height(),
                    last_view_zoom: 1.0,
                    last_view_offset: Vec2::ZERO,
                });
                self.status = format!(
                    "Viewing {drawing_title}, page {}. Vector PDF scene loaded.",
                    self.active_page + 1
                );
            }
            Err(error) => {
                self.page_texture = None;
                self.status = format!("Could not build vector PDF page: {error}");
            }
        }
    }

    /// Ensure visible vector tiles are cached and upload completed results.
    /// Pan requests only newly exposed tiles; existing tiles are reused.
    fn ensure_vector_view_texture(
        &mut self,
        ctx: &egui::Context,
        viewport_rect: Rect,
        image_rect: Rect,
    ) -> Vec<VectorTileKey> {
        let pixels_per_point = ctx.pixels_per_point().max(0.5);
        let Some(cache) = self.page_texture.as_mut() else {
            return Vec::new();
        };
        if cache.snap_index.is_none() {
            match cache.snap_rx.try_recv() {
                Ok(index) => cache.snap_index = Some(index),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(40));
                }
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
        }

        // usvg dimensions are CSS pixels. Quarter-octave buckets reduce
        // rerendering during small wheel movements; cached tiles are linearly
        // resampled until the view crosses into the next bucket.
        let scale = image_rect.width() * pixels_per_point / cache.svg_width.max(1.0);
        let scale_bucket = vector_tile_scale_bucket(scale);
        let bucket_scale = 2.0_f32.powf(scale_bucket as f32 / 8.0);
        let tile_svg_span = VECTOR_TILE_SIZE as f32 / bucket_scale;

        let visible_left =
            ((viewport_rect.min.x - image_rect.min.x) * pixels_per_point / scale).max(0.0);
        let visible_top =
            ((viewport_rect.min.y - image_rect.min.y) * pixels_per_point / scale).max(0.0);
        let visible_right = ((viewport_rect.max.x - image_rect.min.x) * pixels_per_point / scale)
            .min(cache.svg_width);
        let visible_bottom = ((viewport_rect.max.y - image_rect.min.y) * pixels_per_point / scale)
            .min(cache.svg_height);
        if visible_right <= visible_left || visible_bottom <= visible_top {
            if !cache.last_visible_tiles.is_empty() {
                cache.last_visible_tiles.clear();
                cache.fallback_tiles.clear();
                cache.requested_tiles.clear();
                // An empty request tells the worker to discard any tiles queued
                // for a region that has moved entirely outside the viewport.
                let _ = cache
                    .render_tx
                    .send(VectorTileRequest { tiles: Vec::new() });
            }
            return Vec::new();
        }

        let max_tile_x = ((cache.svg_width / tile_svg_span).ceil() as i32 - 1).max(0);
        let max_tile_y = ((cache.svg_height / tile_svg_span).ceil() as i32 - 1).max(0);
        let min_tile_x = (visible_left / tile_svg_span).floor() as i32;
        let min_tile_y = (visible_top / tile_svg_span).floor() as i32;
        let max_visible_x = ((visible_right - f32::EPSILON) / tile_svg_span).floor() as i32;
        let max_visible_y = ((visible_bottom - f32::EPSILON) / tile_svg_span).floor() as i32;

        let mut visible_tiles = Vec::new();
        for y in min_tile_y.max(0)..=max_visible_y.min(max_tile_y) {
            for x in min_tile_x.max(0)..=max_visible_x.min(max_tile_x) {
                visible_tiles.push(VectorTileKey { scale_bucket, x, y });
            }
        }
        let center_tile_x = (visible_left + visible_right) * 0.5 / tile_svg_span;
        let center_tile_y = (visible_top + visible_bottom) * 0.5 / tile_svg_span;
        prioritize_tiles_near_center(&mut visible_tiles, center_tile_x, center_tile_y);

        // Completed off-screen tiles are retained in the CPU cache and can
        // be uploaded again if the user pans back into that region.
        while let Ok(result) = cache.render_rx.try_recv() {
            cache.requested_tiles.remove(&result.key);
            if !cache.tile_textures.contains_key(&result.key) {
                let image = egui::ColorImage::from_rgba_premultiplied(
                    [VECTOR_TILE_PIXELS as usize, VECTOR_TILE_PIXELS as usize],
                    result.pixels.as_slice(),
                );
                let name = format!(
                    "pdf-vector-tile-{}-{}-{}-{}",
                    cache.key, result.key.scale_bucket, result.key.x, result.key.y
                );
                let texture = ctx.load_texture(name, image, TextureOptions::LINEAR);
                cache.tile_textures.insert(result.key, texture);
                cache.tile_lru.push_back(result.key);
            }
        }

        // Promote the previous visible set only when it is fully available.
        // Keep it as a temporary preview until every tile for the new viewport
        // has arrived, so changing zoom buckets never blanks the drawing.
        if !same_tile_set(&cache.last_visible_tiles, &visible_tiles)
            && !cache.last_visible_tiles.is_empty()
            && cache
                .last_visible_tiles
                .iter()
                .all(|key| cache.tile_textures.contains_key(key))
        {
            cache.fallback_tiles = cache.last_visible_tiles.clone();
        }
        if visible_tiles
            .iter()
            .all(|key| cache.tile_textures.contains_key(key))
        {
            cache.fallback_tiles.clear();
        }

        // Touch current and fallback textures before eviction. Both sets are
        // protected until the new viewport is completely rendered.
        for key in cache.fallback_tiles.iter().chain(visible_tiles.iter()) {
            if cache.tile_textures.contains_key(key) {
                if let Some(index) = cache.tile_lru.iter().position(|candidate| candidate == key) {
                    let _ = cache.tile_lru.remove(index);
                }
                cache.tile_lru.push_back(*key);
            }
        }
        let mut protected_set: HashSet<VectorTileKey> = visible_tiles.iter().copied().collect();
        protected_set.extend(cache.fallback_tiles.iter().copied());

        // Retain twelve off-screen textures in addition to the current and
        // fallback visible sets. This avoids evicting the preview during zoom.
        let gpu_tile_limit = protected_set.len().saturating_add(VECTOR_GPU_TILE_LIMIT);
        while cache.tile_textures.len() > gpu_tile_limit {
            let Some(index) = cache
                .tile_lru
                .iter()
                .position(|key| !protected_set.contains(key))
            else {
                break;
            };
            if let Some(key) = cache.tile_lru.remove(index) {
                cache.tile_textures.remove(&key);
            }
        }

        // Send a complete viewport request only when the visible set changes.
        // Even an empty missing set is meaningful: it cancels queued work for
        // a prior view that is no longer needed.
        if !same_tile_set(&cache.last_visible_tiles, &visible_tiles) {
            cache.last_visible_tiles = visible_tiles.clone();
            let missing: Vec<VectorTileKey> = visible_tiles
                .iter()
                .copied()
                .filter(|key| !cache.tile_textures.contains_key(key))
                .collect();
            if cache
                .render_tx
                .send(VectorTileRequest {
                    tiles: missing.clone(),
                })
                .is_ok()
            {
                cache.requested_tiles = missing.into_iter().collect();
            } else {
                self.status = "The PDF vector tile worker stopped unexpectedly.".to_owned();
            }
        }
        if !cache.requested_tiles.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        visible_tiles
    }

    fn show_top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("New project…").clicked() {
                        self.confirm_new_project = true;
                        ui.close();
                    }
                    if ui.button("Open project…").clicked() {
                        self.open_project_dialog();
                        ui.close();
                    }
                    if ui.button("Save").clicked() {
                        self.save_project();
                        ui.close();
                    }
                    if ui.button("Save As…").clicked() {
                        self.save_project_dialog();
                        ui.close();
                    }
                    if ui.button("Import portable bundle…").clicked() {
                        self.import_project_bundle_dialog();
                        ui.close();
                    }
                    if ui.button("Export portable bundle…").clicked() {
                        self.export_project_bundle_dialog();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Import PDF…").clicked() {
                        self.import_pdf_dialog();
                        ui.close();
                    }
                    if ui.button("Export takeoff schedule (CSV)…").clicked() {
                        self.export_takeoff_csv_dialog();
                        ui.close();
                    }
                    if ui.button("Export estimate workbook (Excel)…").clicked() {
                        self.export_takeoff_xlsx_dialog();
                        ui.close();
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(!self.undo_stack.is_empty(), egui::Button::new("Undo"))
                        .clicked()
                    {
                        self.undo();
                        ui.close();
                    }
                    if ui
                        .add_enabled(!self.redo_stack.is_empty(), egui::Button::new("Redo"))
                        .clicked()
                    {
                        self.redo();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(self.has_selected_element(), egui::Button::new("Cut"))
                        .clicked()
                    {
                        self.cut_selected_element();
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.has_selected_element(), egui::Button::new("Copy"))
                        .clicked()
                    {
                        self.copy_selected_element();
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.element_clipboard.is_some(), egui::Button::new("Paste"))
                        .clicked()
                    {
                        self.paste_element();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(self.has_selected_element(), egui::Button::new("Delete"))
                        .clicked()
                    {
                        self.delete_selected_measurement();
                        ui.close();
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.label("Top toolbar buttons");
                    ui.separator();
                    ui.checkbox(&mut self.show_tool_buttons, "Drawing tools");
                    ui.checkbox(
                        &mut self.show_finish_buttons,
                        "Finish / undo-point controls",
                    );
                    ui.checkbox(
                        &mut self.show_edit_buttons,
                        "Selection and point-edit controls",
                    );
                    ui.checkbox(&mut self.show_scale_controls, "Page scale controls");
                    ui.checkbox(&mut self.show_markup_controls, "Markup controls");
                    ui.checkbox(
                        &mut self.show_navigation_controls,
                        "Fit page and zoom controls",
                    );
                });
                ui.menu_button("Preferences", |ui| {
                    ui.label("Recovery");
                    let mut recovery_changed = ui
                        .checkbox(
                            &mut self.recovery_settings.autosave_enabled,
                            "Enable automatic recovery snapshots",
                        )
                        .changed();
                    ui.add_enabled_ui(self.recovery_settings.autosave_enabled, |ui| {
                        egui::ComboBox::from_id_salt("recovery_autosave_interval")
                            .selected_text(format!(
                                "{} seconds",
                                self.recovery_settings.debounce_seconds
                            ))
                            .show_ui(ui, |ui| {
                                for seconds in [2_u64, 5, 10, 30, 60] {
                                    recovery_changed |= ui
                                        .selectable_value(
                                            &mut self.recovery_settings.debounce_seconds,
                                            seconds,
                                            format!("{seconds} seconds"),
                                        )
                                        .changed();
                                }
                            });
                    });
                    if recovery_changed {
                        self.persist_recovery_settings();
                        self.recovery_dirty_since = None;
                    }
                    ui.label(format!(
                        "Recovery snapshots available: {}",
                        self.recovery_candidates.len()
                    ));
                    if let Some(directory) = self.recovery_directory.as_ref() {
                        ui.label(format!("Recovery folder: {}", directory.display()));
                    } else {
                        ui.colored_label(
                            Color32::YELLOW,
                            "Recovery folder unavailable on this system.",
                        );
                    }
                    if ui.button("Keyboard shortcuts...").clicked() {
                        self.show_key_bindings_window = true;
                        ui.close();
                    }
                    ui.separator();
                    ui.label("Appearance");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.theme_mode, ThemeMode::Dark, "Dark");
                        ui.radio_value(&mut self.theme_mode, ThemeMode::Light, "Light");
                    });
                    ui.ctx().set_visuals(self.theme_mode.visuals());
                    ui.separator();
                    ui.label("Quantity display units");
                    ui.separator();
                    ui.radio_value(&mut self.unit_system, UnitSystem::Metric, "Metric");
                    ui.radio_value(&mut self.unit_system, UnitSystem::Imperial, "Imperial");
                    ui.separator();
                    ui.checkbox(
                        &mut self.show_orthogonal_crosshairs,
                        "Show orthogonal crosshairs",
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Crosshair color");
                        // Keep this selector inline: egui's color-edit popup is nested inside
                        // the Preferences menu and dismisses the parent menu on Windows.
                        for (label, rgb) in [
                            ("White", [255, 255, 255]),
                            ("Black", [20, 20, 20]),
                            ("Red", [235, 55, 55]),
                            ("Orange", [245, 145, 35]),
                            ("Yellow", [245, 220, 55]),
                            ("Green", [45, 190, 95]),
                            ("Cyan", [45, 195, 220]),
                            ("Blue", [55, 115, 235]),
                            ("Purple", [165, 90, 210]),
                        ] {
                            let selected = self.crosshair_color == rgb;
                            let button = egui::Button::new(" ")
                                .min_size(Vec2::splat(18.0))
                                .fill(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
                                .stroke(Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected {
                                        Color32::WHITE
                                    } else {
                                        Color32::GRAY
                                    },
                                ));
                            if ui.add(button).on_hover_text(label).clicked() {
                                self.crosshair_color = rgb;
                            }
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut self.crosshair_line_weight, 0.5..=5.0)
                            .text("Crosshair line weight"),
                    );
                    ui.separator();
                    ui.label("Cursor type");
                    for cursor in [
                        CursorType::Arrow,
                        CursorType::Crosshair,
                        CursorType::Hand,
                        CursorType::Move,
                        CursorType::Text,
                    ] {
                        ui.radio_value(&mut self.cursor_type, cursor, cursor.label());
                    }
                });
                ui.separator();
                ui.label(&self.project.name);
                ui.separator();
                ui.label(&self.status);
            });
        });
    }

    fn show_drawings_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.drawings_panel_floating {
            let viewport_id = egui::ViewportId::from_hash_of("plancrawler_floating_drawings_panel");
            let builder = egui::ViewportBuilder::default()
                .with_title("PlanCrawler — Drawings")
                .with_inner_size([340.0, 620.0])
                .with_min_inner_size([260.0, 300.0])
                .with_resizable(true);
            let should_dock =
                ctx.show_viewport_immediate(viewport_id, builder, |ui, viewport_class| {
                    let mut dock_requested = false;
                    let close_requested = ui.input(|input| input.viewport().close_requested());
                    let mut show_contents = |ui: &mut egui::Ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Drawings");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if dock_button(ui) {
                                        dock_requested = true;
                                    }
                                },
                            );
                        });
                        ui.separator();
                        self.show_drawings_panel_contents(ui);
                    };
                    if viewport_class == egui::ViewportClass::EmbeddedWindow {
                        egui::Window::new("Drawings")
                            .id(egui::Id::unique("embedded_floating_drawings_panel"))
                            .show(ui.ctx(), |ui| show_contents(ui));
                    } else {
                        egui::CentralPanel::default().show(ui, |ui| show_contents(ui));
                    }
                    dock_requested || close_requested
                });
            if should_dock {
                self.drawings_panel_floating = false;
            }
        } else {
            egui::Panel::left("drawings_panel")
                .default_size(255.0)
                .resizable(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Drawings");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if float_button(ui, "Open Drawings in a separate native window.") {
                                self.drawings_panel_floating = true;
                            }
                        });
                    });
                    ui.separator();
                    self.show_drawings_panel_contents(ui);
                });
        }
    }

    fn show_drawings_panel_contents(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.show_page_list, "List PDF pages");
        ui.separator();

        let drawings: Vec<DrawingPanelEntry> = self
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
                let source_exists = Path::new(&source_path).is_file();
                ui.horizontal(|ui| {
                    ui.small(if source_exists {
                        "PDF linked"
                    } else {
                        "PDF missing"
                    });
                    if !source_exists && ui.button("Relink PDF").clicked() {
                        self.relink_drawing_source(drawing_id);
                    }
                });

                if self.show_page_list {
                    ui.indent(("drawing_pages", drawing_id), |ui| {
                        for (page_index, page_title) in &pages {
                            let selected = selected_drawing && self.active_page == *page_index;
                            let thumbnail_size = Vec2::new(58.0, 76.0);
                            let row_area = ui.available_rect_before_wrap();
                            let thumbnail_visible = ui
                                .clip_rect()
                                .intersects(Rect::from_min_size(row_area.min, thumbnail_size));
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
                                    ui.add(egui::Image::new((texture.id(), thumbnail_size)));
                                } else {
                                    let (rect, _) =
                                        ui.allocate_exact_size(thumbnail_size, Sense::hover());
                                    ui.painter().rect_filled(rect, 2.0, Color32::from_gray(65));
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        "PDF",
                                        egui::FontId::proportional(11.0),
                                        Color32::LIGHT_GRAY,
                                    );
                                }

                                let label = format!("{:02}  {}", page_index + 1, page_title);
                                let response = ui.selectable_label(selected, label);
                                if response.clicked() || response.secondary_clicked() {
                                    self.activate_page(drawing_id, *page_index);
                                }
                                response
                                    .on_hover_text(
                                        "Click to open this page. Right-click for page actions.",
                                    )
                                    .context_menu(|ui| {
                                        ui.label("Takeoff markups");
                                        if ui.button("Rename").clicked() {
                                            self.rename_page =
                                                Some((drawing_id, *page_index, page_title.clone()));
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
                                        if ui.button("Clear page markups").clicked() {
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
                        ui.label(format!("Page {} of {}", self.active_page + 1, page_count));
                        if ui
                            .add_enabled(self.active_page + 1 < page_count, egui::Button::new("▶"))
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
    }

    fn show_object_style_editor(&mut self, ui: &mut egui::Ui) {
        let selected_measurement = self.selected_measurement_id;
        let selected_markup = self.selected_markup_id;

        if let Some(id) = selected_measurement
            && let Some(before) = self
                .project
                .measurements
                .iter()
                .find(|measurement| measurement.id == id)
                .cloned()
        {
            let fallback = self
                .project
                .takeoff_items
                .iter()
                .find(|item| item.id == before.takeoff_item_id)
                .map(|item| item.color)
                .unwrap_or([40, 160, 220]);
            let mut after = before.clone();
            ui.separator();
            ui.heading("Object appearance");
            ui.small("Applies only to the selected measurement.");
            edit_object_style(ui, &mut after.style, fallback);
            if after.style != before.style {
                self.replace_measurement(after.clone());
                self.undo_stack
                    .push(ProjectHistory::MeasurementEdited { before, after });
                self.redo_stack.clear();
            }
            return;
        }

        if let Some(id) = selected_markup
            && let Some(before) = self
                .project
                .markups
                .iter()
                .find(|markup| markup.id == id)
                .cloned()
        {
            let mut after = before.clone();
            ui.separator();
            ui.heading("Object appearance");
            ui.small("Applies only to the selected markup.");
            edit_object_style(ui, &mut after.style, before.color);
            if after.style != before.style {
                after.color = after.style.line_color.unwrap_or(after.color);
                after.stroke_width = after.style.line_weight;
                self.replace_markup(after.clone());
                self.undo_stack
                    .push(ProjectHistory::MarkupEdited { before, after });
                self.redo_stack.clear();
            }
            return;
        }

        ui.separator();
        ui.heading("Object appearance");
        ui.label("Select a measurement or markup to edit its appearance.");
    }

    fn show_right_dock(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::right("right_dock")
            .default_size(300.0)
            .resizable(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut drop_target = None;
                    for (index, tab) in self.right_dock_tabs.clone().iter().copied().enumerate() {
                        let selected = self.active_right_dock_tab == tab;
                        let response = tab_button(ui, tab.title(), selected);
                        if response.clicked() {
                            self.active_right_dock_tab = tab;
                        }
                        if response.drag_started() {
                            self.dragged_right_dock_tab = Some(tab);
                        }
                        if response.hovered()
                            && self.dragged_right_dock_tab.is_some()
                            && ctx.input(|input| input.pointer.any_released())
                        {
                            drop_target = Some(index);
                        }
                    }

                    if float_button(ui, "Move the active panel into a separate floating window.") {
                        let tab = self.active_right_dock_tab;
                        if let Some(index) =
                            self.right_dock_tabs.iter().position(|item| *item == tab)
                        {
                            self.right_dock_tabs.remove(index);
                            if !self.floating_right_dock_tabs.contains(&tab) {
                                self.floating_right_dock_tabs.push(tab);
                            }
                            if let Some(next) = self.right_dock_tabs.first().copied() {
                                self.active_right_dock_tab = next;
                            }
                        }
                    }

                    if let (Some(dragged), Some(target)) =
                        (self.dragged_right_dock_tab, drop_target)
                    {
                        if self.right_dock_tabs.contains(&dragged) {
                            reorder_tab(&mut self.right_dock_tabs, dragged, target);
                        }
                        self.dragged_right_dock_tab = None;
                    } else if ctx.input(|input| input.pointer.any_released()) {
                        self.dragged_right_dock_tab = None;
                    }
                });

                ui.separator();
                let active_tab = self
                    .right_dock_tabs
                    .iter()
                    .find(|tab| **tab == self.active_right_dock_tab)
                    .copied();
                match active_tab {
                    Some(RightDockTab::TakeoffItems) => self.show_takeoff_panel_contents(ui),
                    Some(RightDockTab::Properties) => self.show_properties_panel_contents(ui),
                    None => {
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                "All right-side panels are floating. Use their Dock button to return them here.",
                            );
                        });
                    }
                }
            });

        self.show_floating_right_dock_panels(&ctx);
    }

    fn show_floating_right_dock_panels(&mut self, ctx: &egui::Context) {
        let floating = self.floating_right_dock_tabs.clone();
        let mut redock = Vec::new();

        for tab in floating {
            let viewport_id = egui::ViewportId::from_hash_of(("plancrawler_floating_panel", tab));
            let builder = egui::ViewportBuilder::default()
                .with_title(format!("PlanCrawler — {}", tab.title()))
                .with_inner_size([360.0, 560.0])
                .with_min_inner_size([280.0, 240.0])
                .with_resizable(true);

            let should_dock =
                ctx.show_viewport_immediate(viewport_id, builder, |ui, viewport_class| {
                    let mut dock_requested = false;
                    let close_requested = ui.input(|input| input.viewport().close_requested());

                    let mut show_contents = |ui: &mut egui::Ui| {
                        ui.horizontal(|ui| {
                            ui.heading(tab.title());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("Dock").clicked() {
                                        dock_requested = true;
                                    }
                                },
                            );
                        });
                        ui.separator();
                        match tab {
                            RightDockTab::TakeoffItems => self.show_takeoff_panel_contents(ui),
                            RightDockTab::Properties => self.show_properties_panel_contents(ui),
                        }
                    };

                    if viewport_class == egui::ViewportClass::EmbeddedWindow {
                        egui::Window::new(tab.title())
                            .id(egui::Id::unique(("embedded_floating_panel", tab)))
                            .show(ui.ctx(), |ui| show_contents(ui));
                    } else {
                        egui::CentralPanel::default().show(ui, |ui| show_contents(ui));
                    }

                    dock_requested || close_requested
                });

            if should_dock {
                redock.push(tab);
            }
        }

        for tab in redock {
            self.floating_right_dock_tabs.retain(|item| *item != tab);
            redock_tab(&mut self.right_dock_tabs, tab);
            self.active_right_dock_tab = tab;
        }
    }

    fn show_takeoff_panel_contents(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Takeoff items");
                if ui.button("Manage assemblies…").clicked() {
                    self.show_assembly_editor = true;
                    if self.assembly_editor_selection.is_none() {
                        self.assembly_editor_selection =
                            self.project.assemblies.first().map(|assembly| assembly.id);
                        self.assembly_editor_draft = self
                            .assembly_editor_selection
                            .and_then(|id| self.project.assemblies.iter().find(|a| a.id == id))
                            .cloned();
                    }
                }
            });
            ui.small(format!(
                "Display units: {} (Preferences)",
                self.unit_system.label()
            ));

            if self.project.assemblies.is_empty()
                && ui.button("Install standard takeoff assemblies").clicked()
            {
                for assembly in TakeoffAssembly::built_in_templates() {
                    self.project.add_assembly(assembly);
                }
            }

            let assembly_result = self.project.assembly_schedule();
            let assembly_error = assembly_result.as_ref().err().map(ToString::to_string);
            let assembly_rows = assembly_result.unwrap_or_default();
            if let Some(error) = assembly_error {
                ui.colored_label(
                    Color32::YELLOW,
                    format!("Assembly calculation error: {error}"),
                );
            }
            for row in self.project.schedule() {
                let selected = self.active_item_id == Some(row.item_id);
                let (quantity, unit) = display_quantity(row.kind, row.quantity, self.unit_system);
                let (waste_quantity, _) =
                    display_quantity(row.kind, row.waste_adjusted_quantity, self.unit_system);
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
                    for component in assembly_rows
                        .iter()
                        .filter(|component| component.item_id == row.item_id)
                    {
                        let (component_quantity, component_unit) = display_assembly_quantity(
                            component.quantity,
                            &component.unit,
                            self.unit_system,
                        );
                        let (component_waste, _) = display_assembly_quantity(
                            component.waste_adjusted_quantity,
                            &component.unit,
                            self.unit_system,
                        );
                        ui.small(format!(
                            "{}: {:.2} {} (with waste: {:.2} {})",
                            component.component_name,
                            component_quantity,
                            component_unit,
                            component_waste,
                            component_unit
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
                    ui.selectable_value(&mut self.new_item_kind, NewItemKind::Linear, "Linear");
                    ui.selectable_value(&mut self.new_item_kind, NewItemKind::Area, "Area");
                    ui.selectable_value(&mut self.new_item_kind, NewItemKind::Count, "Count");
                    ui.selectable_value(&mut self.new_item_kind, NewItemKind::Volume, "Volume");
                });
            let new_kind = self.new_item_kind.takeoff_kind();
            let new_assembly_options: Vec<(Uuid, String)> = self
                .project
                .assemblies
                .iter()
                .filter(|assembly| assembly.geometry_kind == new_kind)
                .map(|assembly| (assembly.id, assembly.name.clone()))
                .collect();
            if !new_assembly_options
                .iter()
                .any(|(id, _)| Some(*id) == self.new_item_assembly_id)
            {
                self.new_item_assembly_id = None;
            }
            let selected_new_assembly = new_assembly_options
                .iter()
                .find(|(id, _)| Some(*id) == self.new_item_assembly_id)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| "No assembly".to_owned());
            egui::ComboBox::from_label("Assembly preset")
                .selected_text(selected_new_assembly)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.new_item_assembly_id, None, "No assembly");
                    for (id, name) in &new_assembly_options {
                        ui.selectable_value(&mut self.new_item_assembly_id, Some(*id), name);
                    }
                });
            if self.new_item_kind == NewItemKind::Volume {
                ui.horizontal(|ui| {
                    ui.label("Depth (m)");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_item_depth_m).desired_width(70.0),
                    );
                });
            }
            if ui.button("Add takeoff item").clicked() {
                self.add_item();
            }

            let assembly_definitions = self.project.assemblies.clone();
            if let Some(item_id) = self.active_item_id
                && let Some(item) = self
                    .project
                    .takeoff_items
                    .iter_mut()
                    .find(|item| item.id == item_id)
            {
                ui.separator();
                ui.label(format!("Selected: {}", item.name));
                let mut item_changed = false;
                let waste_changed = ui
                    .add(egui::Slider::new(&mut item.waste_percent, 0.0..=100.0).text("Waste %"))
                    .changed();
                item_changed |= waste_changed;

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
                item_changed |= depth_changed;

                let compatible_assemblies: Vec<&TakeoffAssembly> = assembly_definitions
                    .iter()
                    .filter(|assembly| assembly.geometry_kind == item.kind)
                    .collect();
                let selected_assembly_name = item
                    .assembly_id
                    .and_then(|id| {
                        compatible_assemblies
                            .iter()
                            .find(|assembly| assembly.id == id)
                    })
                    .map(|assembly| assembly.name.clone())
                    .unwrap_or_else(|| "No assembly".to_owned());
                let mut selected_assembly_id = item.assembly_id;
                egui::ComboBox::from_label("Takeoff assembly")
                    .selected_text(selected_assembly_name)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut selected_assembly_id, None, "No assembly");
                        for assembly in &compatible_assemblies {
                            ui.selectable_value(
                                &mut selected_assembly_id,
                                Some(assembly.id),
                                &assembly.name,
                            );
                        }
                    });
                if selected_assembly_id != item.assembly_id {
                    item.assembly_id = selected_assembly_id;
                    item.assembly_parameters.clear();
                    item_changed = true;
                }

                if let Some(assembly_id) = item.assembly_id
                    && let Some(assembly) = compatible_assemblies
                        .iter()
                        .find(|assembly| assembly.id == assembly_id)
                {
                    ui.small(format!("Assembly inputs — {}", assembly.name));
                    for parameter in &assembly.parameters {
                        let mut value = item
                            .assembly_parameters
                            .get(&parameter.key)
                            .copied()
                            .unwrap_or(parameter.default_value);
                        let minimum = parameter.minimum.unwrap_or(-1_000_000.0);
                        let maximum = parameter.maximum.unwrap_or(1_000_000.0);
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", parameter.label, parameter.unit));
                            if ui
                                .add(
                                    egui::DragValue::new(&mut value)
                                        .speed(0.01)
                                        .range(minimum..=maximum),
                                )
                                .changed()
                            {
                                item.assembly_parameters
                                    .insert(parameter.key.clone(), value);
                                item_changed = true;
                            }
                        });
                    }
                    ui.small(format!(
                        "Outputs: {}",
                        assembly
                            .components
                            .iter()
                            .map(|component| format!("{} ({})", component.name, component.unit))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }

                if item_changed {
                    self.project.touch();
                }
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Selected page element");
                ui.add_enabled_ui(
                    self.selected_measurement_id.is_some() || self.selected_markup_id.is_some(),
                    |ui| {
                        if ui.button("Delete").clicked() {
                            self.delete_selected_measurement();
                        }
                    },
                );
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
        self.show_assembly_editor_window(ui.ctx());
    }

    fn show_assembly_editor_window(&mut self, ctx: &egui::Context) {
        if !self.show_assembly_editor {
            return;
        }

        let mut open = self.show_assembly_editor;
        egui::Window::new("Takeoff Assembly Editor")
            .id(egui::Id::unique("takeoff_assembly_editor"))
            .open(&mut open)
            .default_width(900.0)
            .default_height(680.0)
            .resizable(true)
            .show(ctx, |ui| self.show_assembly_editor_contents(ui));
        self.show_assembly_editor = open;
    }

    fn new_assembly_draft(kind: TakeoffKind) -> TakeoffAssembly {
        let (name, unit) = match kind {
            TakeoffKind::Linear => ("New linear assembly", "m"),
            TakeoffKind::Area => ("New area assembly", "m²"),
            TakeoffKind::Count => ("New count assembly", "ea"),
            TakeoffKind::Volume => ("New volume assembly", "m³"),
        };
        TakeoffAssembly::new(
            name,
            kind,
            Vec::new(),
            vec![AssemblyComponent {
                name: "Output".to_owned(),
                unit: unit.to_owned(),
                formula: AssemblyFormula::Quantity,
                waste_percent: 0.0,
            }],
        )
    }

    fn show_assembly_editor_contents(&mut self, ui: &mut egui::Ui) {
        let assembly_list: Vec<(Uuid, String)> = self
            .project
            .assemblies
            .iter()
            .map(|assembly| (assembly.id, assembly.name.clone()))
            .collect();

        let mut apply_clicked = false;
        let mut delete_clicked = false;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_min_width(205.0);
                ui.heading("Project assemblies");
                ui.small(format!("{} definition(s)", assembly_list.len()));
                egui::ScrollArea::vertical()
                    .id_salt("assembly_editor_list")
                    .max_height(420.0)
                    .show(ui, |ui| {
                        for (id, name) in &assembly_list {
                            if ui
                                .selectable_label(
                                    self.assembly_editor_selection == Some(*id),
                                    name,
                                )
                                .clicked()
                            {
                                self.assembly_editor_selection = Some(*id);
                                self.assembly_editor_draft = self
                                    .project
                                    .assemblies
                                    .iter()
                                    .find(|assembly| assembly.id == *id)
                                    .cloned();
                                self.confirm_delete_assembly = false;
                            }
                        }
                    });

                ui.separator();
                ui.label("New assembly");
                ui.horizontal_wrapped(|ui| {
                    for (kind, label) in [
                        (TakeoffKind::Linear, "Linear"),
                        (TakeoffKind::Area, "Area"),
                        (TakeoffKind::Count, "Count"),
                        (TakeoffKind::Volume, "Volume"),
                    ] {
                        if ui.small_button(label).clicked() {
                            let draft = Self::new_assembly_draft(kind);
                            self.assembly_editor_selection = Some(draft.id);
                            self.assembly_editor_draft = Some(draft);
                            self.confirm_delete_assembly = false;
                        }
                    }
                });

                let has_selection = self.assembly_editor_draft.is_some();
                ui.add_enabled_ui(has_selection, |ui| {
                    if ui.button("Duplicate").clicked()
                        && let Some(mut duplicate) = self.assembly_editor_draft.clone()
                    {
                        duplicate.id = Uuid::new_v4();
                        duplicate.name = format!("{} Copy", duplicate.name);
                        self.assembly_editor_selection = Some(duplicate.id);
                        self.assembly_editor_draft = Some(duplicate);
                        self.confirm_delete_assembly = false;
                    }
                    if ui.button("Delete…").clicked() {
                        self.confirm_delete_assembly = true;
                    }
                });

                if self.confirm_delete_assembly {
                    ui.group(|ui| {
                        ui.label("Delete this assembly?");
                        ui.small("Linked takeoff items will be unassigned.");
                        ui.horizontal(|ui| {
                            if ui.button("Delete").clicked() {
                                delete_clicked = true;
                            }
                            if ui.button("Cancel").clicked() {
                                self.confirm_delete_assembly = false;
                            }
                        });
                    });
                }
            });

            ui.separator();

            ui.vertical(|ui| {
                ui.set_min_width(570.0);
                egui::ScrollArea::vertical()
                    .id_salt("assembly_editor_detail")
                    .show(ui, |ui| {
                        if let Some(draft) = self.assembly_editor_draft.as_mut() {
                            ui.heading("Assembly definition");
                            ui.horizontal(|ui| {
                                ui.label("Name");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.name)
                                        .desired_width(300.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Measurement type");
                                egui::ComboBox::from_id_salt("assembly_geometry_kind")
                                    .selected_text(match draft.geometry_kind {
                                        TakeoffKind::Linear => "Linear",
                                        TakeoffKind::Area => "Area",
                                        TakeoffKind::Count => "Count",
                                        TakeoffKind::Volume => "Volume",
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut draft.geometry_kind,
                                            TakeoffKind::Linear,
                                            "Linear",
                                        );
                                        ui.selectable_value(
                                            &mut draft.geometry_kind,
                                            TakeoffKind::Area,
                                            "Area",
                                        );
                                        ui.selectable_value(
                                            &mut draft.geometry_kind,
                                            TakeoffKind::Count,
                                            "Count",
                                        );
                                        ui.selectable_value(
                                            &mut draft.geometry_kind,
                                            TakeoffKind::Volume,
                                            "Volume",
                                        );
                                    });
                            });
                            ui.small(format!("Definition ID: {}", draft.id));
                            ui.checkbox(
                                &mut draft.convert_units,
                                "Convert recognized input/output units",
                            );
                            ui.small(
                                "Parameter values and limits use each input's declared unit, then convert to SI for formulas. Recognized component units convert SI results for display and export. Unknown custom labels stay unconverted.",
                            );
                            ui.checkbox(
                                &mut draft.validate_dimensions,
                                "Validate formula dimensions",
                            );
                            ui.small(
                                "Checks known length, area, volume, mass, count, and derived units. Add/subtract require matching dimensions; multiply/divide combine them. Conversion also requires compatible recognized units.",
                            );
                            ui.separator();

                            ui.collapsing("Inputs / parameters", |ui| {
                                ui.small(
                                    "Parameters are independently overrideable per item. When unit conversion is enabled, defaults, overrides, and limits are entered in the unit shown here.",
                                );
                                let mut remove_parameter = None;
                                for index in 0..draft.parameters.len() {
                                    ui.push_id(("assembly_parameter", index), |ui| {
                                        let parameter = &mut draft.parameters[index];
                                        ui.group(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.strong(&parameter.label);
                                                ui.small(format!("Key: {}", parameter.key));
                                                if ui.small_button("Remove").clicked() {
                                                    remove_parameter = Some(index);
                                                }
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label("Label");
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut parameter.label)
                                                        .desired_width(150.0),
                                                );
                                                ui.label("Unit");
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut parameter.unit)
                                                        .desired_width(65.0),
                                                );
                                            });
                                            ui.horizontal(|ui| {
                                                ui.label("Default");
                                                ui.add(
                                                    egui::DragValue::new(&mut parameter.default_value)
                                                        .speed(0.01),
                                                );
                                                let mut has_minimum = parameter.minimum.is_some();
                                                if ui.checkbox(&mut has_minimum, "Minimum").changed() {
                                                    parameter.minimum =
                                                        has_minimum.then_some(0.0);
                                                }
                                                if let Some(minimum) = parameter.minimum.as_mut() {
                                                    ui.add(
                                                        egui::DragValue::new(minimum)
                                                            .speed(0.01)
                                                            .prefix("≥ "),
                                                    );
                                                }
                                                let mut has_maximum = parameter.maximum.is_some();
                                                if ui.checkbox(&mut has_maximum, "Maximum").changed() {
                                                    parameter.maximum =
                                                        has_maximum.then_some(10.0);
                                                }
                                                if let Some(maximum) = parameter.maximum.as_mut() {
                                                    ui.add(
                                                        egui::DragValue::new(maximum)
                                                            .speed(0.01)
                                                            .prefix("≤ "),
                                                    );
                                                }
                                            });
                                        });
                                    });
                                }
                                if let Some(index) = remove_parameter {
                                    draft.parameters.remove(index);
                                }
                                if ui.button("Add input").clicked() {
                                    let mut suffix = draft.parameters.len() + 1;
                                    let key = loop {
                                        let candidate = format!("parameter_{suffix}");
                                        if !draft.parameters.iter().any(|p| p.key == candidate) {
                                            break candidate;
                                        }
                                        suffix += 1;
                                    };
                                    draft.parameters.push(AssemblyParameter {
                                        key,
                                        label: format!("Input {suffix}"),
                                        unit: "m".to_owned(),
                                        default_value: 0.15,
                                        minimum: Some(0.0),
                                        maximum: Some(10.0),
                                    });
                                }
                            });

                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.heading("Output components");
                                if ui.button("Add component").clicked() {
                                    let unit = draft.geometry_kind.unit_label().to_owned();
                                    draft.components.push(AssemblyComponent {
                                        name: format!("Component {}", draft.components.len() + 1),
                                        unit,
                                        formula: AssemblyFormula::Quantity,
                                        waste_percent: 0.0,
                                    });
                                }
                            });
                            let formula_parameters = draft.parameters.clone();
                            let component_count = draft.components.len();
                            let mut remove_component = None;
                            let mut move_component = None;
                            for (index, component) in draft.components.iter_mut().enumerate() {
                                ui.push_id(("assembly_component", index), |ui| {
                                    ui.group(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.strong(format!("Component {}", index + 1));
                                            if ui.add_enabled(index > 0, egui::Button::new("↑")).clicked() {
                                                move_component = Some((index, index - 1));
                                            }
                                            if ui
                                                .add_enabled(
                                                    index + 1 < component_count,
                                                    egui::Button::new("↓"),
                                                )
                                                .clicked()
                                            {
                                                move_component = Some((index, index + 1));
                                            }
                                            if ui.small_button("Remove").clicked() {
                                                remove_component = Some(index);
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label("Name");
                                            ui.add(
                                                egui::TextEdit::singleline(&mut component.name)
                                                    .desired_width(170.0),
                                            );
                                            ui.label("Output unit");
                                            ui.add(
                                                egui::TextEdit::singleline(&mut component.unit)
                                                    .desired_width(75.0),
                                            );
                                            ui.label("Waste %");
                                            ui.add(
                                                egui::DragValue::new(&mut component.waste_percent)
                                                    .speed(0.1)
                                                    .range(0.0..=1000.0),
                                            );
                                        });
                                        Self::show_assembly_formula_editor(
                                            ui,
                                            &mut component.formula,
                                            &formula_parameters,
                                            egui::Id::unique(("assembly_formula", index)),
                                        );
                                    });
                                });
                            }
                            if let Some(index) = remove_component {
                                draft.components.remove(index);
                            }
                            if let Some((from, to)) = move_component
                                && to < draft.components.len()
                            {
                                draft.components.swap(from, to);
                            }

                            ui.separator();
                            ui.heading("Formula preview");
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "Sample takeoff quantity ({})",
                                    draft.geometry_kind.unit_label()
                                ));
                                ui.add(
                                    egui::DragValue::new(&mut self.assembly_preview_quantity)
                                        .speed(1.0)
                                        .range(0.0..=1_000_000_000.0),
                                );
                            });
                            match draft.evaluate(
                                self.assembly_preview_quantity,
                                &std::collections::BTreeMap::new(),
                            ) {
                                Ok(preview) => {
                                    for result in preview {
                                        ui.small(format!(
                                            "{}: {:.4} {} (with waste: {:.4} {})",
                                            result.component_name,
                                            result.quantity,
                                            result.unit,
                                            result.waste_adjusted_quantity,
                                            result.unit
                                        ));
                                    }
                                    ui.small("Preview uses the assembly's default parameter values.");
                                }
                                Err(error) => {
                                    ui.colored_label(
                                        Color32::YELLOW,
                                        format!("Preview unavailable: {error}"),
                                    );
                                }
                            }

                            ui.separator();
                            let validation_error = draft.validate().err().map(|error| error.to_string());
                            let duplicate_name = self.project.assemblies.iter().any(|existing| {
                                existing.id != draft.id
                                    && existing.name.trim().eq_ignore_ascii_case(draft.name.trim())
                            });
                            let linked_override_error = self
                                .project
                                .takeoff_items
                                .iter()
                                .filter(|item| item.assembly_id == Some(draft.id))
                                .find_map(|item| {
                                    draft
                                        .resolve_parameters(&item.assembly_parameters)
                                        .err()
                                        .map(|error| {
                                            format!(
                                                "Takeoff item '{}' has an override incompatible with this definition: {error}",
                                                item.name
                                            )
                                        })
                                });
                            let apply_error = validation_error
                                .or(linked_override_error)
                                .or_else(|| {
                                    duplicate_name.then(|| {
                                        "Another assembly already uses this name.".to_owned()
                                    })
                                });
                            if let Some(error) = &apply_error {
                                ui.colored_label(Color32::YELLOW, error);
                            } else {
                                ui.small("Changes are staged in this editor until applied.");
                            }
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        apply_error.is_none(),
                                        egui::Button::new("Apply changes"),
                                    )
                                    .clicked()
                                {
                                    apply_clicked = true;
                                }
                            });
                        } else {
                            ui.heading("Assembly definition");
                            ui.label("Select an assembly or create a new one.");
                            ui.small(
                                "Assemblies are stored in the project and can be reused by compatible takeoff items.",
                            );
                        }
                    });
            });
        });

        if delete_clicked && let Some(assembly_id) = self.assembly_editor_selection {
            self.project
                .assemblies
                .retain(|assembly| assembly.id != assembly_id);
            for item in &mut self.project.takeoff_items {
                if item.assembly_id == Some(assembly_id) {
                    item.assembly_id = None;
                    item.assembly_parameters.clear();
                }
            }
            self.project.touch();
            self.assembly_editor_selection = self.project.assemblies.first().map(|a| a.id);
            self.assembly_editor_draft = self
                .assembly_editor_selection
                .and_then(|id| self.project.assemblies.iter().find(|a| a.id == id))
                .cloned();
            self.confirm_delete_assembly = false;
            self.status = "Takeoff assembly deleted; linked items were unassigned.".to_owned();
        }

        if apply_clicked && let Some(draft) = self.assembly_editor_draft.clone() {
            if let Some(index) = self
                .project
                .assemblies
                .iter()
                .position(|assembly| assembly.id == draft.id)
            {
                let previous_kind = self.project.assemblies[index].geometry_kind;
                if previous_kind != draft.geometry_kind {
                    for item in &mut self.project.takeoff_items {
                        if item.assembly_id == Some(draft.id) {
                            item.assembly_id = None;
                            item.assembly_parameters.clear();
                        }
                    }
                }
                self.project.assemblies[index] = draft;
            } else {
                self.project.assemblies.push(draft);
            }
            self.project.touch();
            self.status = "Takeoff assembly changes applied to the project.".to_owned();
        }
    }

    fn show_assembly_formula_editor(
        ui: &mut egui::Ui,
        formula: &mut AssemblyFormula,
        parameters: &[AssemblyParameter],
        id: egui::Id,
    ) {
        let current_kind = match formula {
            AssemblyFormula::Quantity => 0,
            AssemblyFormula::Constant { .. } => 1,
            AssemblyFormula::Parameter { .. } => 2,
            AssemblyFormula::Add { .. } => 3,
            AssemblyFormula::Subtract { .. } => 4,
            AssemblyFormula::Multiply { .. } => 5,
            AssemblyFormula::Divide { .. } => 6,
        };
        let mut selected_kind = current_kind;
        ui.horizontal(|ui| {
            ui.label("Formula");
            egui::ComboBox::from_id_salt(id.with("formula_kind"))
                .selected_text(match current_kind {
                    0 => "Measured quantity",
                    1 => "Constant",
                    2 => "Input parameter",
                    3 => "Add",
                    4 => "Subtract",
                    5 => "Multiply",
                    _ => "Divide",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected_kind, 0, "Measured quantity");
                    ui.selectable_value(&mut selected_kind, 1, "Constant");
                    ui.add_enabled_ui(!parameters.is_empty(), |ui| {
                        ui.selectable_value(&mut selected_kind, 2, "Input parameter");
                    });
                    ui.separator();
                    ui.selectable_value(&mut selected_kind, 3, "Add");
                    ui.selectable_value(&mut selected_kind, 4, "Subtract");
                    ui.selectable_value(&mut selected_kind, 5, "Multiply");
                    ui.selectable_value(&mut selected_kind, 6, "Divide");
                });
        });

        if selected_kind != current_kind {
            *formula = match selected_kind {
                0 => AssemblyFormula::Quantity,
                1 => AssemblyFormula::Constant { value: 1.0 },
                2 => AssemblyFormula::Parameter {
                    key: parameters
                        .first()
                        .map(|parameter| parameter.key.clone())
                        .unwrap_or_default(),
                },
                3 => AssemblyFormula::Add {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Constant { value: 1.0 }),
                },
                4 => AssemblyFormula::Subtract {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Constant { value: 1.0 }),
                },
                5 => AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Constant { value: 1.0 }),
                },
                _ => AssemblyFormula::Divide {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Constant { value: 1.0 }),
                },
            };
        }

        match formula {
            AssemblyFormula::Quantity => {
                ui.small("Uses the measured takeoff quantity.");
            }
            AssemblyFormula::Constant { value } => {
                ui.horizontal(|ui| {
                    ui.label("Value");
                    ui.add(egui::DragValue::new(value).speed(0.01));
                });
            }
            AssemblyFormula::Parameter { key } => {
                let selected_label = parameters
                    .iter()
                    .find(|parameter| parameter.key == *key)
                    .map(|parameter| parameter.label.as_str())
                    .unwrap_or("Missing input");
                egui::ComboBox::from_id_salt(id.with("parameter_key"))
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        for parameter in parameters {
                            ui.selectable_value(
                                key,
                                parameter.key.clone(),
                                format!("{} ({})", parameter.label, parameter.unit),
                            );
                        }
                    });
            }
            AssemblyFormula::Add { left, right }
            | AssemblyFormula::Subtract { left, right }
            | AssemblyFormula::Multiply { left, right }
            | AssemblyFormula::Divide { left, right } => {
                ui.indent(id.with("formula_children"), |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Left");
                        Self::show_assembly_formula_editor(ui, left, parameters, id.with("left"));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Right");
                        Self::show_assembly_formula_editor(ui, right, parameters, id.with("right"));
                    });
                });
            }
        }
    }

    fn show_properties_panel_contents(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Properties");
            self.show_object_style_editor(ui);
        });
    }

    fn show_snap_toolbar(&mut self, ui: &mut egui::Ui) {
        let index_ready = self
            .page_texture
            .as_ref()
            .is_some_and(|cache| cache.snap_index.is_some());
        let has_active_page = self.active_drawing_id.is_some();

        let visuals = ui.visuals();
        egui::Panel::bottom("object_snap_toolbar")
            .exact_size(30.0)
            .frame(
                egui::Frame::new()
                    .fill(visuals.panel_fill)
                    .stroke(visuals.widgets.noninteractive.bg_stroke)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.spacing_mut().button_padding = Vec2::new(6.0, 2.0);
                ui.horizontal_centered(|ui| {
                    let enabled = self.snap_settings.enabled;
                    if ui.selectable_label(enabled, "OSNAP").clicked() {
                        self.snap_settings.enabled = !enabled;
                    }
                    ui.separator();
                    snap_mode_button(ui, &mut self.snap_settings.endpoint, "END", "Endpoint");
                    snap_mode_button(ui, &mut self.snap_settings.midpoint, "MID", "Midpoint");
                    snap_mode_button(
                        ui,
                        &mut self.snap_settings.intersection,
                        "INT",
                        "Intersection",
                    );
                    snap_mode_button(ui, &mut self.snap_settings.nearest, "NEA", "Nearest");
                    snap_mode_button(ui, &mut self.snap_settings.center, "CEN", "Center");
                    snap_mode_button(ui, &mut self.snap_settings.quadrant, "QUAD", "Quadrant");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small(if !has_active_page {
                            "No PDF page"
                        } else if index_ready {
                            "Vector snap index ready"
                        } else {
                            "Indexing PDF geometry…"
                        });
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
                if self.show_tool_buttons {
                    ui.selectable_value(&mut self.mode, ToolMode::Select, "Select / Pan");
                    ui.selectable_value(&mut self.mode, ToolMode::Length, "Linear path");
                    ui.selectable_value(&mut self.mode, ToolMode::Area, "Area / Volume");
                    ui.selectable_value(&mut self.mode, ToolMode::Perimeter, "Perimeter");
                    ui.selectable_value(&mut self.mode, ToolMode::Count, "Count");
                    ui.selectable_value(&mut self.mode, ToolMode::Dimension, "Dimension");
                    ui.selectable_value(&mut self.mode, ToolMode::Pen, "Pen");
                    ui.selectable_value(&mut self.mode, ToolMode::RevisionCloud, "Rev cloud");
                }
                if old_mode != self.mode {
                    self.pending_points.clear();
                    self.pending_arc_points.clear();
                    self.mark_next_point_as_arc = false;
                    self.markup_drag_active = false;
                    self.pen_ignore_until_release = false;
                    self.cancel_element_drag();
                    self.add_vector_point_mode = false;
                    if self.mode == ToolMode::Calibrate {
                        self.scale_preset = ScalePreset::Custom;
                    }
                    let _ = self.ensure_takeoff_item_for_tool(self.mode);
                }

                if self.show_finish_buttons {
                    if ui.button("Finish path (W)").clicked() { self.finish_length(); }
                    if ui.button("Finish area (W)").clicked() { self.finish_area(); }
                    if ui.button("Finish perimeter (W)").clicked() { self.finish_perimeter(); }
                    if ui.button("Undo point").clicked() && !self.pending_points.is_empty() {
                        self.pending_points.pop();
                        self.pending_arc_points.retain(|index| *index < self.pending_points.len());
                    }
                }
                if self.show_edit_buttons {
                ui.horizontal(|ui| {
                    let can_add_point = self.selected_element_can_add_point();
                    if ui
                        .add_enabled(
                            can_add_point,
                            egui::Button::new(if self.add_vector_point_mode {
                                "Click segment…"
                            } else {
                                "Add point"
                            }),
                        )
                        .clicked()
                    {
                        self.add_vector_point_mode = !self.add_vector_point_mode;
                        self.status = if self.add_vector_point_mode {
                            "Click near a segment of the selected path or pen stroke to insert a point."
                                .to_owned()
                        } else {
                            "Add-point mode cancelled.".to_owned()
                        };
                    }
                    if ui
                        .add_enabled(
                            self.selected_vertex_can_be_removed(),
                            egui::Button::new("Remove point"),
                        )
                        .clicked()
                    {
                        self.remove_selected_vector_point();
                    }
                    if ui
                        .add_enabled(
                            self.selected_measurement_id.is_some()
                                || self.selected_markup_id.is_some(),
                            egui::Button::new("Delete selected"),
                        )
                        .clicked()
                    {
                        self.delete_selected_measurement();
                    }
                });
                }
                ui.separator();
                if self.show_scale_controls {
                let old_preset = self.scale_preset;
                let mut preset_clicked = false;
                egui::ComboBox::from_label("Page scale")
                    .selected_text(self.scale_preset.label())
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Custom,
                                "Custom",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        ui.separator();
                        ui.label("Engineering");
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering5,
                                "1\" = 5'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering10,
                                "1\" = 10'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering20,
                                "1\" = 20'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering30,
                                "1\" = 30'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering40,
                                "1\" = 40'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering50,
                                "1\" = 50'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering60,
                                "1\" = 60'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering100,
                                "1\" = 100'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::Engineering200,
                                "1\" = 200'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        ui.separator();
                        ui.label("Architectural");
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalSixteenth,
                                "1/16\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalEighth,
                                "1/8\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalThreeSixteenths,
                                "3/16\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalQuarter,
                                "1/4\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalThreeEighths,
                                "3/8\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalHalf,
                                "1/2\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalThreeQuarters,
                                "3/4\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalOne,
                                "1\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalOneAndHalf,
                                "1 1/2\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.scale_preset,
                                ScalePreset::ArchitecturalThree,
                                "3\" = 1'",
                            )
                            .clicked()
                        {
                            preset_clicked = true;
                        }
                    });
                if old_preset != self.scale_preset || preset_clicked {
                    if self.scale_preset == ScalePreset::Custom {
                        self.mode = ToolMode::Calibrate;
                        self.pending_points.clear();
                        self.pending_arc_points.clear();
                        self.mark_next_point_as_arc = false;
                        self.status =
                            "Custom scale: draw a known length on the active page.".to_owned();
                    } else {
                        self.mode = ToolMode::Select;
                        self.pending_points.clear();
                        self.pending_arc_points.clear();
                        self.mark_next_point_as_arc = false;
                        self.markup_drag_active = false;
                        self.apply_standard_scale(self.scale_preset);
                    }
                }
                if ui
                    .selectable_label(self.mode == ToolMode::Calibrate, "Calibrate")
                    .clicked()
                    && self.mode != ToolMode::Calibrate
                {
                    self.mode = ToolMode::Calibrate;
                    self.pending_points.clear();
                    self.pending_arc_points.clear();
                    self.mark_next_point_as_arc = false;
                    self.cancel_element_drag();
                    self.scale_preset = ScalePreset::Custom;
                    self.status = "Custom scale: draw a known length on the active page.".to_owned();
                }
                ui.label("Apply to:");
                ui.checkbox(&mut self.scale_apply_x, "X");
                ui.checkbox(&mut self.scale_apply_y, "Y");
                if self.mode == ToolMode::Calibrate && self.scale_preset == ScalePreset::Custom {
                    ui.label(format!("Known length ({}):", self.unit_system.distance_label()));
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.calibration_distance_text)
                            .desired_width(70.0),
                    );
                    if response.changed()
                        && let Ok(value) = self.calibration_distance_text.trim().parse::<f64>()
                        && value.is_finite()
                        && value > 0.0
                    {
                        self.calibration_distance_m = self.unit_system.distance_to_meters(value);
                    }
                }
                if matches!(
                    self.mode,
                    ToolMode::Calibrate | ToolMode::Length | ToolMode::Area | ToolMode::Perimeter
                ) {
                    ui.weak("Hold Shift to snap to 0°, 45°, and 90°.");
                }
                }
                if self.show_markup_controls && matches!(self.mode, ToolMode::Pen | ToolMode::RevisionCloud) {
                    ui.separator();
                    egui::ComboBox::from_label("Markup color")
                        .selected_text(self.markup_color.label())
                        .show_ui(ui, |ui| {
                            for color in [MarkupColor::Red, MarkupColor::Blue, MarkupColor::Green, MarkupColor::Orange, MarkupColor::Purple, MarkupColor::Black] {
                                ui.selectable_value(&mut self.markup_color, color, color.label());
                            }
                        });
                }
                if self.show_navigation_controls {
                ui.separator();
                if ui.button("Fit page").clicked() {
                    self.view_zoom = 1.0;
                    self.view_offset = Vec2::ZERO;
                }
                ui.add(
                    egui::Slider::new(&mut self.view_zoom, 0.25..=4.0)
                        .text("Zoom")
                        .logarithmic(true),
                )
                .on_hover_text("View magnification only. Takeoff geometry and quantities use the calibrated page scale.");
                }
            });
            ui.separator();

            let available = ui.available_size();
            let (viewport_rect, response) =
                ui.allocate_exact_size(available, Sense::click_and_drag());
            let response = response.on_hover_cursor(self.cursor_type.icon());

            if let Some(logical_size) = self.page_texture.as_ref().map(|cache| cache.logical_size) {
                let source_width = logical_size[0].max(1) as f32;
                let source_height = logical_size[1].max(1) as f32;
                let fit_scale = (available.x / source_width)
                    .min(available.y / source_height)
                    .clamp(0.05, 1.0);
                let display_size = Vec2::new(
                    source_width * fit_scale * self.view_zoom,
                    source_height * fit_scale * self.view_zoom,
                );
                let image_rect =
                    Rect::from_center_size(viewport_rect.center() + self.view_offset, display_size);

                let _visible_tiles =
                    self.ensure_vector_view_texture(&ctx, viewport_rect, image_rect);
                if let Some(cache) = self.page_texture.as_mut() {
                    cache.last_view_zoom = self.view_zoom;
                    cache.last_view_offset = self.view_offset;
                }
                self.cache_page_preview_when_ready();

                let painter = ui.painter().with_clip_rect(viewport_rect);
                painter.rect_filled(viewport_rect, 0.0, Color32::from_gray(45));

                // Keep the outgoing page visible beneath the incoming page.
                // New tiles are drawn on top; the preview is released only
                // when the whole visible region can be drawn without exposing
                // the gray canvas background.
                if let Some(preview) = self.page_preview_texture.as_ref() {
                    let preview_width = preview.logical_size[0].max(1) as f32;
                    let preview_height = preview.logical_size[1].max(1) as f32;
                    let preview_fit = (available.x / preview_width)
                        .min(available.y / preview_height)
                        .clamp(0.05, 1.0);
                    let preview_rect = Rect::from_center_size(
                        viewport_rect.center() + preview.last_view_offset,
                        Vec2::new(
                            preview_width * preview_fit * preview.last_view_zoom,
                            preview_height * preview_fit * preview.last_view_zoom,
                        ),
                    );
                    paint_cached_vector_page(&painter, preview, preview_rect);
                }
                if let Some(cache) = self.page_texture.as_ref() {
                    paint_cached_vector_page(&painter, cache, image_rect);
                }

                let screen_to_page = |position: Pos2| {
                    screen_point_to_page(position, image_rect, logical_size)
                };
                let screen_scale = image_rect.width() / source_width;

                let middle_button_down = ctx.input(|input| {
                    input.pointer.button_down(egui::PointerButton::Middle)
                });
                if response.hovered() && middle_button_down {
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

                if self.mode == ToolMode::Select && !middle_button_down {
                    if response.drag_started() {
                        let press_origin = ctx
                            .input(|input| input.pointer.press_origin())
                            .or_else(|| response.interact_pointer_pos());
                        if let Some(position) = press_origin {
                            if image_rect.contains(position) {
                                self.begin_element_drag(
                                    screen_to_page(position),
                                    10.0 / screen_scale.max(0.001) as f64,
                                );
                            } else {
                                self.active_drag = Some(DragState::Pan);
                            }
                        }
                    }

                    if response.dragged() {
                        if self
                            .active_drag
                            .as_ref()
                            .is_some_and(|drag| matches!(drag, DragState::Pan))
                        {
                            self.view_offset += ctx.input(|input| input.pointer.delta());
                        } else if self.active_drag.is_some() {
                            if let Some(position) =
                                ctx.input(|input| input.pointer.interact_pos())
                            {
                                self.update_element_drag(screen_to_page(position));
                            }
                        } else {
                            self.view_offset += ctx.input(|input| input.pointer.delta());
                        }
                    }
                    if response.drag_stopped() {
                        if self
                            .active_drag
                            .as_ref()
                            .is_some_and(|drag| !matches!(drag, DragState::Pan))
                            && let Some(position) = response.interact_pointer_pos()
                        {
                            self.update_element_drag(screen_to_page(position));
                        }
                        self.finish_element_drag();
                    }
                }

                let primary_down = ctx.input(|input| {
                    input.pointer.button_down(egui::PointerButton::Primary)
                });
                if self.mode == ToolMode::Pen
                    && self.pen_ignore_until_release
                {
                    if !primary_down {
                        self.pen_ignore_until_release = false;
                    }
                } else if self.mode == ToolMode::Pen
                    && primary_down
                    && response.hovered()
                    && let Some(position) = ctx.input(|input| input.pointer.interact_pos())
                    && image_rect.contains(position)
                {
                    let raw_point = screen_to_page(position);
                    let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                    let (point, _) = self.resolve_drawing_point(raw_point, false, tolerance);
                    if self
                        .pending_points
                        .last()
                        .is_none_or(|last| last.distance_to(point) >= 2.0)
                    {
                        self.pending_points.push(point);
                    }
                    self.markup_drag_active = true;
                } else if self.mode == ToolMode::Pen && !primary_down && self.markup_drag_active {
                    self.finish_pen_markup();
                }

                let shift_held = ctx.input(|input| input.modifiers.shift);
                if self.mode == ToolMode::Select
                    && response.double_clicked_by(egui::PointerButton::Primary)
                    && let Some(position) = response.interact_pointer_pos()
                    && image_rect.contains(position)
                {
                    let point = screen_to_page(position);
                    let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                    self.select_element_at(point, tolerance);
                    if self.selected_vertex.is_some() {
                        self.status = "A vector point already exists here. Drag it to move it or right-click to remove it.".to_owned();
                    } else if self.selected_element_can_add_point() {
                        self.add_vector_point_at(point, tolerance);
                    } else {
                        self.status = "Double-click a line or path segment to insert a vector point.".to_owned();
                    }
                } else if response.clicked_by(egui::PointerButton::Primary)
                    && let Some(position) = response.interact_pointer_pos()
                    && image_rect.contains(position)
                {
                    let point = screen_to_page(position);
                    if self.mode == ToolMode::Select {
                        let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                        if self.add_vector_point_mode {
                            self.add_vector_point_at(point, tolerance);
                        } else {
                            self.select_element_at(point, tolerance);
                        }
                    } else if self.mode != ToolMode::Pen {
                        let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                        let (snapped, _) =
                            self.resolve_drawing_point(point, shift_held, tolerance);
                        self.handle_page_click(snapped);
                    }
                }

                if response.secondary_clicked() {
                    if let Some(position) = response.interact_pointer_pos()
                        && image_rect.contains(position)
                    {
                        let point = screen_to_page(position);
                        let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                        self.select_element_at(point, tolerance);
                    } else {
                        self.selected_measurement_id = None;
                        self.selected_markup_id = None;
                        self.selected_vertex = None;
                    }
                }
                response.context_menu(|ui| {
                    let can_remove_point = self.selected_vertex_can_be_removed();
                    if ui
                        .add_enabled(can_remove_point, egui::Button::new("Remove vector point"))
                        .clicked()
                    {
                        self.remove_selected_vector_point();
                        ui.close();
                    }
                    if !can_remove_point {
                        ui.weak("Right-click a vector point to remove it.");
                    }
                    if self.has_selected_element() {
                        ui.separator();
                        if ui.button("Copy").clicked() {
                            self.copy_selected_element();
                            ui.close();
                        }
                        if ui.button("Cut").clicked() {
                            self.cut_selected_element();
                            ui.close();
                        }
                        if ui.button("Delete selected element").clicked() {
                            self.delete_selected_measurement();
                            ui.close();
                        }
                    }
                    if self.element_clipboard.is_some() && ui.button("Paste").clicked() {
                        self.paste_element();
                        ui.close();
                    }
                });

                let raw_cursor_page = ctx
                    .input(|input| input.pointer.hover_pos())
                    .filter(|position| image_rect.contains(*position))
                    .map(screen_to_page);
                let (cursor_page, cursor_snap) = if let Some(point) = raw_cursor_page {
                    if matches!(self.mode, ToolMode::Select) {
                        (Some(point), None)
                    } else {
                        let tolerance = 10.0 / screen_scale.max(0.001) as f64;
                        let (resolved, snap) =
                            self.resolve_drawing_point(point, shift_held, tolerance);
                        (Some(resolved), snap)
                    }
                } else {
                    (None, None)
                };
                self.last_cursor_page = cursor_page;
                if cursor_page.is_some()
                    && (!self.pending_points.is_empty() || self.add_vector_point_mode)
                {
                    ctx.request_repaint();
                }

                self.paint_markups(&painter, image_rect, logical_size, screen_scale);
                self.paint_measurements(&painter, image_rect, logical_size, screen_scale);
                self.paint_tool_previews(
                    &painter,
                    image_rect,
                    logical_size,
                    screen_scale,
                    cursor_page,
                );
                if self.show_orthogonal_crosshairs
                    && let Some(cursor) = ctx
                        .input(|input| input.pointer.hover_pos())
                        .filter(|position| image_rect.contains(*position))
                {
                    let crosshair = Stroke::new(self.crosshair_line_weight, Color32::from_rgba_unmultiplied(
                        self.crosshair_color[0], self.crosshair_color[1], self.crosshair_color[2], 200,
                    ));
                    painter.line_segment(
                        [Pos2::new(image_rect.left(), cursor.y), Pos2::new(image_rect.right(), cursor.y)],
                        crosshair,
                    );
                    painter.line_segment(
                        [Pos2::new(cursor.x, image_rect.top()), Pos2::new(cursor.x, image_rect.bottom())],
                        crosshair,
                    );
                }
                if let Some(snap) = cursor_snap {
                    let marker = page_point_to_screen(snap.point, image_rect, logical_size);
                    paint_snap_marker(&painter, marker, snap.kind);
                }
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

    fn paint_tool_previews(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        source_size: [usize; 2],
        screen_scale: f32,
        cursor_page: Option<Point2D>,
    ) {
        let Some(cursor) = cursor_page else {
            return;
        };
        let to_screen = |point: Point2D| page_point_to_screen(point, rect, source_size);
        let cursor_screen = to_screen(cursor);
        match self.mode {
            ToolMode::Calibrate => {
                if let Some(start) = self.pending_points.first().copied() {
                    let start_screen = to_screen(start);
                    painter.line_segment(
                        [start_screen, cursor_screen],
                        Stroke::new(2.5 * screen_scale, Color32::YELLOW),
                    );
                    painter.circle_filled(start_screen, 4.0, Color32::YELLOW);
                    painter.circle_filled(cursor_screen, 4.0, Color32::YELLOW);
                    let midpoint = start_screen.lerp(cursor_screen, 0.5);
                    let dimension = format!(
                        "{} {}",
                        self.calibration_distance_text,
                        self.unit_system.distance_label()
                    );
                    painter.text(
                        midpoint + Vec2::new(0.0, -10.0),
                        egui::Align2::CENTER_BOTTOM,
                        dimension,
                        egui::FontId::proportional(14.0),
                        Color32::YELLOW,
                    );
                }
            }
            ToolMode::RevisionCloud => {
                if let Some(first) = self.pending_points.first().copied() {
                    let first = to_screen(first);
                    let cloud_rect = Rect::from_min_max(
                        Pos2::new(first.x.min(cursor_screen.x), first.y.min(cursor_screen.y)),
                        Pos2::new(first.x.max(cursor_screen.x), first.y.max(cursor_screen.y)),
                    );
                    let rgb = self.markup_color.rgb();
                    painter.add(egui::Shape::closed_line(
                        revision_cloud_points(cloud_rect),
                        Stroke::new(
                            2.5 * screen_scale,
                            Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                        ),
                    ));
                    painter.circle_filled(first, 4.0, Color32::YELLOW);
                }
            }
            ToolMode::Length | ToolMode::Area | ToolMode::Perimeter => {
                if !self.pending_points.is_empty() {
                    let mut preview_page_points = self.pending_points.clone();
                    preview_page_points.push(cursor);
                    let expanded_preview =
                        expand_arc_midpoints(&preview_page_points, &self.pending_arc_points);
                    let points: Vec<Pos2> =
                        expanded_preview.iter().copied().map(to_screen).collect();
                    for point in points.iter().take(points.len().saturating_sub(1)) {
                        painter.circle_filled(*point, 3.5, Color32::YELLOW);
                    }
                    let shape = if matches!(self.mode, ToolMode::Area | ToolMode::Perimeter)
                        && points.len() >= 3
                    {
                        egui::Shape::closed_line(
                            points,
                            Stroke::new(2.0 * screen_scale, Color32::YELLOW),
                        )
                    } else {
                        egui::Shape::line(points, Stroke::new(2.0 * screen_scale, Color32::YELLOW))
                    };
                    painter.add(shape);
                }
            }
            ToolMode::Count => {
                if self.active_item_kind() == Some(TakeoffKind::Count) {
                    painter.circle_stroke(cursor_screen, 8.0, Stroke::new(2.0, Color32::YELLOW));
                    painter.circle_filled(cursor_screen, 4.0, Color32::YELLOW);
                }
            }
            ToolMode::Dimension => {
                let (start, end, offset) = match self.pending_points.as_slice() {
                    [start] => {
                        let dx = cursor.x - start.x;
                        let dy = cursor.y - start.y;
                        let length = dx.hypot(dy);
                        if length <= f64::EPSILON {
                            return;
                        }
                        let normal = Point2D::new(-dy / length, dx / length);
                        let amount = 18.0 / screen_scale.max(0.01) as f64;
                        (
                            *start,
                            cursor,
                            Point2D::new(normal.x * amount, normal.y * amount),
                        )
                    }
                    [start, end, ..] => {
                        let offset = dimension_offset(*start, *end, cursor).unwrap_or_else(|| {
                            let dx = end.x - start.x;
                            let dy = end.y - start.y;
                            let length = dx.hypot(dy).max(f64::EPSILON);
                            let amount = 18.0 / screen_scale.max(0.01) as f64;
                            Point2D::new(-dy / length * amount, dx / length * amount)
                        });
                        (*start, *end, offset)
                    }
                    [] => return,
                };
                let label = self.dimension_label(start, end);
                paint_dimension_annotation(
                    painter,
                    to_screen(start),
                    to_screen(end),
                    to_screen(Point2D::new(start.x + offset.x, start.y + offset.y))
                        - to_screen(start),
                    &label,
                    Stroke::new(2.0 * screen_scale, Color32::YELLOW),
                );
                if self.pending_points.len() == 1 {
                    painter.circle_filled(to_screen(start), 4.0, Color32::YELLOW);
                }
            }
            ToolMode::Select if self.add_vector_point_mode => {
                painter.circle_stroke(cursor_screen, 6.0, Stroke::new(1.5, Color32::YELLOW));
            }
            ToolMode::Select | ToolMode::Pen => {}
        }
    }

    fn paint_markups(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        source_size: [usize; 2],
        screen_scale: f32,
    ) {
        let Some(drawing_id) = self.active_drawing_id else {
            return;
        };
        let to_screen = |p: Point2D| page_point_to_screen(p, rect, source_size);
        for markup in self
            .project
            .markups
            .iter()
            .filter(|m| m.drawing_id == drawing_id && m.page_index == self.active_page)
        {
            let selected = self.selected_markup_id == Some(markup.id);
            let rgb = markup.style.line_color.unwrap_or(markup.color);
            let color = if selected {
                Color32::YELLOW
            } else {
                styled_color(rgb, markup.style.line_opacity)
            };
            let stroke = Stroke::new(
                if selected {
                    4.0
                } else {
                    markup.style.line_weight.max(0.5)
                } * screen_scale,
                color,
            );
            match &markup.geometry {
                PageMarkupGeometry::Pen { points } => {
                    let screen: Vec<Pos2> = points.iter().copied().map(to_screen).collect();
                    if screen.len() >= 2 {
                        paint_styled_path(
                            painter,
                            &screen,
                            false,
                            stroke,
                            markup.style.line_type,
                            screen_scale,
                        );
                    } else if let Some(p) = screen.first() {
                        painter.circle_filled(
                            *p,
                            (stroke.width * 0.5).max(1.0 * screen_scale),
                            color,
                        );
                    }
                }
                PageMarkupGeometry::RevisionCloud { bounds } => {
                    let r = Rect::from_min_max(to_screen(bounds.min), to_screen(bounds.max));
                    if let Some(fill) = markup.style.fill_color {
                        painter.rect_filled(r, 0.0, styled_color(fill, markup.style.fill_opacity));
                    }
                    let cloud = revision_cloud_points(r);
                    paint_styled_path(
                        painter,
                        &cloud,
                        true,
                        stroke,
                        markup.style.line_type,
                        screen_scale,
                    );
                }
                PageMarkupGeometry::Dimension { start, end, offset } => {
                    let dimension_start = Point2D::new(start.x + offset.x, start.y + offset.y);
                    let label = self.dimension_label(*start, *end);
                    paint_dimension_annotation(
                        painter,
                        to_screen(*start),
                        to_screen(*end),
                        to_screen(dimension_start) - to_screen(*start),
                        &label,
                        stroke,
                    );
                }
            }
            if selected {
                let handles = match &markup.geometry {
                    PageMarkupGeometry::Pen { points } => points.clone(),
                    PageMarkupGeometry::RevisionCloud { bounds } => cloud_corners(*bounds),
                    PageMarkupGeometry::Dimension { start, end, offset } => {
                        dimension_handles(*start, *end, *offset).to_vec()
                    }
                };
                for (index, point) in handles.iter().enumerate() {
                    let handle_color = if self.selected_vertex == Some(index) {
                        Color32::LIGHT_BLUE
                    } else {
                        Color32::WHITE
                    };
                    painter.circle_filled(to_screen(*point), 6.0, handle_color);
                    painter.circle_stroke(to_screen(*point), 6.0, Stroke::new(1.5, Color32::BLACK));
                }
            }
        }
        if self.mode == ToolMode::Pen && !self.pending_points.is_empty() {
            let screen: Vec<Pos2> = self.pending_points.iter().copied().map(to_screen).collect();
            let rgb = self.markup_color.rgb();
            let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            if screen.len() >= 2 {
                painter.add(egui::Shape::line(
                    screen,
                    Stroke::new(2.5 * screen_scale, color),
                ));
            } else if let Some(p) = screen.first() {
                painter.circle_filled(*p, 2.5 * screen_scale, color);
            }
        }
    }

    fn paint_measurements(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        source_size: [usize; 2],
        screen_scale: f32,
    ) {
        let Some(drawing_id) = self.active_drawing_id else {
            return;
        };
        let to_screen = |point: Point2D| page_point_to_screen(point, rect, source_size);
        let item_colors: HashMap<Uuid, [u8; 3]> = self
            .project
            .takeoff_items
            .iter()
            .map(|item| (item.id, item.color))
            .collect();

        for measurement in self.project.measurements.iter().filter(|measurement| {
            measurement.drawing_id == drawing_id && measurement.page_index == self.active_page
        }) {
            let fallback_color = item_colors
                .get(&measurement.takeoff_item_id)
                .copied()
                .unwrap_or([40, 160, 220]);
            let selected = self.selected_measurement_id == Some(measurement.id);
            let rgb = measurement.style.line_color.unwrap_or(fallback_color);
            let color = if selected {
                Color32::YELLOW
            } else {
                styled_color(rgb, measurement.style.line_opacity)
            };
            let stroke = Stroke::new(
                if selected {
                    4.0
                } else {
                    measurement.style.line_weight.max(0.5)
                } * screen_scale,
                color,
            );

            match &measurement.geometry {
                MeasurementGeometry::Line { start, end } => {
                    paint_styled_path(
                        painter,
                        &[to_screen(*start), to_screen(*end)],
                        false,
                        stroke,
                        measurement.style.line_type,
                        screen_scale,
                    );
                }
                MeasurementGeometry::Polyline { points } => {
                    let screen_points: Vec<Pos2> = points.iter().copied().map(to_screen).collect();
                    paint_styled_path(
                        painter,
                        &screen_points,
                        false,
                        stroke,
                        measurement.style.line_type,
                        screen_scale,
                    );
                }
                MeasurementGeometry::Polygon { points } => {
                    let screen_points: Vec<Pos2> = points.iter().copied().map(to_screen).collect();
                    if screen_points.len() >= 3 {
                        if let Some(fill) = measurement.style.fill_color {
                            painter.add(egui::Shape::convex_polygon(
                                screen_points.clone(),
                                styled_color(fill, measurement.style.fill_opacity),
                                Stroke::NONE,
                            ));
                        }
                        paint_styled_path(
                            painter,
                            &screen_points,
                            true,
                            stroke,
                            measurement.style.line_type,
                            screen_scale,
                        );
                    }
                }
                MeasurementGeometry::Count { position } => {
                    let center = to_screen(*position);
                    let marker_fill = measurement
                        .style
                        .fill_color
                        .map(|fill| styled_color(fill, measurement.style.fill_opacity))
                        .unwrap_or(color);
                    painter.circle_filled(center, 5.0 * screen_scale, marker_fill);
                    painter.circle_stroke(center, 8.0 * screen_scale, stroke);
                }
            }
            if selected {
                let handles = measurement_vertices(&measurement.geometry);
                for (index, point) in handles.iter().enumerate() {
                    let handle_color = if self.selected_vertex == Some(index) {
                        Color32::LIGHT_BLUE
                    } else {
                        Color32::WHITE
                    };
                    painter.circle_filled(to_screen(*point), 6.0, handle_color);
                    painter.circle_stroke(to_screen(*point), 6.0, Stroke::new(1.5, Color32::BLACK));
                }
            }
        }

        if !self.pending_points.is_empty() {
            let visible_path =
                pending_arc_path_points(&self.pending_points, &self.pending_arc_points);
            let pending_vertices: Vec<Pos2> =
                self.pending_points.iter().copied().map(to_screen).collect();
            let path: Vec<Pos2> = visible_path.iter().copied().map(to_screen).collect();
            for point in &pending_vertices {
                painter.circle_filled(*point, 4.0, Color32::YELLOW);
            }
            if path.len() >= 2 {
                let pending_shape = match self.mode {
                    ToolMode::Area | ToolMode::Perimeter if path.len() >= 3 => {
                        egui::Shape::closed_line(
                            path,
                            Stroke::new(1.5 * screen_scale, Color32::YELLOW),
                        )
                    }
                    _ => egui::Shape::line(path, Stroke::new(1.5 * screen_scale, Color32::YELLOW)),
                };
                painter.add(pending_shape);
            }
        }
    }
}

fn snap_mode_button(ui: &mut egui::Ui, enabled: &mut bool, label: &str, help: &str) {
    let response = ui.selectable_label(*enabled, label);
    if response.clicked() {
        *enabled = !*enabled;
    }
    response.on_hover_text(format!("{help} object snap"));
}

fn paint_dimension_annotation(
    painter: &egui::Painter,
    start: Pos2,
    end: Pos2,
    offset: Vec2,
    label: &str,
    stroke: Stroke,
) {
    let dimension_start = start + offset;
    let dimension_end = end + offset;
    let direction = dimension_end - dimension_start;
    let length = direction.length();
    if !length.is_finite() || length <= 1.0 {
        return;
    }
    let unit = direction / length;
    let normal = Vec2::new(-unit.y, unit.x);
    let extension_overshoot = offset.normalized() * 4.0;
    painter.line_segment([start, dimension_start + extension_overshoot], stroke);
    painter.line_segment([end, dimension_end + extension_overshoot], stroke);

    let arrow_length = 7.0;
    let arrow_half_width = 3.0;
    let start_base = dimension_start + unit * arrow_length;
    let end_base = dimension_end - unit * arrow_length;
    painter.add(egui::Shape::convex_polygon(
        vec![
            dimension_start,
            start_base + normal * arrow_half_width,
            start_base - normal * arrow_half_width,
        ],
        stroke.color,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            dimension_end,
            end_base + normal * arrow_half_width,
            end_base - normal * arrow_half_width,
        ],
        stroke.color,
        Stroke::NONE,
    ));

    let visuals = painter.ctx().global_style().visuals.clone();
    let text_color = visuals.text_color();
    let galley = painter.layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(13.0),
        text_color,
    );
    let midpoint = dimension_start.lerp(dimension_end, 0.5);
    let label_half_gap = galley.size().x * 0.5 + 5.0;
    let left_inner = dimension_start + unit * arrow_length;
    let right_inner = dimension_end - unit * arrow_length;
    let left_label_edge = midpoint - unit * label_half_gap;
    let right_label_edge = midpoint + unit * label_half_gap;
    if left_label_edge.distance(left_inner) > 0.5 {
        painter.line_segment([left_inner, left_label_edge], stroke);
    }
    if right_inner.distance(right_label_edge) > 0.5 {
        painter.line_segment([right_label_edge, right_inner], stroke);
    }
    let label_rect = Rect::from_center_size(midpoint, galley.size() + Vec2::new(8.0, 4.0));
    painter.rect_filled(label_rect, 2.0, visuals.panel_fill);
    painter.galley(label_rect.min + Vec2::new(4.0, 2.0), galley, text_color);
}

fn paint_snap_marker(painter: &egui::Painter, center: Pos2, kind: SnapKind) {
    let color = Color32::from_rgb(80, 235, 190);
    let stroke = Stroke::new(1.6, color);
    let radius = 6.0;
    match kind {
        SnapKind::Endpoint => {
            let rect = Rect::from_center_size(center, Vec2::splat(radius * 1.7));
            let corners = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
                rect.left_top(),
            ];
            for pair in corners.windows(2) {
                painter.line_segment([pair[0], pair[1]], stroke);
            }
        }
        SnapKind::Midpoint => {
            let top = center + Vec2::new(0.0, -radius);
            let left = center + Vec2::new(-radius, radius * 0.7);
            let right = center + Vec2::new(radius, radius * 0.7);
            painter.line_segment([top, left], stroke);
            painter.line_segment([left, right], stroke);
            painter.line_segment([right, top], stroke);
        }
        SnapKind::Intersection => {
            painter.circle_stroke(center, radius, stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-radius - 2.0, 0.0),
                    center + Vec2::new(radius + 2.0, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -radius - 2.0),
                    center + Vec2::new(0.0, radius + 2.0),
                ],
                stroke,
            );
        }
        SnapKind::Nearest => {
            let top = center + Vec2::new(0.0, -radius);
            let right = center + Vec2::new(radius, 0.0);
            let bottom = center + Vec2::new(0.0, radius);
            let left = center + Vec2::new(-radius, 0.0);
            painter.line_segment([top, right], stroke);
            painter.line_segment([right, bottom], stroke);
            painter.line_segment([bottom, left], stroke);
            painter.line_segment([left, top], stroke);
        }
        SnapKind::Center => {
            painter.circle_stroke(center, radius, stroke);
            painter.circle_filled(center, 1.8, color);
        }
        SnapKind::Quadrant => {
            painter.circle_stroke(center, radius, stroke);
            painter.line_segment(
                [
                    center + Vec2::new(-radius - 2.0, 0.0),
                    center + Vec2::new(radius + 2.0, 0.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    center + Vec2::new(0.0, -radius - 2.0),
                    center + Vec2::new(0.0, radius + 2.0),
                ],
                stroke,
            );
        }
    }
    painter.text(
        center + Vec2::new(9.0, -9.0),
        egui::Align2::LEFT_BOTTOM,
        kind.short_label(),
        egui::FontId::proportional(9.0),
        color,
    );
}

impl Drop for PlanCrawlerApp {
    fn drop(&mut self) {
        let _pdfium_guard = pdfium_api_lock();
        drop(self.pdfium.take());
    }
}

impl eframe::App for PlanCrawlerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.autosave_recovery_if_needed(&ctx);
        self.handle_keyboard_shortcuts(&ctx);
        self.show_top_bar(ui);
        self.show_key_bindings_window(&ctx);
        self.show_snap_toolbar(ui);
        self.show_drawings_panel(ui);
        self.show_right_dock(ui);
        self.show_canvas(ui);
        self.show_dialogs(&ctx);
    }
}

fn recovery_settings_path(recovery_directory: &Path) -> PathBuf {
    recovery_directory
        .parent()
        .unwrap_or(recovery_directory)
        .join("recovery-settings.json")
}

fn recovery_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")));
    base.map(|path| path.join("PlanCrawler").join("recovery"))
}

fn edit_object_style(ui: &mut egui::Ui, style: &mut ObjectStyle, fallback: [u8; 3]) {
    ui.horizontal(|ui| {
        ui.label("Line type");
        egui::ComboBox::from_id_salt("object_line_type")
            .selected_text(match style.line_type {
                LineType::Solid => "Solid",
                LineType::Dashed => "Dashed",
                LineType::Dotted => "Dotted",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut style.line_type, LineType::Solid, "Solid");
                ui.selectable_value(&mut style.line_type, LineType::Dashed, "Dashed");
                ui.selectable_value(&mut style.line_type, LineType::Dotted, "Dotted");
            });
    });
    ui.add(egui::Slider::new(&mut style.line_weight, 0.5..=12.0).text("Page line weight"))
        .on_hover_text(
            "Measured in rendered page pixels; line weight and dash spacing scale with the page.",
        );
    let mut line = Color32::from_rgb(
        style.line_color.unwrap_or(fallback)[0],
        style.line_color.unwrap_or(fallback)[1],
        style.line_color.unwrap_or(fallback)[2],
    );
    ui.horizontal(|ui| {
        ui.label("Line color");
        if ui.color_edit_button_srgba(&mut line).changed() {
            let [r, g, b, _] = line.to_srgba_unmultiplied();
            style.line_color = Some([r, g, b]);
        }
    });
    ui.add(egui::Slider::new(&mut style.line_opacity, 0..=100).text("Line opacity %"));
    let base = style.line_color.unwrap_or(fallback);
    let mut fill = Color32::from_rgb(
        style.fill_color.unwrap_or(base)[0],
        style.fill_color.unwrap_or(base)[1],
        style.fill_color.unwrap_or(base)[2],
    );
    ui.horizontal(|ui| {
        ui.label("Fill color");
        if ui.color_edit_button_srgba(&mut fill).changed() {
            let [r, g, b, _] = fill.to_srgba_unmultiplied();
            style.fill_color = Some([r, g, b]);
        }
    });
    ui.add(egui::Slider::new(&mut style.fill_opacity, 0..=100).text("Fill opacity %"));
}

fn styled_color(rgb: [u8; 3], opacity: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(
        rgb[0],
        rgb[1],
        rgb[2],
        ((u16::from(opacity) * 255) / 100) as u8,
    )
}

fn paint_styled_path(
    painter: &egui::Painter,
    points: &[Pos2],
    closed: bool,
    stroke: Stroke,
    line_type: LineType,
    screen_scale: f32,
) {
    if points.len() < 2 {
        return;
    }
    if line_type == LineType::Solid {
        if closed {
            painter.add(egui::Shape::closed_line(points.to_vec(), stroke));
        } else {
            painter.add(egui::Shape::line(points.to_vec(), stroke));
        }
        return;
    }
    let segment_count = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    let dash = (stroke.width * 4.0).max(5.0 * screen_scale);
    let gap = (stroke.width * 2.5).max(3.0 * screen_scale);
    for index in 0..segment_count {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let delta = b - a;
        let length = delta.length();
        if length <= f32::EPSILON {
            continue;
        }
        let direction = delta / length;
        let step = if line_type == LineType::Dotted {
            gap
        } else {
            dash + gap
        };
        let mut offset = 0.0;
        while offset < length {
            let end = (offset
                + if line_type == LineType::Dotted {
                    0.0
                } else {
                    dash
                })
            .min(length);
            if line_type == LineType::Dotted {
                painter.circle_filled(
                    a + direction * offset,
                    (stroke.width * 0.5).max(1.0 * screen_scale),
                    stroke.color,
                );
            } else if end > offset {
                painter.line_segment([a + direction * offset, a + direction * end], stroke);
            }
            offset += step;
        }
    }
}

fn snap_point_to_45_degrees(
    origin: Point2D,
    target: Point2D,
    meters_per_pixel_x: f64,
    meters_per_pixel_y: f64,
) -> Point2D {
    let scale_x = if meters_per_pixel_x.is_finite() && meters_per_pixel_x > 0.0 {
        meters_per_pixel_x
    } else {
        1.0
    };
    let scale_y = if meters_per_pixel_y.is_finite() && meters_per_pixel_y > 0.0 {
        meters_per_pixel_y
    } else {
        1.0
    };
    let dx_m = (target.x - origin.x) * scale_x;
    let dy_m = (target.y - origin.y) * scale_y;
    let distance_m = dx_m.hypot(dy_m);
    if distance_m <= f64::EPSILON {
        return target;
    }
    let step = std::f64::consts::FRAC_PI_4;
    let angle = dy_m.atan2(dx_m);
    let snapped_angle = (angle / step).round() * step;
    Point2D::new(
        origin.x + distance_m * snapped_angle.cos() / scale_x,
        origin.y + distance_m * snapped_angle.sin() / scale_y,
    )
}

fn screen_point_to_page(position: Pos2, image_rect: Rect, source_size: [usize; 2]) -> Point2D {
    Point2D::new(
        ((position.x - image_rect.left()) / image_rect.width() * source_size[0].max(1) as f32)
            as f64,
        ((position.y - image_rect.top()) / image_rect.height() * source_size[1].max(1) as f32)
            as f64,
    )
}

fn page_point_to_screen(point: Point2D, image_rect: Rect, source_size: [usize; 2]) -> Pos2 {
    let width = source_size[0].max(1) as f64;
    let height = source_size[1].max(1) as f64;
    Pos2::new(
        image_rect.left() + (point.x / width) as f32 * image_rect.width(),
        image_rect.top() + (point.y / height) as f32 * image_rect.height(),
    )
}

fn revision_cloud_points(rect: Rect) -> Vec<Pos2> {
    let mut points = Vec::new();
    let r = 8.0_f32;
    append_cloud_side(
        &mut points,
        rect.left_top(),
        rect.right_top(),
        Vec2::new(0.0, -1.0),
        r,
    );
    append_cloud_side(
        &mut points,
        rect.right_top(),
        rect.right_bottom(),
        Vec2::new(1.0, 0.0),
        r,
    );
    append_cloud_side(
        &mut points,
        rect.right_bottom(),
        rect.left_bottom(),
        Vec2::new(0.0, 1.0),
        r,
    );
    append_cloud_side(
        &mut points,
        rect.left_bottom(),
        rect.left_top(),
        Vec2::new(-1.0, 0.0),
        r,
    );
    points
}
fn append_cloud_side(points: &mut Vec<Pos2>, start: Pos2, end: Pos2, outward: Vec2, radius: f32) {
    let scallops = (start.distance(end) / (radius * 2.0)).ceil().max(1.0) as usize;
    for step in 0..(scallops * 6) {
        let t = step as f32 / (scallops * 6) as f32;
        let local = (t * scallops as f32).fract();
        points.push(start.lerp(end, t) + outward * ((std::f32::consts::PI * local).sin() * radius));
    }
    points.push(end);
}

fn csv_escape_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn display_assembly_quantity(quantity: f64, unit: &str, unit_system: UnitSystem) -> (f64, String) {
    match (unit_system, unit) {
        (UnitSystem::Metric, _) => (quantity, unit.to_owned()),
        (UnitSystem::Imperial, "m") => (quantity * 3.280_839_895, "ft".to_owned()),
        (UnitSystem::Imperial, "m²") => (quantity * 10.763_910_417, "ft²".to_owned()),
        (UnitSystem::Imperial, "m³") => (quantity * 1.307_950_62, "yd³".to_owned()),
        (UnitSystem::Imperial, _) => (quantity, unit.to_owned()),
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
        MeasurementGeometry::Polygon { points } => {
            if point_in_polygon(point, points) {
                0.0
            } else {
                path_distance(point, points, true)
            }
        }
        MeasurementGeometry::Count { position } => point.distance_to(*position),
    }
}

/// Return only geometry that has a complete endpoint pair. A trailing marked
/// midpoint is a control point for the cursor preview, not a straight path leg.
fn pending_arc_path_points(points: &[Point2D], arc_midpoints: &[usize]) -> Vec<Point2D> {
    let complete_len = if points.len() >= 2 && arc_midpoints.contains(&(points.len() - 1)) {
        points.len() - 1
    } else {
        points.len()
    };
    let complete_arc_midpoints: Vec<usize> = arc_midpoints
        .iter()
        .copied()
        .filter(|index| *index < complete_len)
        .collect();
    expand_arc_midpoints(&points[..complete_len], &complete_arc_midpoints)
}

fn expand_arc_midpoints(points: &[Point2D], arc_midpoints: &[usize]) -> Vec<Point2D> {
    if points.len() < 3 || arc_midpoints.is_empty() {
        return points.to_vec();
    }
    let mut output = Vec::with_capacity(points.len() + arc_midpoints.len() * 8);
    output.push(points[0]);
    let mut index = 1;
    while index < points.len() {
        if arc_midpoints.contains(&index) && index + 1 < points.len() {
            output.extend(
                three_point_arc(points[index - 1], points[index], points[index + 1])
                    .into_iter()
                    .skip(1),
            );
            index += 2;
        } else {
            output.push(points[index]);
            index += 1;
        }
    }
    output
}

fn three_point_arc(start: Point2D, midpoint: Point2D, end: Point2D) -> Vec<Point2D> {
    let determinant = 2.0
        * (start.x * (midpoint.y - end.y)
            + midpoint.x * (end.y - start.y)
            + end.x * (start.y - midpoint.y));
    if determinant.abs() < 1e-9 {
        return vec![start, midpoint, end];
    }
    let start_sq = start.x * start.x + start.y * start.y;
    let mid_sq = midpoint.x * midpoint.x + midpoint.y * midpoint.y;
    let end_sq = end.x * end.x + end.y * end.y;
    let center = Point2D::new(
        (start_sq * (midpoint.y - end.y)
            + mid_sq * (end.y - start.y)
            + end_sq * (start.y - midpoint.y))
            / determinant,
        (start_sq * (end.x - midpoint.x)
            + mid_sq * (start.x - end.x)
            + end_sq * (midpoint.x - start.x))
            / determinant,
    );
    let radius = center.distance_to(start);
    let angle = |point: Point2D| (point.y - center.y).atan2(point.x - center.x);
    let start_angle = angle(start);
    let mid_angle = angle(midpoint);
    let end_angle = angle(end);
    let positive = |value: f64| value.rem_euclid(std::f64::consts::TAU);
    let ccw_end = positive(end_angle - start_angle);
    let ccw_mid = positive(mid_angle - start_angle);
    let sweep = if ccw_mid <= ccw_end {
        ccw_end
    } else {
        ccw_end - std::f64::consts::TAU
    };
    let mid_sweep = if sweep >= 0.0 {
        positive(mid_angle - start_angle)
    } else {
        -positive(start_angle - mid_angle)
    };
    let first_segments =
        ((mid_sweep.abs() / (std::f64::consts::PI / 18.0)).ceil() as usize).clamp(1, 36);
    let second_sweep = sweep - mid_sweep;
    let second_segments =
        ((second_sweep.abs() / (std::f64::consts::PI / 18.0)).ceil() as usize).clamp(1, 36);
    let mut curve = Vec::with_capacity(first_segments + second_segments + 1);
    for step in 0..first_segments {
        let theta = start_angle + mid_sweep * step as f64 / first_segments as f64;
        curve.push(Point2D::new(
            center.x + radius * theta.cos(),
            center.y + radius * theta.sin(),
        ));
    }
    curve.push(midpoint);
    for step in 1..second_segments {
        let theta = mid_angle + second_sweep * step as f64 / second_segments as f64;
        curve.push(Point2D::new(
            center.x + radius * theta.cos(),
            center.y + radius * theta.sin(),
        ));
    }
    curve.push(end);
    curve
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

fn point_delta(current: Point2D, previous: Point2D) -> Point2D {
    Point2D::new(current.x - previous.x, current.y - previous.y)
}

fn translate_point(point: &mut Point2D, delta: Point2D) {
    point.x += delta.x;
    point.y += delta.y;
}

fn cloud_corners(bounds: MarkupBounds) -> Vec<Point2D> {
    vec![
        bounds.min,
        Point2D::new(bounds.max.x, bounds.min.y),
        bounds.max,
        Point2D::new(bounds.min.x, bounds.max.y),
    ]
}

fn measurement_vertices(geometry: &MeasurementGeometry) -> Vec<Point2D> {
    match geometry {
        MeasurementGeometry::Line { start, end } => vec![*start, *end],
        MeasurementGeometry::Polyline { points } | MeasurementGeometry::Polygon { points } => {
            points.clone()
        }
        MeasurementGeometry::Count { position } => vec![*position],
    }
}

fn nearest_point_index(
    points: &[Point2D],
    point: Point2D,
    tolerance_pixels: f64,
) -> Option<(usize, f64)> {
    points
        .iter()
        .enumerate()
        .map(|(index, candidate)| (index, candidate.distance_to(point)))
        .filter(|(_, distance)| *distance <= tolerance_pixels)
        .min_by(|left, right| left.1.total_cmp(&right.1))
}

fn nearest_measurement_vertex(
    geometry: &MeasurementGeometry,
    point: Point2D,
    tolerance_pixels: f64,
) -> Option<(usize, f64)> {
    match geometry {
        MeasurementGeometry::Line { start, end } => {
            nearest_point_index(&[*start, *end], point, tolerance_pixels)
        }
        MeasurementGeometry::Polyline { points } | MeasurementGeometry::Polygon { points } => {
            nearest_point_index(points, point, tolerance_pixels)
        }
        MeasurementGeometry::Count { position } => {
            nearest_point_index(&[*position], point, tolerance_pixels)
        }
    }
}

fn nearest_markup_vertex(
    geometry: &PageMarkupGeometry,
    point: Point2D,
    tolerance_pixels: f64,
) -> Option<(usize, f64)> {
    match geometry {
        PageMarkupGeometry::Pen { points } => nearest_point_index(points, point, tolerance_pixels),
        PageMarkupGeometry::RevisionCloud { bounds } => {
            nearest_point_index(&cloud_corners(*bounds), point, tolerance_pixels)
        }
        PageMarkupGeometry::Dimension { start, end, offset } => nearest_point_index(
            &dimension_handles(*start, *end, *offset),
            point,
            tolerance_pixels,
        ),
    }
}

fn insert_point_into_path(
    points: &mut Vec<Point2D>,
    point: Point2D,
    tolerance_pixels: f64,
    closed: bool,
) -> Option<usize> {
    if points.len() < 2 {
        return None;
    }
    let mut best: Option<(usize, f64)> = None;
    for (index, segment) in points.windows(2).enumerate() {
        let distance = distance_to_segment(point, segment[0], segment[1]);
        if best.is_none_or(|(_, best_distance)| distance < best_distance) {
            best = Some((index, distance));
        }
    }
    if closed && points.len() >= 3 {
        let index = points.len() - 1;
        let first = points[0];
        let last = *points
            .last()
            .expect("closed path has at least three points");
        let distance = distance_to_segment(point, last, first);
        if best.is_none_or(|(_, best_distance)| distance < best_distance) {
            best = Some((index, distance));
        }
    }
    let (segment_index, distance) = best?;
    if distance > tolerance_pixels {
        return None;
    }
    let inserted_at = segment_index + 1;
    points.insert(inserted_at, point);
    Some(inserted_at)
}

fn insert_measurement_vertex(
    geometry: &mut MeasurementGeometry,
    point: Point2D,
    tolerance_pixels: f64,
) -> Option<usize> {
    match geometry {
        MeasurementGeometry::Line { start, end } => {
            let mut points = vec![*start, *end];
            let index = insert_point_into_path(&mut points, point, tolerance_pixels, false)?;
            *geometry = MeasurementGeometry::Polyline { points };
            Some(index)
        }
        MeasurementGeometry::Polyline { points } => {
            insert_point_into_path(points, point, tolerance_pixels, false)
        }
        MeasurementGeometry::Polygon { points } => {
            insert_point_into_path(points, point, tolerance_pixels, true)
        }
        MeasurementGeometry::Count { .. } => None,
    }
}

fn insert_markup_vertex(
    geometry: &mut PageMarkupGeometry,
    point: Point2D,
    tolerance_pixels: f64,
) -> Option<usize> {
    match geometry {
        PageMarkupGeometry::Pen { points } => {
            insert_point_into_path(points, point, tolerance_pixels, false)
        }
        PageMarkupGeometry::RevisionCloud { .. } | PageMarkupGeometry::Dimension { .. } => None,
    }
}

fn remove_measurement_vertex(geometry: &mut MeasurementGeometry, index: usize) -> bool {
    match geometry {
        MeasurementGeometry::Line { .. } | MeasurementGeometry::Count { .. } => false,
        MeasurementGeometry::Polyline { points } if points.len() > 2 && index < points.len() => {
            points.remove(index);
            true
        }
        MeasurementGeometry::Polygon { points } if points.len() > 3 && index < points.len() => {
            points.remove(index);
            true
        }
        _ => false,
    }
}

fn remove_markup_vertex(geometry: &mut PageMarkupGeometry, index: usize) -> bool {
    match geometry {
        PageMarkupGeometry::Pen { points } if points.len() > 2 && index < points.len() => {
            points.remove(index);
            true
        }
        PageMarkupGeometry::Pen { .. }
        | PageMarkupGeometry::RevisionCloud { .. }
        | PageMarkupGeometry::Dimension { .. } => false,
    }
}

fn set_measurement_vertex(geometry: &mut MeasurementGeometry, index: usize, point: Point2D) {
    match geometry {
        MeasurementGeometry::Line { start, end } => match index {
            0 => *start = point,
            1 => *end = point,
            _ => {}
        },
        MeasurementGeometry::Polyline { points } | MeasurementGeometry::Polygon { points } => {
            if let Some(vertex) = points.get_mut(index) {
                *vertex = point;
            }
        }
        MeasurementGeometry::Count { position } if index == 0 => *position = point,
        MeasurementGeometry::Count { .. } => {}
    }
}

fn set_markup_vertex(geometry: &mut PageMarkupGeometry, index: usize, point: Point2D) {
    match geometry {
        PageMarkupGeometry::Pen { points } => {
            if let Some(vertex) = points.get_mut(index) {
                *vertex = point;
            }
        }
        PageMarkupGeometry::RevisionCloud { bounds } => {
            let opposite = match index {
                0 => bounds.max,
                1 => Point2D::new(bounds.min.x, bounds.max.y),
                2 => bounds.min,
                3 => Point2D::new(bounds.max.x, bounds.min.y),
                _ => return,
            };
            bounds.min = Point2D::new(point.x.min(opposite.x), point.y.min(opposite.y));
            bounds.max = Point2D::new(point.x.max(opposite.x), point.y.max(opposite.y));
        }
        PageMarkupGeometry::Dimension { start, end, offset } => match index {
            0 => *start = point,
            1 => *end = point,
            2 => {
                *offset = Point2D::new(
                    point.x - (start.x + end.x) * 0.5,
                    point.y - (start.y + end.y) * 0.5,
                );
            }
            _ => {}
        },
    }
}

fn translate_measurement_geometry(geometry: &mut MeasurementGeometry, delta: Point2D) {
    match geometry {
        MeasurementGeometry::Line { start, end } => {
            translate_point(start, delta);
            translate_point(end, delta);
        }
        MeasurementGeometry::Polyline { points } | MeasurementGeometry::Polygon { points } => {
            for point in points {
                translate_point(point, delta);
            }
        }
        MeasurementGeometry::Count { position } => translate_point(position, delta),
    }
}

fn translate_markup_geometry(geometry: &mut PageMarkupGeometry, delta: Point2D) {
    match geometry {
        PageMarkupGeometry::Pen { points } => {
            for point in points {
                translate_point(point, delta);
            }
        }
        PageMarkupGeometry::RevisionCloud { bounds } => {
            translate_point(&mut bounds.min, delta);
            translate_point(&mut bounds.max, delta);
        }
        PageMarkupGeometry::Dimension { start, end, .. } => {
            translate_point(start, delta);
            translate_point(end, delta);
        }
    }
}

fn markup_distance_pixels(geometry: &PageMarkupGeometry, point: Point2D) -> f64 {
    match geometry {
        PageMarkupGeometry::Pen { points } if points.len() == 1 => point.distance_to(points[0]),
        PageMarkupGeometry::Pen { points } => path_distance(point, points, false),
        PageMarkupGeometry::RevisionCloud { bounds } => {
            if point.x >= bounds.min.x
                && point.x <= bounds.max.x
                && point.y >= bounds.min.y
                && point.y <= bounds.max.y
            {
                0.0
            } else {
                path_distance(point, &cloud_corners(*bounds), true)
            }
        }
        PageMarkupGeometry::Dimension { start, end, offset } => {
            let dimension_start = Point2D::new(start.x + offset.x, start.y + offset.y);
            let dimension_end = Point2D::new(end.x + offset.x, end.y + offset.y);
            [
                distance_to_segment(point, *start, dimension_start),
                distance_to_segment(point, dimension_start, dimension_end),
                distance_to_segment(point, dimension_end, *end),
            ]
            .into_iter()
            .fold(f64::INFINITY, f64::min)
        }
    }
}

fn point_in_polygon(point: Point2D, points: &[Point2D]) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut previous = *points.last().expect("polygon has at least three points");
    for current in points.iter().copied() {
        let crosses = (current.y > point.y) != (previous.y > point.y)
            && point.x
                < (previous.x - current.x) * (point.y - current.y) / (previous.y - current.y)
                    + current.x;
        if crosses {
            inside = !inside;
        }
        previous = current;
    }
    inside
}

fn pdfium_api_lock() -> std::sync::MutexGuard<'static, ()> {
    static PDFIUM_API_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    PDFIUM_API_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn log_pdf_import_stage(stage: &str, details: impl AsRef<str>) {
    use std::io::Write;

    let log_path = std::env::temp_dir().join("PlanCrawler-pdf-import.log");
    if let Ok(mut log) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
        let _ = writeln!(
            log,
            "{} | {} | {}",
            chrono::Utc::now().to_rfc3339(),
            stage,
            details.as_ref()
        );
    }
}

fn init_pdfium() -> Result<Pdfium, String> {
    let _pdfium_guard = pdfium_api_lock();
    let library_path = Pdfium::pdfium_platform_library_name_at_path("./");
    let bindings = Pdfium::bind_to_library(library_path)
        .or_else(|_| Pdfium::bind_to_system_library())
        .map_err(|error| error.to_string())?;
    Ok(Pdfium::new(bindings))
}

fn render_pdf_thumbnail(
    pdfium: &Pdfium,
    path: &Path,
    page_index: usize,
) -> Result<image::DynamicImage, String> {
    render_pdf_page_at_size(pdfium, path, page_index, 120, 160)
}

fn render_pdf_page_svg(
    path: &Path,
    page_index: usize,
) -> Result<([f64; 2], resvg::usvg::Tree), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let document = zpdf::PdfDocument::open(bytes).map_err(|error| error.to_string())?;
    if page_index >= document.page_count() {
        return Err(format!(
            "page {} is outside the document's {} pages",
            page_index + 1,
            document.page_count()
        ));
    }

    let interpreted =
        zpdf::interpret_page(&document, page_index, zpdf::PageInterpretOptions::default())
            .map_err(|error| error.to_string())?;
    interpreted
        .ensure_complete()
        .map_err(|error| format!("PDF interpreter reported incomplete page content: {error}"))?;

    let page_rect = interpreted.display_list.page_rect;
    let page_width = page_rect.width();
    let page_height = page_rect.height();
    if !page_width.is_finite()
        || !page_height.is_finite()
        || page_width <= 0.0
        || page_height <= 0.0
    {
        return Err("PDF page has invalid vector dimensions".to_owned());
    }

    let svg = zpdf_svg_export::display_list_to_svg(
        &interpreted.display_list,
        &interpreted.fonts,
        &interpreted.images,
        &zpdf_svg_export::SvgOptions::default(),
    );
    let svg_tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default())
        .map_err(|error| format!("could not parse exported vector page: {error}"))?;
    Ok(([page_width, page_height], svg_tree))
}

fn render_pdf_page_at_size(
    pdfium: &Pdfium,
    path: &Path,
    page_index: usize,
    target_width: i32,
    maximum_height: i32,
) -> Result<image::DynamicImage, String> {
    log_pdf_import_stage(
        "render waiting for PDFium lock",
        format!("page={} target_width={target_width}", page_index + 1),
    );
    let _pdfium_guard = pdfium_api_lock();
    log_pdf_import_stage(
        "render opening PDF",
        format!("page={} target_width={target_width}", page_index + 1),
    );
    let document = pdfium.load_pdf_from_file(path, None).map_err(|error| {
        log_pdf_import_stage("render PDF open failed", error.to_string());
        error.to_string()
    })?;
    log_pdf_import_stage("render PDF opened", format!("page={}", page_index + 1));
    let page = document.pages().get(page_index as _).map_err(|error| {
        log_pdf_import_stage("render page lookup failed", error.to_string());
        error.to_string()
    })?;
    log_pdf_import_stage("render page acquired", format!("page={}", page_index + 1));
    let config = PdfRenderConfig::new()
        .set_target_width(target_width)
        .set_maximum_height(maximum_height);
    let bitmap = page.render_with_config(&config).map_err(|error| {
        log_pdf_import_stage("PDF page render failed", error.to_string());
        error.to_string()
    })?;
    log_pdf_import_stage(
        "PDF page render complete",
        format!("page={}", page_index + 1),
    );
    let image = bitmap.as_image().map_err(|error| {
        log_pdf_import_stage("PDF bitmap conversion failed", error.to_string());
        error.to_string()
    })?;
    log_pdf_import_stage(
        "PDF bitmap conversion complete",
        format!("page={}", page_index + 1),
    );
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takeoff_drawing_tools_map_to_compatible_item_kinds() {
        assert_eq!(
            takeoff_kind_for_tool(ToolMode::Length),
            Some(TakeoffKind::Linear)
        );
        assert_eq!(
            takeoff_kind_for_tool(ToolMode::Perimeter),
            Some(TakeoffKind::Linear)
        );
        assert_eq!(
            takeoff_kind_for_tool(ToolMode::Area),
            Some(TakeoffKind::Area)
        );
        assert_eq!(
            takeoff_kind_for_tool(ToolMode::Count),
            Some(TakeoffKind::Count)
        );
        assert_eq!(takeoff_kind_for_tool(ToolMode::Dimension), None);
        assert!(takeoff_kind_matches_tool(
            ToolMode::Area,
            TakeoffKind::Volume
        ));
        assert!(!takeoff_kind_matches_tool(
            ToolMode::Length,
            TakeoffKind::Area
        ));
    }

    #[test]
    fn automatic_takeoff_names_avoid_existing_item_names() {
        let mut project = Project::new("Test");
        assert_eq!(
            next_automatic_takeoff_name(&project, TakeoffKind::Linear),
            "Linear takeoff"
        );
        project.add_takeoff_item(TakeoffItem::new("Linear takeoff", TakeoffKind::Linear));
        assert_eq!(
            next_automatic_takeoff_name(&project, TakeoffKind::Linear),
            "Linear takeoff 2"
        );
    }

    #[test]
    fn dimension_offset_is_perpendicular_and_tracks_both_sides() {
        let start = Point2D::new(10.0, 10.0);
        let end = Point2D::new(110.0, 10.0);
        let above = dimension_offset(start, end, Point2D::new(50.0, 30.0)).unwrap();
        let below = dimension_offset(start, end, Point2D::new(50.0, -10.0)).unwrap();
        assert!(above.x.abs() < 1e-9);
        assert!((above.y - 20.0).abs() < 1e-9);
        assert!(below.x.abs() < 1e-9);
        assert!((below.y + 20.0).abs() < 1e-9);
        assert!(dimension_offset(start, start, Point2D::new(20.0, 20.0)).is_none());
        assert!(dimension_offset(start, end, Point2D::new(50.0, 10.0)).is_none());
    }

    #[test]
    fn dimension_markup_is_selectable_and_has_three_edit_handles() {
        let geometry = PageMarkupGeometry::Dimension {
            start: Point2D::new(10.0, 10.0),
            end: Point2D::new(110.0, 10.0),
            offset: Point2D::new(0.0, 20.0),
        };
        assert_eq!(
            markup_distance_pixels(&geometry, Point2D::new(60.0, 30.0)),
            0.0
        );
        assert_eq!(
            nearest_markup_vertex(&geometry, Point2D::new(60.0, 30.0), 0.01).map(|hit| hit.0),
            Some(2)
        );
    }

    #[test]
    fn dimension_markup_translation_moves_endpoints_but_preserves_offset() {
        let mut geometry = PageMarkupGeometry::Dimension {
            start: Point2D::new(10.0, 10.0),
            end: Point2D::new(110.0, 10.0),
            offset: Point2D::new(0.0, 20.0),
        };
        translate_markup_geometry(&mut geometry, Point2D::new(5.0, -3.0));
        match geometry {
            PageMarkupGeometry::Dimension { start, end, offset } => {
                assert_eq!(start, Point2D::new(15.0, 7.0));
                assert_eq!(end, Point2D::new(115.0, 7.0));
                assert_eq!(offset, Point2D::new(0.0, 20.0));
            }
            _ => panic!("expected dimension markup"),
        }
    }

    #[test]
    fn vector_tile_scale_buckets_reuse_tiles_across_small_zoom_changes() {
        assert_eq!(vector_tile_scale_bucket(1.0), 0);
        assert_eq!(vector_tile_scale_bucket(1.05), 0);
        assert_eq!(vector_tile_scale_bucket(1.10), 2);
        assert_eq!(vector_tile_scale_bucket(0.5), -8);
        assert_eq!(vector_tile_scale_bucket(2.0), 8);
    }

    #[test]
    fn newer_tile_requests_replace_obsolete_queued_work_and_deduplicate() {
        let old = VectorTileKey {
            scale_bucket: 0,
            x: 0,
            y: 0,
        };
        let current = VectorTileKey {
            scale_bucket: 2,
            x: 4,
            y: 5,
        };
        let next = VectorTileKey {
            scale_bucket: 2,
            x: 5,
            y: 5,
        };
        let mut pending = VecDeque::from([old]);

        replace_pending_tile_request(&mut pending, vec![current, next, current]);

        assert_eq!(pending, VecDeque::from([current, next]));
        replace_pending_tile_request(&mut pending, Vec::new());
        assert!(pending.is_empty());
    }

    #[test]
    fn visible_tiles_are_prioritized_from_the_viewport_center() {
        let mut tiles = vec![
            VectorTileKey {
                scale_bucket: 0,
                x: 0,
                y: 0,
            },
            VectorTileKey {
                scale_bucket: 0,
                x: 3,
                y: 3,
            },
            VectorTileKey {
                scale_bucket: 0,
                x: 2,
                y: 2,
            },
            VectorTileKey {
                scale_bucket: 0,
                x: 1,
                y: 1,
            },
        ];

        prioritize_tiles_near_center(&mut tiles, 2.5, 2.5);

        assert_eq!(tiles[0].x, 2);
        assert_eq!(tiles[0].y, 2);
    }

    #[test]
    fn visible_tile_set_comparison_ignores_priority_order() {
        let first = VectorTileKey {
            scale_bucket: 0,
            x: 0,
            y: 0,
        };
        let second = VectorTileKey {
            scale_bucket: 0,
            x: 1,
            y: 0,
        };
        assert!(same_tile_set(&[first, second], &[second, first]));
        assert!(!same_tile_set(&[first], &[second]));
    }

    #[test]
    fn spatially_culled_tiles_match_full_tree_rendering_and_keep_effect_groups_intact() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="512" viewBox="0 0 1024 512">
            <rect x="0" y="0" width="1024" height="512" fill="#ffffff"/>
            <path d="M 10 10 L 600 400" fill="none" stroke="#111111" stroke-width="3"/>
            <g transform="translate(420 30)">
                <path d="M 0 0 L 180 100 L 0 100 Z" fill="#cc2200"/>
            </g>
            <g id="opacity-effect-group" opacity="0.45">
                <rect x="460" y="40" width="140" height="140" fill="#0000cc"/>
                <circle cx="520" cy="110" r="34" fill="#00aa00"/>
            </g>
            <defs>
                <clipPath id="tile-clip">
                    <rect x="440" y="200" width="120" height="90"/>
                </clipPath>
            </defs>
            <g id="clipped-effect-group" clip-path="url(#tile-clip)">
                <rect x="400" y="180" width="240" height="140" fill="#aa00aa"/>
            </g>
            <g transform="translate(820 220)">
                <path d="M 0 0 L 160 0 L 80 120 Z" fill="#222222"/>
            </g>
        </svg>"##;
        let tree = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default()).unwrap();
        let index = VectorSceneIndex::build(&tree);

        assert!(index.contains_node_id(&tree, "opacity-effect-group"));
        assert!(index.contains_node_id(&tree, "clipped-effect-group"));

        for tile_x in [0_i32, 1_i32] {
            let key = VectorTileKey {
                scale_bucket: 0,
                x: tile_x,
                y: 0,
            };
            let actual = render_indexed_vector_tile(&tree, &index, key).unwrap();

            let mut reference =
                resvg::tiny_skia::Pixmap::new(VECTOR_TILE_PIXELS, VECTOR_TILE_PIXELS).unwrap();
            let reference_transform = resvg::tiny_skia::Transform::from_scale(1.0, 1.0)
                .post_translate(
                    -(tile_x as f32 * VECTOR_TILE_SIZE as f32) + VECTOR_TILE_GUTTER as f32,
                    VECTOR_TILE_GUTTER as f32,
                );
            resvg::render(&tree, reference_transform, &mut reference.as_mut());

            assert_eq!(
                actual.as_slice(),
                reference.data(),
                "indexed tile {tile_x} differs from a full-scene render"
            );
        }
    }

    #[test]
    fn spatial_index_returns_only_objects_that_can_intersect_a_tile() {
        let mut svg = String::from(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="4096" height="512" viewBox="0 0 4096 512">"#,
        );
        for x in (0..4096).step_by(64) {
            use std::fmt::Write as _;
            write!(
                &mut svg,
                r##"<rect x="{x}" y="30" width="24" height="24" fill="#111111"/>"##
            )
            .unwrap();
        }
        svg.push_str("</svg>");

        let tree =
            resvg::usvg::Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default()).unwrap();
        let index = VectorSceneIndex::build(&tree);
        let candidates = index.query(VectorSceneBounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 512.0,
            max_y: 512.0,
        });

        assert!(index.items.len() >= 60);
        assert!(candidates.len() < index.items.len() / 3);
    }

    #[test]
    fn project_relative_pdf_paths_resolve_beside_the_project_file() {
        let directory = tempfile::tempdir().unwrap();
        let pdf_path = directory.path().join("sheet.pdf");
        std::fs::write(&pdf_path, b"placeholder").unwrap();
        let project_path = directory.path().join("estimate.plan");
        let mut project = Project::new("Relative source");
        let mut drawing = Drawing::new("Sheet".to_owned(), "sheet.pdf".to_owned(), 1);
        drawing.source_path = "sheet.pdf".to_owned();
        project.add_drawing(drawing);

        let missing = resolve_project_drawing_paths(&mut project, Some(&project_path));

        assert_eq!(missing, 0);
        assert_eq!(
            PathBuf::from(&project.drawings[0].source_path),
            pdf_path.canonicalize().unwrap()
        );
    }

    #[test]
    fn unresolved_project_relative_pdf_paths_are_reported_without_rewriting() {
        let directory = tempfile::tempdir().unwrap();
        let project_path = directory.path().join("estimate.plan");
        let mut project = Project::new("Missing source");
        let drawing = Drawing::new("Sheet".to_owned(), "missing/sheet.pdf".to_owned(), 1);
        project.add_drawing(drawing);

        let missing = resolve_project_drawing_paths(&mut project, Some(&project_path));

        assert_eq!(missing, 1);
        assert_eq!(project.drawings[0].source_path, "missing/sheet.pdf");
    }

    #[test]
    fn arc_midpoint_generates_a_curve_through_the_selected_midpoint() {
        let points = [
            Point2D::new(0.0, 0.0),
            Point2D::new(50.0, -25.0),
            Point2D::new(100.0, 0.0),
        ];
        let curve = expand_arc_midpoints(&points, &[1]);
        assert!(curve.len() > points.len());
        assert!(
            curve
                .iter()
                .any(|point| point.distance_to(points[1]) < 1e-6)
        );
        assert_eq!(curve.first(), Some(&points[0]));
        assert_eq!(curve.last(), Some(&points[2]));
    }

    #[test]
    fn pending_arc_path_renders_the_curve_without_control_leg_segments() {
        let points = [
            Point2D::new(0.0, 0.0),
            Point2D::new(50.0, -25.0),
            Point2D::new(100.0, 0.0),
        ];

        let path = pending_arc_path_points(&points, &[1]);

        assert!(path.len() > points.len());
        assert_eq!(path.first(), Some(&points[0]));
        assert_eq!(path.last(), Some(&points[2]));
        assert!(path.iter().any(|point| point.distance_to(points[1]) < 1e-6));
        assert!(!path.windows(2).any(|segment| {
            (segment[0] == points[0] && segment[1] == points[1])
                || (segment[0] == points[1] && segment[1] == points[2])
        }));
    }

    #[test]
    fn pending_arc_path_hides_an_unfinished_midpoint_control_leg() {
        let start = Point2D::new(0.0, 0.0);
        let midpoint = Point2D::new(50.0, -25.0);
        let previous = Point2D::new(-40.0, 10.0);

        assert_eq!(
            pending_arc_path_points(&[start, midpoint], &[1]),
            vec![start]
        );
        assert_eq!(
            pending_arc_path_points(&[previous, start, midpoint], &[2]),
            vec![previous, start]
        );
    }

    #[test]
    fn w_shortcut_finishes_each_pending_takeoff_path() {
        assert_eq!(
            w_shortcut_action(ToolMode::Length, true, false),
            WShortcutAction::FinishLength
        );
        assert_eq!(
            w_shortcut_action(ToolMode::Area, true, false),
            WShortcutAction::FinishArea
        );
        assert_eq!(
            w_shortcut_action(ToolMode::Perimeter, true, false),
            WShortcutAction::FinishPerimeter
        );
    }

    #[test]
    fn w_shortcut_finishes_pending_pen_and_revision_cloud_markups() {
        assert_eq!(
            w_shortcut_action(ToolMode::Pen, true, true),
            WShortcutAction::FinishPenMarkup
        );
        assert_eq!(
            w_shortcut_action(ToolMode::RevisionCloud, true, false),
            WShortcutAction::FinishRevisionCloud
        );
    }

    #[test]
    fn w_shortcut_starts_takeoff_drawing_when_no_action_is_pending() {
        for mode in [
            ToolMode::Select,
            ToolMode::Length,
            ToolMode::Area,
            ToolMode::Perimeter,
            ToolMode::Count,
            ToolMode::Pen,
            ToolMode::RevisionCloud,
        ] {
            assert_eq!(
                w_shortcut_action(mode, false, false),
                WShortcutAction::StartSelectedTakeoff
            );
        }
    }

    #[test]
    fn selected_takeoff_kind_starts_its_matching_drawing_tool() {
        assert_eq!(
            drawing_tool_for_takeoff_kind(TakeoffKind::Linear),
            ToolMode::Length
        );
        assert_eq!(
            drawing_tool_for_takeoff_kind(TakeoffKind::Area),
            ToolMode::Area
        );
        assert_eq!(
            drawing_tool_for_takeoff_kind(TakeoffKind::Volume),
            ToolMode::Area
        );
        assert_eq!(
            drawing_tool_for_takeoff_kind(TakeoffKind::Count),
            ToolMode::Count
        );
    }

    #[test]
    fn w_shortcut_does_not_finish_calibration_before_second_endpoint() {
        assert_eq!(
            w_shortcut_action(ToolMode::Calibrate, true, false),
            WShortcutAction::AwaitCalibrationEndpoint
        );
    }

    #[test]
    fn shift_snapping_constrains_segments_to_45_degree_increments() {
        let origin = Point2D::new(10.0, 10.0);
        let horizontal = snap_point_to_45_degrees(origin, Point2D::new(90.0, 20.0), 1.0, 1.0);
        assert!((horizontal.y - origin.y).abs() < 1e-9);

        let diagonal = snap_point_to_45_degrees(origin, Point2D::new(80.0, 80.0), 1.0, 1.0);
        assert!(((diagonal.x - origin.x) - (diagonal.y - origin.y)).abs() < 1e-9);

        let vertical = snap_point_to_45_degrees(origin, Point2D::new(20.0, 95.0), 1.0, 1.0);
        assert!((vertical.x - origin.x).abs() < 1e-9);

        let anisotropic = snap_point_to_45_degrees(origin, Point2D::new(90.0, 40.0), 0.1, 0.2);
        assert!(
            (((anisotropic.x - origin.x) * 0.1) - ((anisotropic.y - origin.y) * 0.2)).abs() < 1e-9
        );
    }

    #[test]
    fn zoom_changes_screen_coordinates_but_not_page_coordinates_or_page_scale() {
        let page_point = Point2D::new(640.0, 880.0);
        let fitted = Rect::from_min_size(Pos2::new(20.0, 30.0), Vec2::new(800.0, 1100.0));
        let zoomed = Rect::from_min_size(Pos2::new(-260.0, -355.0), Vec2::new(1600.0, 2200.0));

        let fitted_screen = page_point_to_screen(page_point, fitted, [1600, 2200]);
        let zoomed_screen = page_point_to_screen(page_point, zoomed, [1600, 2200]);
        assert_ne!(fitted_screen, zoomed_screen);

        let fitted_page = screen_point_to_page(fitted_screen, fitted, [1600, 2200]);
        let zoomed_page = screen_point_to_page(zoomed_screen, zoomed, [1600, 2200]);
        assert!((fitted_page.x - page_point.x).abs() < 1e-4);
        assert!((fitted_page.y - page_point.y).abs() < 1e-4);
        assert!((zoomed_page.x - page_point.x).abs() < 1e-4);
        assert!((zoomed_page.y - page_point.y).abs() < 1e-4);
    }

    #[test]
    fn higher_resolution_pdf_texture_keeps_legacy_logical_page_coordinates() {
        let page_point = Point2D::new(640.0, 880.0);
        let image_rect = Rect::from_min_size(Pos2::new(20.0, 30.0), Vec2::new(800.0, 1100.0));
        let logical_size = [1600, 2200];
        let legacy_render_size = [1600, 2200];
        let high_resolution_render_size = [3200, 4400];

        let legacy_screen = page_point_to_screen(page_point, image_rect, logical_size);
        let high_resolution_screen = page_point_to_screen(page_point, image_rect, logical_size);
        assert_eq!(legacy_screen, high_resolution_screen);
        assert_ne!(legacy_render_size, high_resolution_render_size);

        let recovered = screen_point_to_page(high_resolution_screen, image_rect, logical_size);
        assert!((recovered.x - page_point.x).abs() < 1e-4);
        assert!((recovered.y - page_point.y).abs() < 1e-4);
    }

    #[test]
    fn csv_fields_quote_delimiters_quotes_and_newlines() {
        assert_eq!(csv_escape_field("Concrete"), "Concrete");
        assert_eq!(
            csv_escape_field("Concrete, 3000 PSI"),
            "\"Concrete, 3000 PSI\""
        );
        assert_eq!(csv_escape_field("Curb \"A\""), "\"Curb \"\"A\"\"\"");
    }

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

    #[test]
    fn polygons_are_selectable_from_their_interior() {
        let polygon = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
                Point2D::new(0.0, 100.0),
            ],
        };
        assert_eq!(
            measurement_distance_pixels(&polygon, Point2D::new(50.0, 50.0)),
            0.0
        );
    }

    #[test]
    fn single_click_pen_dot_is_selectable() {
        let dot = PageMarkupGeometry::Pen {
            points: vec![Point2D::new(12.0, 18.0)],
        };
        assert_eq!(markup_distance_pixels(&dot, Point2D::new(12.0, 18.0)), 0.0);
        assert_eq!(markup_distance_pixels(&dot, Point2D::new(15.0, 22.0)), 5.0);
    }

    #[test]
    fn revision_cloud_hit_test_includes_its_interior_and_control_points() {
        let cloud = PageMarkupGeometry::RevisionCloud {
            bounds: MarkupBounds::from_corners(
                Point2D::new(10.0, 20.0),
                Point2D::new(110.0, 120.0),
            ),
        };
        assert_eq!(
            markup_distance_pixels(&cloud, Point2D::new(60.0, 70.0)),
            0.0
        );
        assert_eq!(
            nearest_markup_vertex(&cloud, Point2D::new(10.0, 20.0), 0.01).map(|value| value.0),
            Some(0)
        );
    }

    #[test]
    fn vector_point_insert_and_remove_preserve_minimum_path_length() {
        let mut path = MeasurementGeometry::Polyline {
            points: vec![Point2D::new(0.0, 0.0), Point2D::new(100.0, 0.0)],
        };
        let index = insert_measurement_vertex(&mut path, Point2D::new(50.0, 2.0), 3.0);
        assert_eq!(index, Some(1));
        assert!(remove_measurement_vertex(&mut path, 1));
        assert!(!remove_measurement_vertex(&mut path, 0));

        let mut polygon = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
            ],
        };
        assert!(!remove_measurement_vertex(&mut polygon, 0));
    }

    #[test]
    fn pen_markup_vector_points_can_be_inserted_and_removed() {
        let mut stroke = PageMarkupGeometry::Pen {
            points: vec![Point2D::new(0.0, 0.0), Point2D::new(100.0, 0.0)],
        };
        let index = insert_markup_vertex(&mut stroke, Point2D::new(50.0, 1.0), 2.0);
        assert_eq!(index, Some(1));
        assert!(remove_markup_vertex(&mut stroke, 1));
        assert!(!remove_markup_vertex(&mut stroke, 0));
    }

    #[test]
    fn moving_a_revision_cloud_corner_resizes_the_cloud_from_the_opposite_corner() {
        let mut geometry = PageMarkupGeometry::RevisionCloud {
            bounds: MarkupBounds::from_corners(
                Point2D::new(10.0, 20.0),
                Point2D::new(110.0, 120.0),
            ),
        };
        set_markup_vertex(&mut geometry, 0, Point2D::new(5.0, 15.0));
        match geometry {
            PageMarkupGeometry::RevisionCloud { bounds } => {
                assert_eq!(bounds.min, Point2D::new(5.0, 15.0));
                assert_eq!(bounds.max, Point2D::new(110.0, 120.0));
            }
            PageMarkupGeometry::Pen { .. } | PageMarkupGeometry::Dimension { .. } => {
                panic!("expected revision cloud")
            }
        }
    }

    #[test]
    fn moving_a_markup_vertex_updates_its_geometry() {
        let mut geometry = PageMarkupGeometry::Pen {
            points: vec![Point2D::new(0.0, 0.0), Point2D::new(30.0, 0.0)],
        };
        set_markup_vertex(&mut geometry, 1, Point2D::new(30.0, 20.0));
        match geometry {
            PageMarkupGeometry::Pen { points } => {
                assert_eq!(points[1], Point2D::new(30.0, 20.0));
            }
            PageMarkupGeometry::RevisionCloud { .. } | PageMarkupGeometry::Dimension { .. } => {
                panic!("expected pen geometry")
            }
        }
    }

    #[test]
    fn escape_defaults_to_cancel_and_pan_selection_tool() {
        let bindings = default_key_bindings();
        let escape = bindings
            .get(&ShortcutAction::EscapeToSelect)
            .and_then(Option::as_ref)
            .expect("Escape should have a default binding");
        assert_eq!(escape.key, "Escape");
        assert!(escape.label().contains("Escape"));
    }

    #[test]
    fn keyboard_shortcuts_persist_custom_bindings_and_unassigned_actions() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("keyboard-shortcuts.tsv");
        let mut bindings = default_key_bindings();
        bindings.insert(
            ShortcutAction::SelectTool,
            Some(KeyBinding::new("Q", false, true, false)),
        );
        bindings.insert(
            ShortcutAction::DimensionTool,
            Some(KeyBinding::new("D", false, false, true)),
        );
        bindings.insert(ShortcutAction::PenTool, None);

        save_key_bindings(&bindings, &path).unwrap();
        let loaded = load_key_bindings(&path).unwrap();
        assert_eq!(loaded, bindings);
    }

    #[test]
    fn shortcut_conflicts_are_rejected_except_contextual_area_arc_pair() {
        let bindings = default_key_bindings();
        let area_binding = bindings
            .get(&ShortcutAction::AreaTool)
            .and_then(Option::as_ref)
            .unwrap()
            .clone();

        assert_eq!(
            shortcut_binding_conflict(ShortcutAction::ArcPoint, &area_binding, &bindings),
            None
        );
        assert_eq!(
            shortcut_binding_conflict(ShortcutAction::PenTool, &area_binding, &bindings),
            Some(ShortcutAction::AreaTool)
        );
    }

    #[test]
    fn every_shortcut_action_has_a_stable_settings_identifier() {
        for action in ShortcutAction::ALL {
            assert_eq!(ShortcutAction::from_id(action.id()), Some(action));
        }
        assert_eq!(ShortcutAction::ALL.len(), 25);
    }
}
