use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::model::{PageScale, TakeoffKind};

/// A point in the rendered PDF page's pixel coordinate space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance_to(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Geometry attached to one takeoff measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MeasurementGeometry {
    Line { start: Point2D, end: Point2D },
    Polyline { points: Vec<Point2D> },
    Polygon { points: Vec<Point2D> },
    Count { position: Point2D },
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum GeometryError {
    #[error("measurement geometry does not match the selected takeoff kind")]
    KindMismatch,
    #[error("measurement requires at least {0} points")]
    NotEnoughPoints(usize),
    #[error("geometry contains a non-finite coordinate")]
    NonFiniteCoordinate,
    #[error("volume takeoff requires a positive depth in meters")]
    InvalidVolumeDepth,
    #[error("scale must contain positive finite pixel and real-world distances")]
    InvalidScale,
}

pub fn polyline_length_pixels(points: &[Point2D]) -> Result<f64, GeometryError> {
    if points.len() < 2 {
        return Err(GeometryError::NotEnoughPoints(2));
    }
    ensure_finite(points)?;
    Ok(points
        .windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum())
}

/// Return the closed perimeter of a polygon in page pixels.
pub fn polygon_perimeter_pixels(points: &[Point2D]) -> Result<f64, GeometryError> {
    if points.len() < 3 {
        return Err(GeometryError::NotEnoughPoints(3));
    }
    ensure_finite(points)?;
    Ok(points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(points.len())
        .map(|(a, b)| a.distance_to(*b))
        .sum())
}

pub fn polygon_area_pixels(points: &[Point2D]) -> Result<f64, GeometryError> {
    if points.len() < 3 {
        return Err(GeometryError::NotEnoughPoints(3));
    }
    ensure_finite(points)?;
    let sum = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .take(points.len())
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f64>();
    Ok(sum.abs() * 0.5)
}

/// Calculate a base-SI quantity. The caller chooses the takeoff kind and supplies
/// a page scale; this function never guesses a scale or converts a count to length.
pub fn compute_quantity(
    geometry: &MeasurementGeometry,
    scale: PageScale,
    kind: TakeoffKind,
    depth_m: Option<f64>,
) -> Result<f64, GeometryError> {
    if !scale.reference_pixels.is_finite()
        || !scale.real_distance_m.is_finite()
        || scale.reference_pixels <= 0.0
        || scale.real_distance_m <= 0.0
    {
        return Err(GeometryError::InvalidScale);
    }

    let meters_per_pixel_x = scale.meters_per_pixel_x();
    let meters_per_pixel_y = scale.meters_per_pixel_y();
    if !meters_per_pixel_x.is_finite()
        || !meters_per_pixel_y.is_finite()
        || meters_per_pixel_x <= 0.0
        || meters_per_pixel_y <= 0.0
    {
        return Err(GeometryError::InvalidScale);
    }
    let to_meters =
        |point: Point2D| Point2D::new(point.x * meters_per_pixel_x, point.y * meters_per_pixel_y);

    match (kind, geometry) {
        (TakeoffKind::Linear, MeasurementGeometry::Line { start, end }) => {
            ensure_finite(&[*start, *end])?;
            Ok(to_meters(*start).distance_to(to_meters(*end)))
        }
        (TakeoffKind::Linear, MeasurementGeometry::Polyline { points }) => {
            let scaled: Vec<Point2D> = points.iter().copied().map(to_meters).collect();
            Ok(polyline_length_pixels(&scaled)?)
        }
        (TakeoffKind::Linear, MeasurementGeometry::Polygon { points }) => {
            let scaled: Vec<Point2D> = points.iter().copied().map(to_meters).collect();
            Ok(polygon_perimeter_pixels(&scaled)?)
        }
        (TakeoffKind::Area, MeasurementGeometry::Polygon { points }) => {
            let scaled: Vec<Point2D> = points.iter().copied().map(to_meters).collect();
            Ok(polygon_area_pixels(&scaled)?)
        }
        (TakeoffKind::Count, MeasurementGeometry::Count { position }) => {
            if !position.is_finite() {
                return Err(GeometryError::NonFiniteCoordinate);
            }
            Ok(1.0)
        }
        (TakeoffKind::Volume, MeasurementGeometry::Polygon { points }) => {
            let depth = depth_m.ok_or(GeometryError::InvalidVolumeDepth)?;
            if !depth.is_finite() || depth <= 0.0 {
                return Err(GeometryError::InvalidVolumeDepth);
            }
            let scaled: Vec<Point2D> = points.iter().copied().map(to_meters).collect();
            Ok(polygon_area_pixels(&scaled)? * depth)
        }
        _ => Err(GeometryError::KindMismatch),
    }
}

