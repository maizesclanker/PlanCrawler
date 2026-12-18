use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::model::TakeoffKind;

/// SI-base dimensional exponents used by assembly formula validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitDimension {
    pub length_power: i8,
    pub mass_power: i8,
    pub count_power: i8,
}

impl UnitDimension {
    const DIMENSIONLESS: Self = Self {
        length_power: 0,
        mass_power: 0,
        count_power: 0,
    };

    const fn length(power: i8) -> Self {
        Self {
            length_power: power,
            mass_power: 0,
            count_power: 0,
        }
    }

    const fn mass(power: i8) -> Self {
        Self {
            length_power: 0,
            mass_power: power,
            count_power: 0,
        }
    }

    const fn count() -> Self {
        Self {
            length_power: 0,
            mass_power: 0,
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

    fn describe(self) -> String {
        match (self.length_power, self.mass_power, self.count_power) {
            (0, 0, 0) => "dimensionless".to_owned(),
            (1, 0, 0) => "length".to_owned(),
            (2, 0, 0) => "area".to_owned(),
            (3, 0, 0) => "volume".to_owned(),
            (0, 1, 0) => "mass".to_owned(),
            (0, 0, 1) => "count".to_owned(),
            (length, mass, count) => {
                format!("length^{length} × mass^{mass} × count^{count}")
            }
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
            mass_power: combine(self.mass_power, other.mass_power).ok_or_else(|| {
                AssemblyError::InvalidDefinition("formula dimensional exponent overflow".to_owned())
            })?,
            count_power: combine(self.count_power, other.count_power).ok_or_else(|| {
                AssemblyError::InvalidDefinition("formula dimensional exponent overflow".to_owned())
            })?,
        })
    }
}

/// A recognized unit and its multiplier to SI base units.
///
/// The dimension catalogue includes common metric and US customary units, civil
/// estimating abbreviations, count units, and common mass-per-area/volume/count
/// units. Labels are case-insensitive. "gal" means US liquid gallons; "ton"
/// means US short tons. Unknown labels are deliberately left unconverted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDefinition {
    pub dimension: UnitDimension,
    pub to_si_factor: f64,
}

