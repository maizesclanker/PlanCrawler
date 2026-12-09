//! Owned, page-space data model for the vector PDF renderer.
#![allow(dead_code)] // Types are introduced ahead of the PDFium extractor and viewport painter.
//!
//! PDFium handles are deliberately not stored here. Extraction converts borrowed
//! PDFium objects into these owned values so the viewport painter and future snap
//! index can operate without keeping a PDF document/page borrow alive.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PdfVectorPoint {
    pub x: f64,
    pub y: f64,
}

impl PdfVectorPoint {
    pub(crate) fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn midpoint(self, other: Self) -> Self {
        Self::new((self.x + other.x) * 0.5, (self.y + other.y) * 0.5)
    }

    fn distance_to_line(self, start: Self, end: Self) -> f64 {
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let length = dx.hypot(dy);
        if length <= f64::EPSILON {
            return (self.x - start.x).hypot(self.y - start.y);
        }
        ((dy * self.x - dx * self.y + end.x * start.y - end.y * start.x).abs()) / length
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PdfVectorPathCommand {
    MoveTo(PdfVectorPoint),
    LineTo(PdfVectorPoint),
    CubicTo {
        control1: PdfVectorPoint,
        control2: PdfVectorPoint,
        end: PdfVectorPoint,
    },
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PdfVectorStroke {
    pub color: [u8; 4],
    /// Stroke width in PDF page points (1/72 inch).
    pub width_points: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PdfVectorPath {
    pub commands: Vec<PdfVectorPathCommand>,
    pub fill: Option<[u8; 4]>,
    pub stroke: Option<PdfVectorStroke>,
    /// true for the PDF even-odd fill rule; false for non-zero winding.
    pub even_odd_fill: bool,
}

/// Logical page extent is intentionally the same coordinate range used by existing
/// .plan measurement geometry. PDF page points are mapped into this extent without
/// changing stored calibration or takeoff points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PdfVectorPageSpace {
    pub width_points: f64,
    pub height_points: f64,
    pub logical_width: f64,
    pub logical_height: f64,
}

impl PdfVectorPageSpace {
    pub(crate) fn new(
        width_points: f64,
        height_points: f64,
        logical_width: f64,
        logical_height: f64,
    ) -> Option<Self> {
        let values = [width_points, height_points, logical_width, logical_height];
        if values
            .iter()
            .any(|value| !value.is_finite() || *value <= 0.0)
        {
            return None;
        }
        Some(Self {
            width_points,
            height_points,
            logical_width,
            logical_height,
        })
    }

    /// Converts PDF page coordinates (origin at bottom-left) into PlanCrawler's
    /// logical page-image coordinates (origin at top-left).
    pub(crate) fn pdf_to_logical(self, point: PdfVectorPoint) -> Option<PdfVectorPoint> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return None;
        }
        Some(PdfVectorPoint::new(
            point.x / self.width_points * self.logical_width,
            (self.height_points - point.y) / self.height_points * self.logical_height,
        ))
    }

    pub(crate) fn logical_to_pdf(self, point: PdfVectorPoint) -> Option<PdfVectorPoint> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return None;
        }
        Some(PdfVectorPoint::new(
            point.x / self.logical_width * self.width_points,
            self.height_points - point.y / self.logical_height * self.height_points,
        ))
    }
}

/// Adaptively flattens one cubic Bézier into line points. The returned list includes
/// both endpoints. Tolerance is measured in the same page-space units as the inputs;
/// the caller can therefore choose a tolerance from the current display scale.
pub(crate) fn tessellate_cubic(
    start: PdfVectorPoint,
    control1: PdfVectorPoint,
    control2: PdfVectorPoint,
    end: PdfVectorPoint,
    tolerance: f64,
) -> Vec<PdfVectorPoint> {
    let tolerance = if tolerance.is_finite() {
        tolerance.max(0.000_001)
    } else {
        0.25
    };
    let mut points = vec![start];
    tessellate_cubic_into(start, control1, control2, end, tolerance, 0, &mut points);
    points
}

