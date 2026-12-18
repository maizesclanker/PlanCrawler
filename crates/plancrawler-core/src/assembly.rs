use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::model::TakeoffKind;

/// Coarse SI dimensions used to validate the unit labels in assembly formulas.
/// Numeric values remain SI-based; this type checks compatibility and performs
/// no unit conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnitDimension {
    length_power: i8,
    count_power: i8,
}

impl UnitDimension {
    const DIMENSIONLESS: Self = Self {
        length_power: 0,
        count_power: 0,
    };

    const fn length(power: i8) -> Self {
        Self {
            length_power: power,
            count_power: 0,
        }
    }

    const fn count() -> Self {
        Self {
            length_power: 0,
            count_power: 1,
        }
    }

    const fn for_takeoff_kind(kind: TakeoffKind) -> Self {
        match kind {
            TakeoffKind::Linear => Self::length(1),
            TakeoffKind::Area => Self::length(2),
            TakeoffKind::Count => Self::count(),
            TakeoffKind::Volume => Self::length(3),
        }
    }

    /// Recognize common metric, imperial, and construction-estimating labels.
    /// Unknown/custom labels deliberately return None for legacy flexibility.
    fn from_label(label: &str) -> Option<Self> {
        let normalized = label
            .trim()
            .to_ascii_lowercase()
            .replace('²', "2")
            .replace('³', "3")
            .replace('^', "")
            .chars()
            .filter(|character| {
                !character.is_whitespace() && !matches!(*character, '_' | '-' | '.' | '·')
            })
            .collect::<String>();

        match normalized.as_str() {
            "m" | "meter" | "meters" | "metre" | "metres" | "cm" | "mm" | "km" | "centimeter"
            | "centimeters" | "centimetre" | "centimetres" | "millimeter" | "millimeters"
            | "millimetre" | "millimetres" | "kilometer" | "kilometers" | "kilometre"
            | "kilometres" | "ft" | "foot" | "feet" | "'" | "in" | "inch" | "inches" | "\""
            | "yd" | "yard" | "yards" | "lf" | "linearft" | "linearfoot" | "linearfeet"
            | "linealft" | "linealfoot" => Some(Self::length(1)),
            "m2" | "sqm" | "squaremeter" | "squaremeters" | "squaremetre" | "squaremetres"
            | "cm2" | "mm2" | "ft2" | "sqft" | "sf" | "squarefoot" | "squarefeet" | "yd2"
            | "sqyd" | "sy" | "squareyard" | "squareyards" | "in2" | "sqin" | "squareinch"
            | "squareinches" | "acre" | "acres" | "ha" | "hectare" | "hectares" => {
                Some(Self::length(2))
            }
            "m3" | "cum" | "cubicmeter" | "cubicmeters" | "cubicmetre" | "cubicmetres" | "cm3"
            | "mm3" | "ft3" | "cuft" | "cf" | "cubicfoot" | "cubicfeet" | "yd3" | "cuyd" | "cy"
            | "cubicyard" | "cubicyards" | "in3" | "cuin" | "cubicinch" | "cubicinches" => {
                Some(Self::length(3))
            }
            "ea" | "each" | "count" | "counts" | "unit" | "units" | "pc" | "pcs" | "piece"
            | "pieces" | "item" | "items" => Some(Self::count()),
            "1" | "unitless" | "dimensionless" => Some(Self::DIMENSIONLESS),
            _ => None,
        }
    }

    fn describe(self) -> String {
        match (self.length_power, self.count_power) {
            (0, 0) => "dimensionless".to_owned(),
            (1, 0) => "length".to_owned(),
            (2, 0) => "area".to_owned(),
            (3, 0) => "volume".to_owned(),
            (0, 1) => "count".to_owned(),
            (length, count) => format!("length^{length} × count^{count}"),
        }
    }

    fn multiply(self, other: Self, divide: bool) -> Result<Self, AssemblyError> {
        let combine = |left: i8, right: i8| {
            if divide {
                left.checked_sub(right)
            } else {
                left.checked_add(right)
            }
        };
        Ok(Self {
            length_power: combine(self.length_power, other.length_power).ok_or_else(|| {
                AssemblyError::InvalidDefinition("formula dimensional exponent overflow".to_owned())
            })?,
            count_power: combine(self.count_power, other.count_power).ok_or_else(|| {
                AssemblyError::InvalidDefinition("formula dimensional exponent overflow".to_owned())
            })?,
        })
    }
}