impl UnitDefinition {
    const fn new(dimension: UnitDimension, to_si_factor: f64) -> Self {
        Self {
            dimension,
            to_si_factor,
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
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

        let unit = match normalized.as_str() {
            // Length: SI base is metres.
            "m" | "meter" | "meters" | "metre" | "metres" => {
                Self::new(UnitDimension::length(1), 1.0)
            }
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => {
                Self::new(UnitDimension::length(1), 0.01)
            }
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => {
                Self::new(UnitDimension::length(1), 0.001)
            }
            "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => {
                Self::new(UnitDimension::length(1), 1000.0)
            }
            "ft" | "foot" | "feet" | "'" | "lf" | "linearft" | "linearfoot"
            | "linearfeet" | "linealft" | "linealfoot" => {
                Self::new(UnitDimension::length(1), 0.3048)
            }
            "in" | "inch" | "inches" | "\"" => {
                Self::new(UnitDimension::length(1), 0.0254)
            }
            "yd" | "yard" | "yards" => {
                Self::new(UnitDimension::length(1), 0.9144)
            }

            // Area: SI base is square metres.
            "m2" | "sqm" | "squaremeter" | "squaremeters" | "squaremetre"
            | "squaremetres" => Self::new(UnitDimension::length(2), 1.0),
            "cm2" | "sqcm" => Self::new(UnitDimension::length(2), 0.0001),
            "mm2" | "sqmm" => Self::new(UnitDimension::length(2), 0.000001),
            "km2" | "sqkm" => Self::new(UnitDimension::length(2), 1_000_000.0),
            "ft2" | "sqft" | "sf" | "squarefoot" | "squarefeet" => {
                Self::new(UnitDimension::length(2), 0.09290304)
            }
            "in2" | "sqin" | "squareinch" | "squareinches" => {
                Self::new(UnitDimension::length(2), 0.00064516)
            }
            "yd2" | "sqyd" | "sy" | "squareyard" | "squareyards" => {
                Self::new(UnitDimension::length(2), 0.83612736)
            }
            "acre" | "acres" => {
                Self::new(UnitDimension::length(2), 4046.8564224)
            }
            "ha" | "hectare" | "hectares" => {
                Self::new(UnitDimension::length(2), 10_000.0)
            }

            // Volume: SI base is cubic metres.
            "m3" | "cum" | "cubicmeter" | "cubicmeters" | "cubicmetre"
            | "cubicmetres" => Self::new(UnitDimension::length(3), 1.0),
            "cm3" | "cucm" => Self::new(UnitDimension::length(3), 0.000001),
            "mm3" | "cumm" => Self::new(UnitDimension::length(3), 0.000000001),
            "ft3" | "cuft" | "cf" | "cubicfoot" | "cubicfeet" => {
                Self::new(UnitDimension::length(3), 0.028316846592)
            }
            "yd3" | "cuyd" | "cy" | "cubicyard" | "cubicyards" => {
                Self::new(UnitDimension::length(3), 0.764554857984)
            }
            "in3" | "cuin" | "cubicinch" | "cubicinches" => {
                Self::new(UnitDimension::length(3), 0.000016387064)
            }
            "l" | "liter" | "liters" | "litre" | "litres" => {
                Self::new(UnitDimension::length(3), 0.001)
            }
            "gal" | "gallon" | "gallons" | "usgal" | "usgallon" | "usgallons" => {
                Self::new(UnitDimension::length(3), 0.003785411784)
            }
            "floz" | "fluidounce" | "fluidounces" | "usfloz" => {
                Self::new(UnitDimension::length(3), 0.0000295735295625)
            }

            // Mass: SI base is kilograms. "ton" is a US short ton.
            "kg" | "kilogram" | "kilograms" => {
                Self::new(UnitDimension::mass(1), 1.0)
            }
            "g" | "gram" | "grams" => {
                Self::new(UnitDimension::mass(1), 0.001)
            }
            "mg" | "milligram" | "milligrams" => {
                Self::new(UnitDimension::mass(1), 0.000001)
            }
            "lb" | "lbs" | "pound" | "pounds" => {
                Self::new(UnitDimension::mass(1), 0.45359237)
            }
            "oz" | "ounce" | "ounces" => {
                Self::new(UnitDimension::mass(1), 0.028349523125)
            }
            "t" | "tonne" | "tonnes" | "metricton" | "metrictonne"
            | "metrictonnes" => Self::new(UnitDimension::mass(1), 1000.0),
            "ton" | "tons" | "shortton" | "shorttons" | "uston" | "ustons" => {
                Self::new(UnitDimension::mass(1), 907.18474)
            }

            // Common derived estimating units.
            "kg/m2" | "kg/sqm" => Self::new(
                UnitDimension {
                    length_power: -2,
                    mass_power: 1,
                    count_power: 0,
                },
                1.0,
            ),
            "lb/ft2" | "lb/sqft" => Self::new(
                UnitDimension {
                    length_power: -2,
                    mass_power: 1,
                    count_power: 0,
                },
                0.45359237 / 0.09290304,
            ),
            "kg/m3" | "kg/cum" => Self::new(
                UnitDimension {
                    length_power: -3,
                    mass_power: 1,
                    count_power: 0,
                },
                1.0,
            ),
            "g/cm3" => Self::new(
                UnitDimension {
                    length_power: -3,
                    mass_power: 1,
                    count_power: 0,
                },
                1000.0,
            ),
            "lb/ft3" | "lb/cuft" => Self::new(
                UnitDimension {
                    length_power: -3,
                    mass_power: 1,
                    count_power: 0,
                },
                0.45359237 / 0.028316846592,
            ),
            "lb/yd3" | "lb/cuyd" => Self::new(
                UnitDimension {
                    length_power: -3,
                    mass_power: 1,
                    count_power: 0,
                },
                0.45359237 / 0.764554857984,
            ),
            "ton/yd3" | "ton/cuyd" | "ton/cy" => Self::new(
                UnitDimension {
                    length_power: -3,
                    mass_power: 1,
                    count_power: 0,
                },
                907.18474 / 0.764554857984,
            ),
            "kg/ea" | "kg/each" => Self::new(
                UnitDimension {
                    length_power: 0,
                    mass_power: 1,
                    count_power: -1,
                },
                1.0,
            ),
            "lb/ea" | "lb/each" => Self::new(
                UnitDimension {
                    length_power: 0,
                    mass_power: 1,
                    count_power: -1,
                },
                0.45359237,
            ),
            "ton/ea" | "ton/each" => Self::new(
                UnitDimension {
                    length_power: 0,
                    mass_power: 1,
                    count_power: -1,
                },
                907.18474,
            ),

            // Count and dimensionless values.
            "ea" | "each" | "count" | "counts" | "unit" | "units" | "pc"
            | "pcs" | "piece" | "pieces" | "item" | "items" => {
                Self::new(UnitDimension::count(), 1.0)
            }
            "1" | "unitless" | "dimensionless" => {
                Self::new(UnitDimension::DIMENSIONLESS, 1.0)
            }
            _ => return None,
        };
        Some(unit)
    }

