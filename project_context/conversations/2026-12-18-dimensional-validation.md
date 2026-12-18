# 2026-12-18 — Dimension-aware takeoff assembly formulas

## Request and starting point

The user asked to review the current PlanCrawler GitHub repository and continue development. The repository uses main as its default branch. The latest work already included the Dimension markup tool, dark/light appearance choice, automatic compatible takeoff-item creation, and editable keyboard shortcuts with Escape returning to Pan/Selection.

## Implementation

Added formula dimension inference in the core assembly engine:

- Recognized dimensions: length, area, volume, count, and dimensionless.
- Addition and subtraction reject expressions whose known operand dimensions differ.
- Multiplication and division add/subtract dimensional exponents.
- Recognized component output labels must match the inferred formula result.
- Recognizes common metric/imperial labels and construction-estimating abbreviations such as LF, SF, CY, and EA.
- Unknown/custom labels remain untyped, preserving custom-label flexibility but skipping dimensional guarantees for those expressions.

Added Validate formula dimensions in the Takeoff Assembly Editor. New definitions and built-in templates enable validation by default. The serialized boolean defaults to false when absent, so older project files without the field retain the permissive behavior they had before this feature; users can enable checks on those definitions after reviewing them.

No unit conversion was added. The assembly engine continues to use SI numeric values; labels classify dimensions only. Mass-based dimensions, custom unit definitions, and explicit conversion remain future work.

## Regression coverage

Five core tests were added for built-in template dimensional validity, incompatible formula addition, output-unit mismatch, common construction unit aliases, and backward-compatible deserialization/upgrading of legacy assemblies.

Manual Windows coverage was added to docs/REGRESSION_TEST_PLAN.md for built-in formulas, invalid formulas, output mismatches, unit aliases, legacy project compatibility, toggling validation, and save/reopen persistence.

## Source commits

- 7e0f701ca17f633d3723196db7cc79a33929cb7e — dimensional validation in the formula engine.
- 8f7c6f04509e629c35d29363d4c24fce32e55c84 — editor checkbox and explanation.
- 9872e966b38b5b2581feb742223a65b1d25a35e1 — unit-label normalization correction.
- 5d8095aaba48141bee1bc111ffe0937181cd0a31 — dimensionally valid division-by-zero test fixture.
- 1719547137dfce9014c2a459cab24653ffe41f9c — Rust formatting correction.

## Verification state

Rust CI run 50400164218 was in progress when this summary was written. No local Cargo build was possible because the container could not resolve github.com for cloning. The Windows packaging workflow is manual/tag-triggered under the current workflow policy, so no Windows package/runtime result for this exact source revision is claimed.

## Next steps

1. Confirm Rust formatting, all workspace tests, and Clippy on the exact latest source commit; fix any findings before proceeding.
2. Build a current Windows test package when the manual workflow is available and run the new assembly formula regression checks.
3. Expand unit semantics to additional physical dimensions and explicit conversions; keep unknown custom unit labels visible as untyped rather than silently converting them.
4. Continue with civil/site assemblies and detailed bid-ready CSV/Excel exports.