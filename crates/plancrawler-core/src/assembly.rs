use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::model::TakeoffKind;

/// A serializable, safe-to-evaluate formula tree. Quantity is the measured takeoff
/// quantity in the source kind's SI unit (m, m², or ea); parameters carry explicit
/// unit labels in their definitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum AssemblyFormula {
    Quantity,
    Constant { value: f64 },
    Parameter { key: String },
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
                0.0,
                5.0,
            ),
            area_material_template(
                "Sidewalk",
                "Concrete",
                "thickness_m",
                "Thickness",
                0.10,
                0.0,
                5.0,
            ),
            area_material_template(
                "Aggregate base",
                "Aggregate base",
                "depth_m",
                "Compacted depth",
                0.15,
                0.0,
                10.0,
            ),
            area_material_template(
                "Excavation",
                "Excavation",
                "average_depth_m",
                "Average depth",
                0.30,
                0.0,
                10.0,
            ),
            area_material_template(
                "Backfill",
                "Backfill",
                "average_depth_m",
                "Average depth",
                0.30,
                0.0,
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
                    "parameter keys, labels, and units must be non-empty and keys unique".to_owned(),
                ));
            }
            if !parameter.default_value.is_finite()
                || parameter.minimum.is_some_and(|value| !value.is_finite())
                || parameter.maximum.is_some_and(|value| !value.is_finite())
                || parameter
                    .minimum
                    .zip(parameter.maximum)
                    .is_some_and(|(minimum, maximum)| minimum > maximum)
                || parameter.minimum.is_some_and(|minimum| parameter.default_value < minimum)
                || parameter.maximum.is_some_and(|maximum| parameter.default_value > maximum)
            {
                return Err(AssemblyError::InvalidParameterValue(parameter.key.clone()));
            }
        }

        if self.components.is_empty() {
            return Err(AssemblyError::InvalidDefinition(
                "at least one output component is required".to_owned(),
            ));
        }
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
    _unused_placeholder: f64,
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
                unit: "m³".to_owned(),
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
    fn formula_tree_round_trips_through_project_json() {
        let assembly = TakeoffAssembly::built_in_templates().remove(0);
        let json = serde_json::to_string(&assembly).unwrap();
        let parsed: TakeoffAssembly = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, assembly);
    }
}