    pub fn to_si(self, value: f64) -> Result<f64, AssemblyError> {
        let converted = value * self.to_si_factor;
        if !value.is_finite() || !converted.is_finite() {
            return Err(AssemblyError::NonFiniteResult);
        }
        Ok(converted)
    }

    pub fn from_si(self, value: f64) -> Result<f64, AssemblyError> {
        let converted = value / self.to_si_factor;
        if !value.is_finite() || !converted.is_finite() {
            return Err(AssemblyError::NonFiniteResult);
        }
        Ok(converted)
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
    /// When enabled, recognized parameter labels are converted to SI before
    /// formula evaluation and recognized component labels are used for output.
    /// Missing in older projects to preserve their previous SI-as-entered behavior.
    #[serde(default)]
    pub convert_units: bool,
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
            convert_units: true,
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
                    UnitDefinition::from_label(&parameter.unit).map(|unit| unit.dimension),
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
                    (UnitDefinition::from_label(&component.unit).map(|unit| unit.dimension), actual)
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

        // Parameter bounds are expressed in the units shown in the editor and
        // therefore checked before conversion. Formula evaluation remains SI.
        let declared_parameters = self.resolve_parameters(overrides)?;
        let mut formula_parameters = BTreeMap::new();
        for parameter in &self.parameters {
            let declared_value = declared_parameters[&parameter.key];
            let formula_value = if self.convert_units {
                match UnitDefinition::from_label(&parameter.unit) {
                    Some(unit) => unit.to_si(declared_value)?,
                    None => declared_value,
                }
            } else {
                declared_value
            };
            formula_parameters.insert(parameter.key.clone(), formula_value);
        }

        let parameter_dimensions = self
            .parameters
            .iter()
            .map(|parameter| {
                (
                    parameter.key.clone(),
                    UnitDefinition::from_label(&parameter.unit).map(|unit| unit.dimension),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let quantity_dimension = UnitDimension::for_takeoff_kind(self.geometry_kind);

        self.components
            .iter()
            .map(|component| {
                let si_quantity =
                    component.formula.evaluate(measured_quantity, &formula_parameters)?;
                if si_quantity < 0.0 {
                    return Err(AssemblyError::NegativeQuantity(component.name.clone()));
                }

                // A recognized output unit is a presentation unit. If a custom
                // input label makes the expression untyped, leave the result in
                // its existing numeric basis rather than guessing a conversion.
                let quantity = if self.convert_units {
                    match (
                        UnitDefinition::from_label(&component.unit),
                        component
                            .formula
                            .infer_dimension(quantity_dimension, &parameter_dimensions)?,
                    ) {
                        (Some(unit), Some(actual)) if unit.dimension == actual => {
                            unit.from_si(si_quantity)?
                        }
                        (Some(_), Some(actual)) => {
                            return Err(AssemblyError::ComponentDimensionMismatch {
                                component: component.name.clone(),
                                unit: component.unit.clone(),
                                actual: actual.describe(),
                            });
                        }
                        _ => si_quantity,
                    }
                } else {
                    si_quantity
                };

                let waste_adjusted_quantity =
                    quantity * (1.0 + component.waste_percent / 100.0);
                if !waste_adjusted_quantity.is_finite() {
                    return Err(AssemblyError::NonFiniteResult);
                }

                Ok(AssemblyQuantity {
                    component_name: component.name.clone(),
                    unit: component.unit.clone(),
                    quantity,
                    waste_adjusted_quantity,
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
            UnitDefinition::from_label("LF").unwrap().dimension,
            UnitDimension::length(1)
        );
        assert_eq!(
            UnitDefinition::from_label("SF").unwrap().dimension,
            UnitDimension::length(2)
        );
        assert_eq!(
            UnitDefinition::from_label("CY").unwrap().dimension,
            UnitDimension::length(3)
        );
        assert_eq!(
            UnitDefinition::from_label("ea").unwrap().dimension,
            UnitDimension::count()
        );
        assert_eq!(UnitDefinition::from_label("custom load"), None);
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
        legacy_json.as_object_mut().unwrap().remove("convert_units");
        let mut legacy: TakeoffAssembly = serde_json::from_value(legacy_json).unwrap();
        assert!(!legacy.validate_dimensions);
        assert!(!legacy.convert_units);
        assert_eq!(legacy.validate(), Ok(()));

        legacy.validate_dimensions = true;
        assert!(matches!(
            legacy.validate(),
            Err(AssemblyError::IncompatibleFormulaDimensions { .. })
        ));
    }

    #[test]
    fn unit_definitions_convert_common_construction_units_to_and_from_si() {
        let inches = UnitDefinition::from_label("in").unwrap();
        assert!((inches.to_si(6.0).unwrap() - 0.1524).abs() < 1e-12);

        let square_feet = UnitDefinition::from_label("SF").unwrap();
        assert!((square_feet.to_si(1.0).unwrap() - 0.09290304).abs() < 1e-12);
        assert!((square_feet.from_si(1.0).unwrap() - 10.7639104167097).abs() < 1e-10);

        let cubic_yards = UnitDefinition::from_label("CY").unwrap();
        assert!((cubic_yards.to_si(1.0).unwrap() - 0.764554857984).abs() < 1e-12);

        let pounds = UnitDefinition::from_label("lb").unwrap();
        assert!((pounds.to_si(100.0).unwrap() - 45.359237).abs() < 1e-9);

        let short_tons = UnitDefinition::from_label("ton").unwrap();
        assert!((short_tons.to_si(1.0).unwrap() - 907.18474).abs() < 1e-9);

        let gallons = UnitDefinition::from_label("US gal").unwrap();
        assert!((gallons.to_si(1.0).unwrap() - 0.003785411784).abs() < 1e-12);

        let fluid_ounces = UnitDefinition::from_label("fl oz").unwrap();
        assert!((fluid_ounces.to_si(1.0).unwrap() - 0.0000295735295625).abs() < 1e-15);

        let density = UnitDefinition::from_label("lb/ft³").unwrap();
        assert_eq!(density.dimension.length_power, -3);
        assert_eq!(density.dimension.mass_power, 1);
    }

    #[test]
    fn volume_times_density_converts_to_mass_output() {
        let assembly = TakeoffAssembly::new(
            "Concrete mass",
            TakeoffKind::Volume,
            vec![AssemblyParameter {
                key: "density".to_owned(),
                label: "Bulk density".to_owned(),
                unit: "lb/ft³".to_owned(),
                default_value: 150.0,
                minimum: Some(1.0),
                maximum: Some(300.0),
            }],
            vec![AssemblyComponent {
                name: "Mass".to_owned(),
                unit: "ton".to_owned(),
                formula: AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "density".to_owned(),
                    }),
                },
                waste_percent: 0.0,
            }],
        );

        let result = assembly.evaluate(1.0, &BTreeMap::new()).unwrap();
        let expected_short_tons =
            (150.0 * 0.45359237 / 0.028316846592) / 907.18474;
        assert!((result[0].quantity - expected_short_tons).abs() < 1e-10);
    }

    #[test]
    fn assembly_converts_parameter_units_and_component_output_units() {
        let assembly = TakeoffAssembly::new(
            "Six-inch slab",
            TakeoffKind::Area,
            vec![AssemblyParameter {
                key: "thickness".to_owned(),
                label: "Thickness".to_owned(),
                unit: "in".to_owned(),
                default_value: 6.0,
                minimum: Some(1.0),
                maximum: Some(12.0),
            }],
            vec![AssemblyComponent {
                name: "Concrete".to_owned(),
                unit: "ft³".to_owned(),
                formula: AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "thickness".to_owned(),
                    }),
                },
                waste_percent: 5.0,
            }],
        );

        let result = assembly.evaluate(100.0, &BTreeMap::new()).unwrap();
        let expected_cubic_feet = (100.0 * 0.1524) / 0.028316846592;
        assert!((result[0].quantity - expected_cubic_feet).abs() < 1e-9);
        assert!((result[0].waste_adjusted_quantity - expected_cubic_feet * 1.05).abs() < 1e-8);
    }

