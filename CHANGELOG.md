# Changelog

## [Unreleased]

### Added
- Windows x64 desktop packaging workflow that builds the native app and bundles the matching PDFium runtime.
- Windows test-build instructions and packaging notes.

### Changed
- The main branch is the active development branch; the 0.1.0 foundation is merged.


All notable changes to PlanCrawler are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0), and this project follows semantic versioning once public releases begin.

## [0.1.0] - 2026-12-01

### Added
- Rust workspace with independent core, AI-provider, and native desktop crates.
- Project, drawing, page, takeoff item, measurement, and page-scale domain types.
- Linear, polyline, polygon-area, count, and volume quantity calculations in the core geometry module.
- JSON project persistence with schema versioning and temporary-file replacement.
- Native PDF import and page rendering through PDFium.
- Per-page scale calibration and on-page line, area, and count tools.
- Color-coded measurement overlays, takeoff item waste factors, and quantity rollups.
- Provider interface and OpenAI Responses API integration using image input and strict JSON-schema output.
- Architecture, takeoff workflow, AI integration, roadmap, contribution, and setup documentation.
- GitHub Actions workflow for formatting, tests, and Clippy.

### Notes
- The first desktop workflow currently uses metric quantities.
- PDFium is a separate native runtime dependency and must be installed or packaged with the desktop application.
- AI-generated measurements are not automatically committed to a project; human review is required.
