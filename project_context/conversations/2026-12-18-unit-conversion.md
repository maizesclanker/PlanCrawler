# 2026-12-18 — SI-backed assembly unit conversion

## Context

The user confirmed that the preceding Windows build was tested and working, and asked to continue with the next prioritized milestone. That confirmation applies to the pre-conversion build only.

## Implementation

Added public `UnitDefinition` and `UnitDimension` types in `plancrawler-core`.

- SI-base dimensions now cover length, mass, and count; area, volume, density, mass-per-area, and mass-per-count are represented through dimensional exponents.
- Recognized metric/US customary units cover length, area, volume, and mass. Common estimating aliases include LF, SF, SY, CY, ea, and count labels.
- Derived units include kg/m², lb/ft², kg/m³, g/cm³, lb/ft³, lb/yd³, ton/yd³, kg/ea, lb/ea, and ton/ea.
- `gal` means US liquid gallons, `fl oz` means US fluid ounces, and `ton` means US short tons. Metric tonnes are recognized separately.
- With conversion enabled, parameter defaults, overrides, and bounds use the parameter's declared unit. Values are normalized to SI before formula evaluation. Recognized component outputs are converted from SI into the component's declared unit.
- Waste is applied after converting the base component quantity to its output unit.
- Unknown/custom labels stay unconverted. No unit conversion is inferred from arbitrary text.

## Backward compatibility

Added serialized `convert_units` with a false default when the field is absent. New definitions and built-in templates set conversion on. Older saved assemblies keep the previous SI-as-entered behavior until the user explicitly enables conversion. Dimensional validation and unit conversion remain separate controls.

## Regression coverage

Added tests for conversion factors and round trips, slab area multiplied by an inch-based thickness producing cubic feet, count multiplied by lb/ea producing short tons, volume multiplied by lb/ft³ density producing short tons, US liquid/fluid volume aliases, and legacy conversion-off behavior.

## Source commits

- 50fb134ba86bd66327fd507a14d0614326ed710e — previous dimensional-validation formatting cleanup.
- bcb70bd658a1e3854629456515b24f8545dd8d12 — unit conversion engine and mass dimensions.
- d01c8dd90b9e81c4d04cecec77dedfffefba00b6 — public core re-exports.
- 17791d41ea252477de1b5d6a907d639f6e482bda — editor controls and guidance.
- 5521fa9ceed0ac58e2923e9aecd8c584d09afad5 — volume aliases and fluid-ounce support.
- 2d3a42f286497c30d411943f6257eefc512f36a0 — conversion and density formula tests.
- 0871db0f3477677645313290a914f0de131dc773, b13d3bee9a70f1cddb62d664cb1f7c65b038ec7f, and f92eba833652468a07490668bf460209aa1c6581 — rustfmt corrections and inch-symbol alias correction.

## Verification state

Rust CI run [50403536435](https://github.com/maizesclanker/PlanCrawler/actions/runs/50403536435) for exact source commit `f92eba833652468a07490668bf460209aa1c6581` was in progress when this note was written. The earlier run on `2d3a42f` failed only at formatting; tests and Clippy were skipped. The user's successful Windows test report applies to the earlier build, not to this new unit-conversion revision. A Windows package and manual conversion regression are still required.

## Next

1. Confirm formatting, all workspace tests, and Clippy on the exact latest source commit.
2. Produce a Windows test package and manually validate conversions, defaults, overrides, waste, save/reopen, and legacy project behavior.
3. Expand the unit catalogue/custom-unit workflow based on real estimating assemblies.
4. Implement a bid-ready Excel workbook with estimate summary, detailed measurements, and consolidated material summary.
5. Expand civil/site assemblies and reusable template import/export.