/// A serializable, safe-to-evaluate formula tree. Quantity is the measured takeoff
/// quantity in the source kind's SI unit (m, m², or ea); parameters carry explicit
/// unit labels in their definitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum AssemblyFormula {
    Quantity,
    Constant {
        value: f64,
    },
    Parameter {
        key: String,
    },
    Add {
        left: Box<AssemblyFormula>,
        right: Box<AssemblyFormula>,
    },
    Subtract {
        left: Box<AssemblyFormula>,
        right: Box<AssemblyFormula>,
    },
    Multiply {
        left: Box<AssemblyFormula>,
        right: Box<AssemblyFormula>,
    },
    Divide {
        left: Box<AssemblyFormula>,
        right: Box<AssemblyFormula>,
    },
}

impl AssemblyFormula {
    fn validate(&self, parameter_keys: &BTreeSet<String>) -> Result<(), AssemblyError> {
        match self {
            Self::Quantity => Ok(()),
            Self::Constant { value } if value.is_finite() => Ok(()),
            Self::Constant { .. } => Err(AssemblyError::NonFiniteFormulaConstant),
            Self::Parameter { key } if parameter_keys.contains(key) => Ok(()),
            Self::Parameter { key } => Err(AssemblyError::UnknownParameter(key.clone())),
            Self::Add { left, right }
            | Self::Subtract { left, right }
            | Self::Multiply { left, right }
            | Self::Divide { left, right } => {
                left.validate(parameter_keys)?;
                right.validate(parameter_keys)
            }
        }
    }

    fn infer_dimension(
        &self,
        quantity_dimension: UnitDimension,
        parameter_dimensions: &BTreeMap<String, Option<UnitDimension>>,
    ) -> Result<Option<UnitDimension>, AssemblyError> {
        match self {
            Self::Quantity => Ok(Some(quantity_dimension)),
            Self::Constant { .. } => Ok(Some(UnitDimension::DIMENSIONLESS)),
            Self::Parameter { key } => parameter_dimensions
                .get(key)
                .copied()
                .ok_or_else(|| AssemblyError::UnknownParameter(key.clone())),
            Self::Add { left, right } | Self::Subtract { left, right } => {
                let left_dimension =
                    left.infer_dimension(quantity_dimension, parameter_dimensions)?;
                let right_dimension =
                    right.infer_dimension(quantity_dimension, parameter_dimensions)?;
                if let (Some(left), Some(right)) = (left_dimension, right_dimension) {
                    if left != right {
                        return Err(AssemblyError::IncompatibleFormulaDimensions {
                            operation: if matches!(self, Self::Add { .. }) {
                                "addition"
                            } else {
                                "subtraction"
                            },
                            left: left.describe(),
                            right: right.describe(),
                        });
                    }
                    Ok(Some(left))
                } else {
                    // An unknown/custom label makes this expression untyped.
                    Ok(None)
                }
            }
            Self::Multiply { left, right } | Self::Divide { left, right } => {
                let left_dimension =
                    left.infer_dimension(quantity_dimension, parameter_dimensions)?;
                let right_dimension =
                    right.infer_dimension(quantity_dimension, parameter_dimensions)?;
                match (left_dimension, right_dimension) {
                    (Some(left), Some(right)) => Ok(Some(
                        left.multiply(right, matches!(self, Self::Divide { .. }))?,
                    )),
                    _ => Ok(None),
                }
            }
        }
    }