fn tessellate_cubic_into(
    start: PdfVectorPoint,
    control1: PdfVectorPoint,
    control2: PdfVectorPoint,
    end: PdfVectorPoint,
    tolerance: f64,
    depth: u8,
    output: &mut Vec<PdfVectorPoint>,
) {
    let flatness = control1
        .distance_to_line(start, end)
        .max(control2.distance_to_line(start, end));
    if flatness <= tolerance || depth >= 16 {
        output.push(end);
        return;
    }

    let p01 = start.midpoint(control1);
    let p12 = control1.midpoint(control2);
    let p23 = control2.midpoint(end);
    let p012 = p01.midpoint(p12);
    let p123 = p12.midpoint(p23);
    let middle = p012.midpoint(p123);

    tessellate_cubic_into(start, p01, p012, middle, tolerance, depth + 1, output);
    tessellate_cubic_into(middle, p123, p23, end, tolerance, depth + 1, output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_page_space_maps_bottom_left_origin_to_existing_top_left_coordinates() {
        let space = PdfVectorPageSpace::new(612.0, 792.0, 1600.0, 2070.588).unwrap();

        assert_eq!(
            space.pdf_to_logical(PdfVectorPoint::new(0.0, 792.0)),
            Some(PdfVectorPoint::new(0.0, 0.0))
        );
        assert_eq!(
            space.pdf_to_logical(PdfVectorPoint::new(612.0, 0.0)),
            Some(PdfVectorPoint::new(1600.0, 2070.588))
        );
    }

    #[test]
    fn pdf_and_logical_page_coordinates_round_trip() {
        let space = PdfVectorPageSpace::new(1224.0, 1584.0, 1600.0, 2070.588).unwrap();
        let original = PdfVectorPoint::new(247.25, 901.75);
        let logical = space.pdf_to_logical(original).unwrap();
        let restored = space.logical_to_pdf(logical).unwrap();

        assert!((restored.x - original.x).abs() < 1e-9);
        assert!((restored.y - original.y).abs() < 1e-9);
    }

    #[test]
    fn invalid_page_space_and_non_finite_points_are_rejected() {
        assert!(PdfVectorPageSpace::new(0.0, 792.0, 1600.0, 2000.0).is_none());
        let space = PdfVectorPageSpace::new(612.0, 792.0, 1600.0, 2000.0).unwrap();
        assert!(
            space
                .pdf_to_logical(PdfVectorPoint::new(f64::NAN, 0.0))
                .is_none()
        );
        assert!(
            space
                .logical_to_pdf(PdfVectorPoint::new(0.0, f64::INFINITY))
                .is_none()
        );
    }

    #[test]
    fn cubic_tessellation_preserves_endpoints_and_refines_curvature() {
        let start = PdfVectorPoint::new(0.0, 0.0);
        let control1 = PdfVectorPoint::new(0.0, 100.0);
        let control2 = PdfVectorPoint::new(100.0, 100.0);
        let end = PdfVectorPoint::new(100.0, 0.0);

        let coarse = tessellate_cubic(start, control1, control2, end, 10.0);
        let fine = tessellate_cubic(start, control1, control2, end, 0.25);

        assert_eq!(coarse.first(), Some(&start));
        assert_eq!(coarse.last(), Some(&end));
        assert_eq!(fine.first(), Some(&start));
        assert_eq!(fine.last(), Some(&end));
        assert!(fine.len() > coarse.len());
    }
}


/// PDFium page-object categories in their original paint order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PdfPageObjectKind {
    Path,
    Text,
    Image,
    Shading,
    XObjectForm,
    Unsupported,
}

/// Immutable page-object inventory captured while the PDFium page is open.
/// This is the first extraction-stage artifact; it does not claim that objects
/// have been converted into drawable vector geometry yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PdfPageObjectInventory {
    ordered_objects: Vec<PdfPageObjectKind>,
}

impl PdfPageObjectInventory {
    pub(crate) fn from_ordered_objects(ordered_objects: Vec<PdfPageObjectKind>) -> Self {
        Self { ordered_objects }
    }

    pub(crate) fn len(&self) -> usize {
        self.ordered_objects.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.ordered_objects.is_empty()
    }

    pub(crate) fn count(&self, kind: PdfPageObjectKind) -> usize {
        self.ordered_objects
            .iter()
            .filter(|candidate| **candidate == kind)
            .count()
    }

    /// Until the renderer handles shadings, nested forms, and unknown objects,
    /// any page containing one of them must retain the PDFium bitmap fallback.
    pub(crate) fn requires_page_fallback(&self) -> bool {
        self.count(PdfPageObjectKind::Shading) > 0
            || self.count(PdfPageObjectKind::XObjectForm) > 0
            || self.count(PdfPageObjectKind::Unsupported) > 0
    }

    #[cfg(test)]
    fn ordered_objects(&self) -> &[PdfPageObjectKind] {
        &self.ordered_objects
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::*;

    #[test]
    fn inventory_preserves_pdf_paint_order_and_counts_object_types() {
        let inventory = PdfPageObjectInventory::from_ordered_objects(vec![
            PdfPageObjectKind::Path,
            PdfPageObjectKind::Text,
            PdfPageObjectKind::Image,
            PdfPageObjectKind::Path,
        ]);

        assert_eq!(
            inventory.ordered_objects(),
            &[
                PdfPageObjectKind::Path,
                PdfPageObjectKind::Text,
                PdfPageObjectKind::Image,
                PdfPageObjectKind::Path,
            ]
        );
        assert_eq!(inventory.len(), 4);
        assert_eq!(inventory.count(PdfPageObjectKind::Path), 2);
        assert_eq!(inventory.count(PdfPageObjectKind::Text), 1);
        assert_eq!(inventory.count(PdfPageObjectKind::Image), 1);
        assert!(!inventory.requires_page_fallback());
    }

    #[test]
    fn inventory_requires_fallback_for_unimplemented_page_object_categories() {
        for kind in [
            PdfPageObjectKind::Shading,
            PdfPageObjectKind::XObjectForm,
            PdfPageObjectKind::Unsupported,
        ] {
            let inventory = PdfPageObjectInventory::from_ordered_objects(vec![kind]);
            assert!(inventory.requires_page_fallback());
        }
    }

    #[test]
    fn empty_inventory_is_valid() {
        let inventory = PdfPageObjectInventory::default();
        assert!(inventory.is_empty());
        assert_eq!(inventory.len(), 0);
        assert!(!inventory.requires_page_fallback());
    }
}
