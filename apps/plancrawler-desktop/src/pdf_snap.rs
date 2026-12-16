use std::collections::{HashMap, HashSet};

use plancrawler_core::Point2D;
use resvg::{
    tiny_skia::{PathSegment, Point},
    usvg::{Node, Tree},
};

const SNAP_GRID_CELL_SIZE: f64 = 128.0;
const SNAP_MAX_ITEM_CELLS: i64 = 64;
const SNAP_MAX_QUERY_CELLS: i64 = 1024;
const SNAP_CURVE_FLATNESS: f64 = 0.2;
const SNAP_CURVE_MAX_DEPTH: u8 = 10;
const SNAP_MAX_INTERSECTION_SEGMENTS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SnapKind {
    Endpoint,
    Midpoint,
    Intersection,
    Nearest,
    Center,
    Quadrant,
}

impl SnapKind {
    pub(crate) fn short_label(self) -> &'static str {
        match self {
            Self::Endpoint => "END",
            Self::Midpoint => "MID",
            Self::Intersection => "INT",
            Self::Nearest => "NEA",
            Self::Center => "CEN",
            Self::Quadrant => "QUA",
        }
    }

    fn priority(self) -> u8 {
        match self {
            Self::Endpoint => 0,
            Self::Intersection => 1,
            Self::Midpoint => 2,
            Self::Center => 3,
            Self::Quadrant => 4,
            Self::Nearest => 5,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SnapMatch {
    pub(crate) point: Point2D,
    pub(crate) kind: SnapKind,
    distance: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SnapSettings {
    pub(crate) enabled: bool,
    pub(crate) endpoint: bool,
    pub(crate) midpoint: bool,
    pub(crate) intersection: bool,
    pub(crate) nearest: bool,
    pub(crate) center: bool,
    pub(crate) quadrant: bool,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: true,
            midpoint: true,
            intersection: true,
            nearest: true,
            center: true,
            quadrant: true,
        }
    }
}

impl SnapSettings {
    fn allows(self, kind: SnapKind) -> bool {
        if !self.enabled {
            return false;
        }
        match kind {
            SnapKind::Endpoint => self.endpoint,
            SnapKind::Midpoint => self.midpoint,
            SnapKind::Intersection => self.intersection,
            SnapKind::Nearest => self.nearest,
            SnapKind::Center => self.center,
            SnapKind::Quadrant => self.quadrant,
        }
    }
}

#[derive(Clone, Copy)]
struct SnapBounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl SnapBounds {
    fn from_points(a: Point2D, b: Point2D) -> Self {
        Self {
            min_x: a.x.min(b.x),
            min_y: a.y.min(b.y),
            max_x: a.x.max(b.x),
            max_y: a.y.max(b.y),
        }
    }

    fn around(point: Point2D, radius: f64) -> Self {
        Self {
            min_x: point.x - radius,
            min_y: point.y - radius,
            max_x: point.x + radius,
            max_y: point.y + radius,
        }
    }

    fn intersects(self, other: Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    fn cell_range(self) -> Option<(i32, i32, i32, i32)> {
        let min_x = (self.min_x / SNAP_GRID_CELL_SIZE).floor();
        let min_y = (self.min_y / SNAP_GRID_CELL_SIZE).floor();
        let max_x = (self.max_x / SNAP_GRID_CELL_SIZE).floor();
        let max_y = (self.max_y / SNAP_GRID_CELL_SIZE).floor();
        if ![min_x, min_y, max_x, max_y]
            .iter()
            .all(|value| value.is_finite())
            || min_x < i32::MIN as f64
            || min_y < i32::MIN as f64
            || max_x > i32::MAX as f64
            || max_y > i32::MAX as f64
        {
            return None;
        }
        Some((min_x as i32, min_y as i32, max_x as i32, max_y as i32))
    }

    fn cell_count(self) -> Option<i64> {
        let (min_x, min_y, max_x, max_y) = self.cell_range()?;
        Some(
            (i64::from(max_x) - i64::from(min_x) + 1)
                .saturating_mul(i64::from(max_y) - i64::from(min_y) + 1),
        )
    }
}

#[derive(Clone, Copy)]
struct SnapPointCandidate {
    point: Point2D,
    kind: SnapKind,
}

#[derive(Clone, Copy)]
struct SnapSegment {
    start: Point2D,
    end: Point2D,
    bounds: SnapBounds,
}

#[derive(Default)]
pub(crate) struct VectorSnapIndex {
    points: Vec<SnapPointCandidate>,
    point_cells: HashMap<(i32, i32), Vec<usize>>,
    point_overflow: Vec<usize>,
    segments: Vec<SnapSegment>,
    segment_cells: HashMap<(i32, i32), Vec<usize>>,
    segment_overflow: Vec<usize>,
}

impl VectorSnapIndex {
    /// Build an object-snap index from the same retained SVG tree used by the
    /// vector renderer. Coordinates are converted into the stable .plan
    /// logical page extent before they are indexed.
    pub(crate) fn build(tree: &Tree, logical_scale: [f64; 2]) -> Self {
        let mut index = Self::default();
        Self::collect_group(tree.root(), logical_scale, &mut index);
        index
    }

    fn collect_group(
        group: &resvg::usvg::Group,
        logical_scale: [f64; 2],
        index: &mut Self,
    ) {
        for node in group.children() {
            match node {
                Node::Group(child) => Self::collect_group(child, logical_scale, index),
                Node::Path(path)
                    if path.is_visible() && (path.fill().is_some() || path.stroke().is_some()) =>
                {
                    index.add_path(path, logical_scale);
                }
                Node::Path(_) | Node::Image(_) | Node::Text(_) => {}
            }
        }
    }

    fn add_path(&mut self, path: &resvg::usvg::Path, logical_scale: [f64; 2]) {
        let transform = path.abs_transform();
        let mut current = None;
        let mut contour_start = None;
        let mut contour_points = Vec::new();
        let mut contour_has_curve = false;

        let finish_contour = |index: &mut Self,
                              points: &mut Vec<Point2D>,
                              has_curve: &mut bool| {
            add_circle_snaps(points, *has_curve, index);
            points.clear();
            *has_curve = false;
        };

        for segment in path.data().segments() {
            match segment {
                PathSegment::MoveTo(point) => {
                    finish_contour(self, &mut contour_points, &mut contour_has_curve);
                    let point = transformed_point(transform, point, logical_scale);
                    current = Some(point);
                    contour_start = Some(point);
                    contour_points.push(point);
                    self.add_point(point, SnapKind::Endpoint);
                }
                PathSegment::LineTo(end) => {
                    let Some(start) = current else {
                        continue;
                    };
                    let end = transformed_point(transform, end, logical_scale);
                    self.add_segment(start, end);
                    self.add_point(end, SnapKind::Endpoint);
                    self.add_point(midpoint(start, end), SnapKind::Midpoint);
                    contour_points.push(end);
                    current = Some(end);
                }
                PathSegment::QuadTo(control, end) => {
                    let Some(start) = current else {
                        continue;
                    };
                    let control = transformed_point(transform, control, logical_scale);
                    let end = transformed_point(transform, end, logical_scale);
                    let mut flattened = Vec::new();
                    flatten_quad(
                        start,
                        control,
                        end,
                        SNAP_CURVE_FLATNESS,
                        0,
                        &mut flattened,
                    );
                    append_flattened_segments(self, start, &flattened, &mut contour_points);
                    self.add_point(end, SnapKind::Endpoint);
                    self.add_point(quad_at_half(start, control, end), SnapKind::Midpoint);
                    contour_has_curve = true;
                    current = Some(end);
                }
                PathSegment::CubicTo(control1, control2, end) => {
                    let Some(start) = current else {
                        continue;
                    };
                    let control1 = transformed_point(transform, control1, logical_scale);
                    let control2 = transformed_point(transform, control2, logical_scale);
                    let end = transformed_point(transform, end, logical_scale);
                    let mut flattened = Vec::new();
                    flatten_cubic(
                        start,
                        control1,
                        control2,
                        end,
                        SNAP_CURVE_FLATNESS,
                        0,
                        &mut flattened,
                    );
                    append_flattened_segments(self, start, &flattened, &mut contour_points);
                    self.add_point(end, SnapKind::Endpoint);
                    self.add_point(
                        cubic_at_half(start, control1, control2, end),
                        SnapKind::Midpoint,
                    );
                    contour_has_curve = true;
                    current = Some(end);
                }
                PathSegment::Close => {
                    if let (Some(start), Some(end)) = (current, contour_start) {
                        self.add_segment(start, end);
                        if contour_points
                            .last()
                            .is_none_or(|last| last.distance_to(end) > 1e-6)
                        {
                            contour_points.push(end);
                        }
                        current = Some(end);
                    }
                    finish_contour(self, &mut contour_points, &mut contour_has_curve);
                    contour_start = None;
                }
            }
        }

        finish_contour(self, &mut contour_points, &mut contour_has_curve);
    }

    fn add_point(&mut self, point: Point2D, kind: SnapKind) {
        if !point.x.is_finite() || !point.y.is_finite() {
            return;
        }
        let id = self.points.len();
        self.points.push(SnapPointCandidate { point, kind });
        let cell_x = (point.x / SNAP_GRID_CELL_SIZE).floor();
        let cell_y = (point.y / SNAP_GRID_CELL_SIZE).floor();
        if !cell_x.is_finite()
            || !cell_y.is_finite()
            || cell_x < i32::MIN as f64
            || cell_x > i32::MAX as f64
            || cell_y < i32::MIN as f64
            || cell_y > i32::MAX as f64
        {
            self.point_overflow.push(id);
            return;
        }
        self.point_cells
            .entry((cell_x as i32, cell_y as i32))
            .or_default()
            .push(id);
    }

    fn add_segment(&mut self, start: Point2D, end: Point2D) {
        if !start.x.is_finite()
            || !start.y.is_finite()
            || !end.x.is_finite()
            || !end.y.is_finite()
            || start.distance_to(end) <= f64::EPSILON
        {
            return;
        }
        let bounds = SnapBounds::from_points(start, end);
        let id = self.segments.len();
        self.segments.push(SnapSegment {
            start,
            end,
            bounds,
        });
        let Some((min_x, min_y, max_x, max_y)) = bounds.cell_range() else {
            self.segment_overflow.push(id);
            return;
        };
        if bounds.cell_count().is_none_or(|count| {
            count <= 0 || count > SNAP_MAX_ITEM_CELLS
        }) {
            self.segment_overflow.push(id);
            return;
        }
        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                self.segment_cells
                    .entry((cell_x, cell_y))
                    .or_default()
                    .push(id);
            }
        }
    }

    pub(crate) fn snap(
        &self,
        point: Point2D,
        tolerance: f64,
        settings: SnapSettings,
    ) -> Option<SnapMatch> {
        if !settings.enabled || !tolerance.is_finite() || tolerance <= 0.0 {
            return None;
        }
        let bounds = SnapBounds::around(point, tolerance);
        let mut best = None;

        for point_id in self.query_points(bounds) {
            let candidate = self.points[point_id];
            if settings.allows(candidate.kind) {
                self.consider(candidate.point, candidate.kind, point, tolerance, &mut best);
            }
        }

        if !settings.nearest && !settings.intersection {
            return best;
        }

        let segment_ids = self.query_segments(bounds);
        if settings.nearest {
            for segment_id in &segment_ids {
                let segment = self.segments[*segment_id];
                let nearest = nearest_on_segment(point, segment.start, segment.end);
                self.consider(
                    nearest,
                    SnapKind::Nearest,
                    point,
                    tolerance,
                    &mut best,
                );
            }
        }

        if settings.intersection && segment_ids.len() >= 2 {
            let mut nearby: Vec<usize> = segment_ids
                .into_iter()
                .filter(|segment_id| {
                    let segment = self.segments[*segment_id];
                    distance_to_segment(point, segment.start, segment.end) <= tolerance
                })
                .collect();
            nearby.sort_by(|left, right| {
                let left = self.segments[*left];
                let right = self.segments[*right];
                distance_to_segment(point, left.start, left.end)
                    .total_cmp(&distance_to_segment(point, right.start, right.end))
            });
            nearby.truncate(SNAP_MAX_INTERSECTION_SEGMENTS);

            for (offset, left_id) in nearby.iter().copied().enumerate() {
                let left = self.segments[left_id];
                for right_id in nearby.iter().copied().skip(offset + 1) {
                    let right = self.segments[right_id];
                    let Some(intersection) =
                        segment_intersection(left.start, left.end, right.start, right.end)
                    else {
                        continue;
                    };
                    self.consider(
                        intersection,
                        SnapKind::Intersection,
                        point,
                        tolerance,
                        &mut best,
                    );
                }
            }
        }

        best
    }

    fn consider(
        &self,
        candidate: Point2D,
        kind: SnapKind,
        cursor: Point2D,
        tolerance: f64,
        best: &mut Option<SnapMatch>,
    ) {
        let distance = candidate.distance_to(cursor);
        if distance > tolerance || !distance.is_finite() {
            return;
        }
        let replace = best.is_none_or(|current| {
            distance < current.distance - 0.05
                || ((distance - current.distance).abs() <= 0.05
                    && kind.priority() < current.kind.priority())
        });
        if replace {
            *best = Some(SnapMatch {
                point: candidate,
                kind,
                distance,
            });
        }
    }

    fn query_points(&self, bounds: SnapBounds) -> Vec<usize> {
        let mut candidates = self.point_overflow.clone();
        let Some((min_x, min_y, max_x, max_y)) = bounds.cell_range() else {
            return (0..self.points.len()).collect();
        };
        if bounds
            .cell_count()
            .is_none_or(|count| count <= 0 || count > SNAP_MAX_QUERY_CELLS)
        {
            return (0..self.points.len())
                .filter(|id| bounds.contains(self.points[*id].point))
                .collect();
        }

        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                if let Some(ids) = self.point_cells.get(&(cell_x, cell_y)) {
                    candidates.extend(ids.iter().copied());
                }
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        candidates.retain(|id| bounds.contains(self.points[*id].point));
        candidates
    }

    fn query_segments(&self, bounds: SnapBounds) -> Vec<usize> {
        let mut candidates = self.segment_overflow.clone();
        let Some((min_x, min_y, max_x, max_y)) = bounds.cell_range() else {
            return (0..self.segments.len()).collect();
        };
        if bounds
            .cell_count()
            .is_none_or(|count| count <= 0 || count > SNAP_MAX_QUERY_CELLS)
        {
            return (0..self.segments.len())
                .filter(|id| self.segments[*id].bounds.intersects(bounds))
                .collect();
        }

        for cell_y in min_y..=max_y {
            for cell_x in min_x..=max_x {
                if let Some(ids) = self.segment_cells.get(&(cell_x, cell_y)) {
                    candidates.extend(ids.iter().copied());
                }
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        candidates.retain(|id| self.segments[*id].bounds.intersects(bounds));
        candidates
    }

    #[cfg(test)]
    fn point_count(&self, kind: SnapKind) -> usize {
        self.points.iter().filter(|point| point.kind == kind).count()
    }

    #[cfg(test)]
    fn segment_count(&self) -> usize {
        self.segments.len()
    }
}

impl SnapBounds {
    fn contains(self, point: Point2D) -> bool {
        point.x >= self.min_x
            && point.x <= self.max_x
            && point.y >= self.min_y
            && point.y <= self.max_y
    }
}

fn transformed_point(
    transform: resvg::tiny_skia::Transform,
    mut point: Point,
    logical_scale: [f64; 2],
) -> Point2D {
    transform.map_point(&mut point);
    Point2D::new(
        f64::from(point.x) * logical_scale[0],
        f64::from(point.y) * logical_scale[1],
    )
}

fn append_flattened_segments(
    index: &mut VectorSnapIndex,
    start: Point2D,
    flattened: &[Point2D],
    contour_points: &mut Vec<Point2D>,
) {
    let mut previous = start;
    for point in flattened {
        index.add_segment(previous, *point);
        contour_points.push(*point);
        previous = *point;
    }
}

fn midpoint(a: Point2D, b: Point2D) -> Point2D {
    Point2D::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

fn lerp_point(a: Point2D, b: Point2D, t: f64) -> Point2D {
    Point2D::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
    )
}

fn quad_at_half(start: Point2D, control: Point2D, end: Point2D) -> Point2D {
    Point2D::new(
        0.25 * start.x + 0.5 * control.x + 0.25 * end.x,
        0.25 * start.y + 0.5 * control.y + 0.25 * end.y,
    )
}

fn cubic_at_half(
    start: Point2D,
    control1: Point2D,
    control2: Point2D,
    end: Point2D,
) -> Point2D {
    Point2D::new(
        0.125 * start.x + 0.375 * control1.x + 0.375 * control2.x + 0.125 * end.x,
        0.125 * start.y + 0.375 * control1.y + 0.375 * control2.y + 0.125 * end.y,
    )
}

fn flatten_quad(
    start: Point2D,
    control: Point2D,
    end: Point2D,
    tolerance: f64,
    depth: u8,
    output: &mut Vec<Point2D>,
) {
    if depth >= SNAP_CURVE_MAX_DEPTH
        || distance_to_segment(control, start, end) <= tolerance
    {
        output.push(end);
        return;
    }

    let a = midpoint(start, control);
    let b = midpoint(control, end);
    let middle = midpoint(a, b);
    flatten_quad(start, a, middle, tolerance, depth + 1, output);
    flatten_quad(middle, b, end, tolerance, depth + 1, output);
}

fn flatten_cubic(
    start: Point2D,
    control1: Point2D,
    control2: Point2D,
    end: Point2D,
    tolerance: f64,
    depth: u8,
    output: &mut Vec<Point2D>,
) {
    let flatness = distance_to_segment(control1, start, end)
        .max(distance_to_segment(control2, start, end));
    if depth >= SNAP_CURVE_MAX_DEPTH || flatness <= tolerance {
        output.push(end);
        return;
    }

    let p01 = midpoint(start, control1);
    let p12 = midpoint(control1, control2);
    let p23 = midpoint(control2, end);
    let p012 = midpoint(p01, p12);
    let p123 = midpoint(p12, p23);
    let middle = midpoint(p012, p123);
    flatten_cubic(start, p01, p012, middle, tolerance, depth + 1, output);
    flatten_cubic(middle, p123, p23, end, tolerance, depth + 1, output);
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
    let nearest = Point2D::new(start.x + projection * dx, start.y + projection * dy);
    point.distance_to(nearest)
}

fn nearest_on_segment(point: Point2D, start: Point2D, end: Point2D) -> Point2D {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length_squared = dx * dx + dy * dy;
    if length_squared <= f64::EPSILON {
        return start;
    }
    let projection =
        (((point.x - start.x) * dx + (point.y - start.y) * dy) / length_squared).clamp(0.0, 1.0);
    Point2D::new(start.x + projection * dx, start.y + projection * dy)
}

fn segment_intersection(
    a: Point2D,
    b: Point2D,
    c: Point2D,
    d: Point2D,
) -> Option<Point2D> {
    let r = Point2D::new(b.x - a.x, b.y - a.y);
    let s = Point2D::new(d.x - c.x, d.y - c.y);
    let denominator = cross(r, s);
    if denominator.abs() <= 1e-10 {
        return None;
    }
    let delta = Point2D::new(c.x - a.x, c.y - a.y);
    let t = cross(delta, s) / denominator;
    let u = cross(delta, r) / denominator;
    if (-1e-9..=1.0 + 1e-9).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&u) {
        Some(Point2D::new(a.x + t * r.x, a.y + t * r.y))
    } else {
        None
    }
}

fn cross(a: Point2D, b: Point2D) -> f64 {
    a.x * b.y - a.y * b.x
}

fn circle_from_three_points(
    a: Point2D,
    b: Point2D,
    c: Point2D,
) -> Option<(Point2D, f64)> {
    let determinant = 2.0
        * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if determinant.abs() <= 1e-9 {
        return None;
    }
    let a_sq = a.x * a.x + a.y * a.y;
    let b_sq = b.x * b.x + b.y * b.y;
    let c_sq = c.x * c.x + c.y * c.y;
    let center = Point2D::new(
        (a_sq * (b.y - c.y) + b_sq * (c.y - a.y) + c_sq * (a.y - b.y))
            / determinant,
        (a_sq * (c.x - b.x) + b_sq * (a.x - c.x) + c_sq * (b.x - a.x))
            / determinant,
    );
    let radius = center.distance_to(a);
    (radius.is_finite() && radius > 0.0).then_some((center, radius))
}

fn add_circle_snaps(
    points: &[Point2D],
    has_curve: bool,
    index: &mut VectorSnapIndex,
) {
    if !has_curve || points.len() < 6 {
        return;
    }
    let first = points[0];
    let second = points[points.len() / 3];
    let third = points[(points.len() * 2) / 3];
    let Some((center, radius)) = circle_from_three_points(first, second, third) else {
        return;
    };
    let residual_limit = 0.35_f64.max(radius * 0.012);
    if points
        .iter()
        .any(|point| (point.distance_to(center) - radius).abs() > residual_limit)
    {
        return;
    }

    let angular_coverage: f64 = points
        .windows(2)
        .map(|pair| {
            let a = (pair[0].y - center.y).atan2(pair[0].x - center.x);
            let b = (pair[1].y - center.y).atan2(pair[1].x - center.x);
            let delta = (b - a + std::f64::consts::PI)
                .rem_euclid(std::f64::consts::TAU)
                - std::f64::consts::PI;
            delta.abs()
        })
        .sum();
    if angular_coverage < 1.0 {
        return;
    }

    index.add_point(center, SnapKind::Center);
    let quadrant_points = [
        Point2D::new(center.x + radius, center.y),
        Point2D::new(center.x, center.y + radius),
        Point2D::new(center.x - radius, center.y),
        Point2D::new(center.x, center.y - radius),
    ];
    let quadrant_tolerance = 0.5_f64.max(radius * 0.015);
    for quadrant in quadrant_points {
        if points
            .iter()
            .any(|point| point.distance_to(quadrant) <= quadrant_tolerance)
        {
            index.add_point(quadrant, SnapKind::Quadrant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index_for(svg: &str) -> VectorSnapIndex {
        let tree =
            Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default()).unwrap();
        VectorSnapIndex::build(&tree, [1.0, 1.0])
    }

    fn only(kind: SnapKind) -> SnapSettings {
        SnapSettings {
            enabled: true,
            endpoint: kind == SnapKind::Endpoint,
            midpoint: kind == SnapKind::Midpoint,
            intersection: kind == SnapKind::Intersection,
            nearest: kind == SnapKind::Nearest,
            center: kind == SnapKind::Center,
            quadrant: kind == SnapKind::Quadrant,
        }
    }

    #[test]
    fn endpoint_and_midpoint_snaps_use_path_coordinates() {
        let index = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
                <path d="M 10 20 L 110 20" fill="none" stroke="black" stroke-width="2"/>
            </svg>"#,
        );
        let endpoint = index
            .snap(
                Point2D::new(11.0, 20.0),
                3.0,
                only(SnapKind::Endpoint),
            )
            .unwrap();
        assert_eq!(endpoint.kind, SnapKind::Endpoint);
        assert!(endpoint.point.distance_to(Point2D::new(10.0, 20.0)) < 1e-6);

        let midpoint = index
            .snap(
                Point2D::new(59.0, 21.0),
                3.0,
                only(SnapKind::Midpoint),
            )
            .unwrap();
        assert_eq!(midpoint.kind, SnapKind::Midpoint);
        assert!(midpoint.point.distance_to(Point2D::new(60.0, 20.0)) < 1e-6);
    }

    #[test]
    fn transforms_and_logical_page_scale_are_applied_to_snap_geometry() {
        let tree = Tree::from_data(
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="300" height="200">
                <g transform="translate(20 30) scale(2)">
                    <path d="M 10 5 L 30 5" fill="none" stroke="black" stroke-width="1"/>
                </g>
            </svg>"#,
            &resvg::usvg::Options::default(),
        )
        .unwrap();
        let index = VectorSnapIndex::build(&tree, [2.0, 3.0]);
        let result = index
            .snap(
                Point2D::new(80.0, 120.0),
                0.5,
                only(SnapKind::Endpoint),
            )
            .unwrap();
        assert!(result.point.distance_to(Point2D::new(80.0, 120.0)) < 1e-6);
    }

    #[test]
    fn intersection_snap_finds_crossing_segments() {
        let index = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="200">
                <path d="M 10 100 L 190 100" fill="none" stroke="black" stroke-width="2"/>
                <path d="M 100 10 L 100 190" fill="none" stroke="black" stroke-width="2"/>
            </svg>"#,
        );
        let result = index
            .snap(
                Point2D::new(103.0, 98.0),
                6.0,
                only(SnapKind::Intersection),
            )
            .unwrap();
        assert_eq!(result.kind, SnapKind::Intersection);
        assert!(result.point.distance_to(Point2D::new(100.0, 100.0)) < 1e-6);
    }

    #[test]
    fn nearest_snap_projects_onto_curve_segments() {
        let index = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
                <path d="M 10 80 Q 100 -20 190 80" fill="none" stroke="black" stroke-width="2"/>
            </svg>"#,
        );
        assert!(index.segment_count() > 2);
        let result = index
            .snap(
                Point2D::new(100.0, 30.0),
                8.0,
                only(SnapKind::Nearest),
            )
            .unwrap();
        assert_eq!(result.kind, SnapKind::Nearest);
        assert!((result.point.x - 100.0).abs() < 3.0);
        assert!((result.point.y - 30.0).abs() < 8.0);
    }

    #[test]
    fn circle_center_and_quadrant_candidates_are_recognized_without_rectangles() {
        let circle = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240">
                <circle cx="100" cy="100" r="40" fill="none" stroke="black" stroke-width="2"/>
            </svg>"#,
        );
        assert_eq!(circle.point_count(SnapKind::Center), 1);
        let center = circle
            .snap(
                Point2D::new(101.0, 100.0),
                3.0,
                only(SnapKind::Center),
            )
            .unwrap();
        assert!(center.point.distance_to(Point2D::new(100.0, 100.0)) < 1e-3);
        let quadrant = circle
            .snap(
                Point2D::new(140.0, 101.0),
                3.0,
                only(SnapKind::Quadrant),
            )
            .unwrap();
        assert!(quadrant.point.distance_to(Point2D::new(140.0, 100.0)) < 1e-3);

        let rectangle = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240">
                <rect x="60" y="60" width="80" height="80" fill="none" stroke="black"/>
            </svg>"#,
        );
        assert_eq!(rectangle.point_count(SnapKind::Center), 0);
        assert_eq!(rectangle.point_count(SnapKind::Quadrant), 0);
    }

    #[test]
    fn snap_modes_can_be_disabled_independently_and_globally() {
        let index = index_for(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">
                <path d="M 10 20 L 110 20" fill="none" stroke="black" stroke-width="2"/>
            </svg>"#,
        );
        assert!(index
            .snap(
                Point2D::new(10.0, 20.0),
                4.0,
                only(SnapKind::Endpoint),
            )
            .is_some());
        assert!(index
            .snap(
                Point2D::new(10.0, 20.0),
                4.0,
                SnapSettings { endpoint: false, ..only(SnapKind::Endpoint) },
            )
            .is_none());
        assert!(index
            .snap(
                Point2D::new(10.0, 20.0),
                4.0,
                SnapSettings { enabled: false, ..SnapSettings::default() },
            )
            .is_none());
    }
}