    fn evaluate(
        &self,
        quantity: f64,
        parameters: &BTreeMap<String, f64>,
    ) -> Result<f64, AssemblyError> {
        let value = match self {
            Self::Quantity => quantity,
            Self::Constant { value } => *value,
            Self::Parameter { key } => *parameters
                .get(key)
                .ok_or_else(|| AssemblyError::UnknownParameter(key.clone()))?,
            Self::Add { left, right } => {
                left.evaluate(quantity, parameters)? + right.evaluate(quantity, parameters)?
            }
            Self::Subtract { left, right } => {
                left.evaluate(quantity, parameters)? - right.evaluate(quantity, parameters)?
            }
            Self::Multiply { left, right } => {
                left.evaluate(quantity, parameters)? * right.evaluate(quantity, parameters)?
            }
            Self::Divide { left, right } => {
                let denominator = right.evaluate(quantity, parameters)?;
                if denominator.abs() <= f64::EPSILON {
                    return Err(AssemblyError::DivisionByZero);
                }
                left.evaluate(quantity, parameters)? / denominator
            }
        };
        if !value.is_finite() {
            return Err(AssemblyError::NonFiniteResult);
        }
        Ok(value)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyParameter {
    /// Stable key referenced by formulas and per-takeoff-item overrides.
    pub key: String,
    pub label: String,
    pub unit: String,
    pub default_value: f64,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssemblyComponent {
    pub name: String,
    pub unit: String,
    pub formula: AssemblyFormula,
    pub waste_percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakeoffAssembly {
    pub id: Uuid,
    pub name: String,
    /// Kind of takeoff measurement consumed as the formula's Quantity variable.
    pub geometry_kind: TakeoffKind,
    pub parameters: Vec<AssemblyParameter>,
    pub components: Vec<AssemblyComponent>,
    /// Enables dimensional checks for recognized unit labels. Missing in older
    /// project files, where it defaults to false to preserve their behavior.
    #[serde(default)]
    pub validate_dimensions: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssemblyQuantity {
    pub component_name: String,
    pub unit: String,
    pub quantity: f64,
    pub waste_adjusted_quantity: f64,
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum AssemblyError {
    #[error("assembly definition is invalid: {0}")]
    InvalidDefinition(String),
    #[error("assembly formula references unknown parameter '{0}'")]
    UnknownParameter(String),
    #[error("assembly parameter '{0}' has an invalid value")]
    InvalidParameterValue(String),
    #[error("assembly formula contains a non-finite constant")]
    NonFiniteFormulaConstant,
    #[error("assembly formula divided by zero")]
    DivisionByZero,
    #[error("assembly formula produced a non-finite result")]
    NonFiniteResult,
    #[error("assembly component '{0}' produced a negative quantity")]
    NegativeQuantity(String),
    #[error("assembly formula {operation} combines incompatible dimensions: {left} and {right}")]
    IncompatibleFormulaDimensions {
        operation: &'static str,
        left: String,
        right: String,
    },
    #[error(
        "assembly component '{component}' declares unit '{unit}', but its formula produces {actual}"
    )]
    ComponentDimensionMismatch {
        component: String,
        unit: String,
        actual: String,
    },
}

impl TakeoffAssembly {
    pub fn new(
        name: impl Into<String>,
        geometry_kind: TakeoffKind,
        parameters: Vec<AssemblyParameter>,
        components: Vec<AssemblyComponent>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            geometry_kind,
            parameters,
            components,
            validate_dimensions: true,
        }
    }

    /// Built-in templates are copied into a project so users can edit or extend
    /// the definitions without changing the core's standard presets.
    pub fn built_in_templates() -> Vec<Self> {
        vec![
            area_material_template(
                "Concrete slab",
                "Concrete",
                "thickness_m",
                "Thickness",
                0.15,
                5.0,
            ),
            area_material_template(
                "Sidewalk",
                "Concrete",
                "thickness_m",
                "Thickness",
                0.10,
                5.0,
            ),
            area_material_template(
                "Aggregate base",
                "Aggregate base",
                "depth_m",
                "Compacted depth",
                0.15,
                10.0,
            ),
            area_material_template(
                "Excavation",
                "Excavation",
                "average_depth_m",
                "Average depth",
                0.30,
                10.0,
            ),
            area_material_template(
                "Backfill",
                "Backfill",
                "average_depth_m",
                "Average depth",
                0.30,
                5.0,
            ),
            TakeoffAssembly::new(
                "Curb and gutter",
                TakeoffKind::Linear,
                vec![AssemblyParameter {
                    key: "cross_section_area_m2".to_owned(),
                    label: "Concrete cross-section area".to_owned(),
                    unit: "m²".to_owned(),
                    default_value: 0.08,
                    minimum: Some(0.005),
                    maximum: Some(1.0),
                }],
                vec![
                    AssemblyComponent {
                        name: "Concrete".to_owned(),
                        unit: "m³".to_owned(),
                        formula: AssemblyFormula::Multiply {
                            left: Box::new(AssemblyFormula::Quantity),
                            right: Box::new(AssemblyFormula::Parameter {
                                key: "cross_section_area_m2".to_owned(),
                            }),
                        },
                        waste_percent: 5.0,
                    },
                    AssemblyComponent {
                        name: "Installed curb length".to_owned(),
                        unit: "m".to_owned(),
                        formula: AssemblyFormula::Quantity,
                        waste_percent: 0.0,
                    },
                ],
            ),
        ]
    }

    pub fn validate(&self) -> Result<(), AssemblyError> {
        if self.name.trim().is_empty() {
            return Err(AssemblyError::InvalidDefinition(
                "name cannot be empty".to_owned(),
            ));
        }
        if self.parameters.is_empty() && self.components.is_empty() {
            return Err(AssemblyError::InvalidDefinition(
                "at least one component is required".to_owned(),
            ));
        }
        let mut parameter_keys = BTreeSet::new();
        for parameter in &self.parameters {
            if parameter.key.trim().is_empty()
                || parameter.label.trim().is_empty()
                || parameter.unit.trim().is_empty()
                || !parameter_keys.insert(parameter.key.clone())
            {
                return Err(AssemblyError::InvalidDefinition(
                    "parameter keys, labels, and units must be non-empty and keys unique"
                        .to_owned(),
                ));
            }
            if !parameter.default_value.is_finite()
                || parameter.minimum.is_some_and(|value| !value.is_finite())
                || parameter.maximum.is_some_and(|value| !value.is_finite())
                || parameter
                    .minimum
                    .zip(parameter.maximum)
                    .is_some_and(|(minimum, maximum)| minimum > maximum)
                || parameter
                    .minimum
                    .is_some_and(|minimum| parameter.default_value < minimum)
                || parameter
                    .maximum
                    .is_some_and(|maximum| parameter.default_value > maximum)
            {
                return Err(AssemblyError::InvalidParameterValue(parameter.key.clone()));
            }
        }

        if self.components.is_empty() {
            return Err(AssemblyError::InvalidDefinition(
                "at least one output component is required".to_owned(),
            ));
        }
        let parameter_dimensions = self
            .parameters
            .iter()
            .map(|parameter| {
                (
                    parameter.key.clone(),
                    UnitDimension::from_label(&parameter.unit),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let quantity_dimension = UnitDimension::for_takeoff_kind(self.geometry_kind);

        let mut component_names = BTreeSet::new();
        for component in &self.components {
            if component.name.trim().is_empty()
                || component.unit.trim().is_empty()
                || !component_names.insert(component.name.clone())
                || !component.waste_percent.is_finite()
                || !(0.0..=1000.0).contains(&component.waste_percent)
            {
                return Err(AssemblyError::InvalidDefinition(
                    "component names and units must be non-empty, names unique, and waste between 0 and 1000 percent".to_owned(),
                ));
            }
            component.formula.validate(&parameter_keys)?;
            if self.validate_dimensions {
                let actual = component
                    .formula
                    .infer_dimension(quantity_dimension, &parameter_dimensions)?;
                if let (Some(expected), Some(actual)) =
                    (UnitDimension::from_label(&component.unit), actual)
                {
                    if expected != actual {
                        return Err(AssemblyError::ComponentDimensionMismatch {
                            component: component.name.clone(),
                            unit: component.unit.clone(),
                            actual: actual.describe(),
                        });
                    }
                }
            }
        }
        Ok(())
    }

    /// Resolve defaults and user overrides, rejecting unknown, non-finite, or
    /// out-of-range values before they can affect quantity calculations.
    pub fn resolve_parameters(
        &self,
        overrides: &BTreeMap<String, f64>,
    ) -> Result<BTreeMap<String, f64>, AssemblyError> {
        self.validate()?;
        let known: BTreeSet<&str> = self.parameters.iter().map(|p| p.key.as_str()).collect();
        for key in overrides.keys() {
            if !known.contains(key.as_str()) {
                return Err(AssemblyError::UnknownParameter(key.clone()));
            }
        }

        let mut values = BTreeMap::new();
        for parameter in &self.parameters {
            let value = overrides
                .get(&parameter.key)
                .copied()
                .unwrap_or(parameter.default_value);
            if !value.is_finite()
                || parameter.minimum.is_some_and(|minimum| value < minimum)
                || parameter.maximum.is_some_and(|maximum| value > maximum)
            {
                return Err(AssemblyError::InvalidParameterValue(parameter.key.clone()));
            }
            values.insert(parameter.key.clone(), value);
        }
        Ok(values)
    }

    pub fn evaluate(
        &self,
        measured_quantity: f64,
        overrides: &BTreeMap<String, f64>,
    ) -> Result<Vec<AssemblyQuantity>, AssemblyError> {
        if !measured_quantity.is_finite() || measured_quantity < 0.0 {
            return Err(AssemblyError::NonFiniteResult);
        }
        let parameters = self.resolve_parameters(overrides)?;
        self.components
            .iter()
            .map(|component| {
                let quantity = component.formula.evaluate(measured_quantity, &parameters)?;
                if quantity < 0.0 {
                    return Err(AssemblyError::NegativeQuantity(component.name.clone()));
                }
                Ok(AssemblyQuantity {
                    component_name: component.name.clone(),
                    unit: component.unit.clone(),
                    quantity,
                    waste_adjusted_quantity: quantity * (1.0 + component.waste_percent / 100.0),
                })
            })
            .collect()
    }
}

fn area_material_template(
    assembly_name: &str,
    component_name: &str,
    parameter_key: &str,
    parameter_label: &str,
    default_depth_m: f64,
    waste_percent: f64,
) -> TakeoffAssembly {
    TakeoffAssembly::new(
        assembly_name,
        TakeoffKind::Area,
        vec![AssemblyParameter {
            key: parameter_key.to_owned(),
            label: parameter_label.to_owned(),
            unit: "m".to_owned(),
            default_value: default_depth_m,
            minimum: Some(0.001),
            maximum: Some(10.0),
        }],
        vec![
            AssemblyComponent {
                name: component_name.to_owned(),
                unit: "m³".to_owned(),
                formula: AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: parameter_key.to_owned(),
                    }),
                },
                waste_percent,
            },
            AssemblyComponent {
                name: "Measured area".to_owned(),
                unit: "m²".to_owned(),
                formula: AssemblyFormula::Quantity,
                waste_percent: 0.0,
            },
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concrete_slab_template_calculates_volume_and_waste() {
        let assembly = TakeoffAssembly::built_in_templates()
            .into_iter()
            .find(|assembly| assembly.name == "Concrete slab")
            .unwrap();
        let results = assembly.evaluate(100.0, &BTreeMap::new()).unwrap();
        assert_eq!(results.len(), 2);
        assert!((results[0].quantity - 15.0).abs() < 1e-9);
        assert!((results[0].waste_adjusted_quantity - 15.75).abs() < 1e-9);
        assert_eq!(results[0].unit, "m³");
        assert!((results[1].quantity - 100.0).abs() < 1e-9);
    }

    #[test]
    fn assembly_parameters_override_defaults_with_range_validation() {
        let assembly = TakeoffAssembly::built_in_templates()
            .into_iter()
            .find(|assembly| assembly.name == "Sidewalk")
            .unwrap();
        let overrides = BTreeMap::from([("thickness_m".to_owned(), 0.20)]);
        let result = assembly.evaluate(50.0, &overrides).unwrap();
        assert!((result[0].quantity - 10.0).abs() < 1e-9);

        let invalid = BTreeMap::from([("thickness_m".to_owned(), 20.0)]);
        assert!(matches!(
            assembly.evaluate(50.0, &invalid),
            Err(AssemblyError::InvalidParameterValue(_))
        ));
    }

    #[test]
    fn formulas_reject_division_by_zero_and_unknown_parameters() {
        let mut assembly = TakeoffAssembly::new(
            "Invalid formula",
            TakeoffKind::Area,
            Vec::new(),
            vec![AssemblyComponent {
                name: "Output".to_owned(),
                unit: "m²".to_owned(),
                formula: AssemblyFormula::Divide {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Constant { value: 0.0 }),
                },
                waste_percent: 0.0,
            }],
        );
        assert_eq!(assembly.validate(), Ok(()));
        assert_eq!(
            assembly.evaluate(10.0, &BTreeMap::new()),
            Err(AssemblyError::DivisionByZero)
        );

        assembly.components[0].formula = AssemblyFormula::Parameter {
            key: "missing".to_owned(),
        };
        assert!(matches!(
            assembly.validate(),
            Err(AssemblyError::UnknownParameter(_))
        ));
    }

    #[test]
    fn built_in_templates_use_compatible_dimensions() {
        for assembly in TakeoffAssembly::built_in_templates() {
            assert!(assembly.validate_dimensions);
            assembly.validate().unwrap_or_else(|error| {
                panic!("{} should be dimensionally valid: {error}", assembly.name)
            });
        }
    }

    #[test]
    fn formula_addition_rejects_incompatible_known_units() {
        let assembly = TakeoffAssembly::new(
            "Invalid area formula",
            TakeoffKind::Area,
            vec![AssemblyParameter {
                key: "thickness".to_owned(),
                label: "Thickness".to_owned(),
                unit: "m".to_owned(),
                default_value: 0.15,
                minimum: Some(0.0),
                maximum: None,
            }],
            vec![AssemblyComponent {
                name: "Area output".to_owned(),
                unit: "m²".to_owned(),
                formula: AssemblyFormula::Add {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "thickness".to_owned(),
                    }),
                },
                waste_percent: 0.0,
            }],
        );

        assert!(matches!(
            assembly.validate(),
            Err(AssemblyError::IncompatibleFormulaDimensions {
                operation: "addition",
                ..
            })
        ));
    }

    #[test]
    fn formula_output_unit_must_match_the_inferred_dimension() {
        let assembly = TakeoffAssembly::new(
            "Incorrect output unit",
            TakeoffKind::Area,
            Vec::new(),
            vec![AssemblyComponent {
                name: "Concrete".to_owned(),
                unit: "m³".to_owned(),
                formula: AssemblyFormula::Quantity,
                waste_percent: 0.0,
            }],
        );

        assert!(matches!(
            assembly.validate(),
            Err(AssemblyError::ComponentDimensionMismatch {
                component,
                actual,
                ..
            }) if component == "Concrete" && actual == "area"
        ));
    }

    #[test]
    fn known_construction_unit_aliases_are_classified() {
        assert_eq!(
            UnitDimension::from_label("LF"),
            Some(UnitDimension::length(1))
        );
        assert_eq!(
            UnitDimension::from_label("SF"),
            Some(UnitDimension::length(2))
        );
        assert_eq!(
            UnitDimension::from_label("CY"),
            Some(UnitDimension::length(3))
        );
        assert_eq!(
            UnitDimension::from_label("ea"),
            Some(UnitDimension::count())
        );
        assert_eq!(UnitDimension::from_label("custom load"), None);
    }

    #[test]
    fn legacy_assemblies_without_dimension_flag_remain_compatible() {
        let assembly = TakeoffAssembly::new(
            "Legacy formula",
            TakeoffKind::Area,
            vec![AssemblyParameter {
                key: "thickness".to_owned(),
                label: "Thickness".to_owned(),
                unit: "m".to_owned(),
                default_value: 0.15,
                minimum: None,
                maximum: None,
            }],
            vec![AssemblyComponent {
                name: "Output".to_owned(),
                unit: "m²".to_owned(),
                formula: AssemblyFormula::Add {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "thickness".to_owned(),
                    }),
                },
                waste_percent: 0.0,
            }],
        );
        assert!(assembly.validate().is_err());

        let mut legacy_json = serde_json::to_value(assembly).unwrap();
        legacy_json
            .as_object_mut()
            .unwrap()
            .remove("validate_dimensions");
        let mut legacy: TakeoffAssembly = serde_json::from_value(legacy_json).unwrap();
        assert!(!legacy.validate_dimensions);
        assert_eq!(legacy.validate(), Ok(()));

        legacy.validate_dimensions = true;
        assert!(matches!(
            legacy.validate(),
            Err(AssemblyError::IncompatibleFormulaDimensions { .. })
        ));
    }

    #[test]
    fn formula_tree_round_trips_through_project_json() {
        let assembly = TakeoffAssembly::built_in_templates().remove(0);
        let json = serde_json::to_string(&assembly).unwrap();
        let parsed: TakeoffAssembly = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, assembly);
    }
}