    #[test]
    fn mass_per_count_parameter_converts_into_short_ton_output() {
        let assembly = TakeoffAssembly::new(
            "Weighted count",
            TakeoffKind::Count,
            vec![AssemblyParameter {
                key: "unit_weight".to_owned(),
                label: "Unit weight".to_owned(),
                unit: "lb/ea".to_owned(),
                default_value: 120.0,
                minimum: Some(0.0),
                maximum: Some(500.0),
            }],
            vec![AssemblyComponent {
                name: "Total weight".to_owned(),
                unit: "ton".to_owned(),
                formula: AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "unit_weight".to_owned(),
                    }),
                },
                waste_percent: 0.0,
            }],
        );

        let result = assembly.evaluate(10.0, &BTreeMap::new()).unwrap();
        assert!((result[0].quantity - 0.6).abs() < 1e-12);
    }

    #[test]
    fn legacy_unit_labels_remain_unconverted_until_enabled() {
        let mut assembly = TakeoffAssembly::new(
            "Legacy six-inch slab",
            TakeoffKind::Area,
            vec![AssemblyParameter {
                key: "thickness".to_owned(),
                label: "Thickness".to_owned(),
                unit: "in".to_owned(),
                default_value: 6.0,
                minimum: None,
                maximum: None,
            }],
            vec![AssemblyComponent {
                name: "Concrete".to_owned(),
                unit: "ft³".to_owned(),
                formula: AssemblyFormula::Multiply {
                    left: Box::new(AssemblyFormula::Quantity),
                    right: Box::new(AssemblyFormula::Parameter {
                        key: "thickness".to_owned(),
                    }),
                },
                waste_percent: 0.0,
            }],
        );
        assembly.convert_units = false;
        let legacy_result = assembly.evaluate(100.0, &BTreeMap::new()).unwrap();
        assert!((legacy_result[0].quantity - 600.0).abs() < 1e-12);

        assembly.convert_units = true;
        let converted_result = assembly.evaluate(100.0, &BTreeMap::new()).unwrap();
        assert!((converted_result[0].quantity - (15.24 / 0.028316846592)).abs() < 1e-9);
    }

    #[test]
    fn formula_tree_round_trips_through_project_json() {
        let assembly = TakeoffAssembly::built_in_templates().remove(0);
        let json = serde_json::to_string(&assembly).unwrap();
        let parsed: TakeoffAssembly = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, assembly);
    }
}
