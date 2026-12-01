# Contributing

Thanks for helping build PlanCrawler. The project is at an early stage, so architectural feedback and focused implementation contributions are especially useful.

## Before opening a pull request

1. Search existing issues and pull requests for related work.
2. For a large feature, open an issue describing the user workflow and proposed design.
3. Keep the core crate independent of GUI, filesystem dialogs, and network services.
4. Add unit tests for geometry, scaling, quantity calculations, and serialization changes.
5. Update the README, relevant architecture notes, and CHANGELOG when behavior changes.

## Local checks

~~~bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
~~~

## Design principles

- Prefer explicit, serializable domain types over UI-specific state.
- Store measurements in source-page coordinates, not screen coordinates.
- Keep scale calibration attached to a drawing page.
- Treat AI output as untrusted suggestions that require review.
- Never store API keys, passwords, or credentials in project files or commits.
- Keep dependencies focused and justify new native/runtime dependencies in the pull request.

## Pull requests

Describe the user-facing change, implementation approach, tests run, platform-specific considerations, and any migration impact to existing .plan files. Include screenshots for substantial UI changes.