fn ensure_finite(points: &[Point2D]) -> Result<(), GeometryError> {
    if points.iter().all(|point| point.is_finite()) {
        Ok(())
    } else {
        Err(GeometryError::NonFiniteCoordinate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale() -> PageScale {
        PageScale::new(100.0, 10.0).expect("valid test scale")
    }

    #[test]
    fn line_quantity_uses_calibrated_page_scale() {
        let geometry = MeasurementGeometry::Line {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(300.0, 400.0),
        };
        let quantity = compute_quantity(&geometry, scale(), TakeoffKind::Linear, None).unwrap();
        assert!((quantity - 50.0).abs() < 1e-9);
    }

    #[test]
    fn polygon_perimeter_includes_the_closing_segment() {
        let points = vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(30.0, 0.0),
            Point2D::new(30.0, 40.0),
            Point2D::new(0.0, 40.0),
        ];
        assert!((polygon_perimeter_pixels(&points).unwrap() - 140.0).abs() < 1e-9);
    }

    #[test]
    fn linear_polygon_quantity_calculates_perimeter() {
        let geometry = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(30.0, 0.0),
                Point2D::new(30.0, 40.0),
                Point2D::new(0.0, 40.0),
            ],
        };
        let quantity = compute_quantity(&geometry, scale(), TakeoffKind::Linear, None).unwrap();
        assert!((quantity - 14.0).abs() < 1e-9);
    }

    #[test]
    fn polygon_area_uses_square_of_scale_factor() {
        let geometry = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
                Point2D::new(0.0, 100.0),
            ],
        };
        let quantity = compute_quantity(&geometry, scale(), TakeoffKind::Area, None).unwrap();
        assert!((quantity - 100.0).abs() < 1e-9);
    }

    #[test]
    fn count_is_one_each_and_does_not_use_scale() {
        let geometry = MeasurementGeometry::Count {
            position: Point2D::new(22.0, 18.0),
        };
        let quantity = compute_quantity(&geometry, scale(), TakeoffKind::Count, None).unwrap();
        assert_eq!(quantity, 1.0);
    }

    #[test]
    fn volume_requires_positive_depth() {
        let geometry = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
                Point2D::new(0.0, 100.0),
            ],
        };
        let quantity =
            compute_quantity(&geometry, scale(), TakeoffKind::Volume, Some(0.25)).unwrap();
        assert!((quantity - 25.0).abs() < 1e-9);
        assert_eq!(
            compute_quantity(&geometry, scale(), TakeoffKind::Volume, None),
            Err(GeometryError::InvalidVolumeDepth)
        );
    }

    #[test]
    fn anisotropic_scale_converts_horizontal_and_vertical_distances_independently() {
        let scale = PageScale::from_axis_meters_per_pixel(0.1, 0.2).unwrap();
        let horizontal = MeasurementGeometry::Line {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(100.0, 0.0),
        };
        let vertical = MeasurementGeometry::Line {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(0.0, 100.0),
        };
        let diagonal = MeasurementGeometry::Line {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(100.0, 100.0),
        };
        assert!(
            (compute_quantity(&horizontal, scale, TakeoffKind::Linear, None).unwrap() - 10.0).abs()
                < 1e-9
        );
        assert!(
            (compute_quantity(&vertical, scale, TakeoffKind::Linear, None).unwrap() - 20.0).abs()
                < 1e-9
        );
        assert!(
            (compute_quantity(&diagonal, scale, TakeoffKind::Linear, None).unwrap()
                - 500.0_f64.sqrt())
            .abs()
                < 1e-9
        );
    }

    #[test]
    fn anisotropic_scale_uses_x_times_y_for_polygon_area() {
        let scale = PageScale::from_axis_meters_per_pixel(0.1, 0.2).unwrap();
        let rectangle = MeasurementGeometry::Polygon {
            points: vec![
                Point2D::new(0.0, 0.0),
                Point2D::new(100.0, 0.0),
                Point2D::new(100.0, 100.0),
                Point2D::new(0.0, 100.0),
            ],
        };
        let area = compute_quantity(&rectangle, scale, TakeoffKind::Area, None).unwrap();
        assert!((area - 200.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_non_finite_coordinates() {
        let points = [Point2D::new(0.0, 0.0), Point2D::new(f64::NAN, 1.0)];
        assert_eq!(
            polyline_length_pixels(&points),
            Err(GeometryError::NonFiniteCoordinate)
        );
    }
}
