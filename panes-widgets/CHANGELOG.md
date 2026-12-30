# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.3](https://github.com/jostled-org/panes/compare/panes-widgets-v0.4.2...panes-widgets-v0.4.3) - 2026-12-30

### Added

- *(panes-widgets)* add a two-axis virtual grid with keyed cell focus

## [0.4.2](https://github.com/jostled-org/panes/compare/panes-widgets-v0.4.1...panes-widgets-v0.4.2) - 2026-12-29

### Other

- name Jostled, LLC as copyright holder

## [0.4.1](https://github.com/jostled-org/panes/compare/panes-widgets-v0.4.0...panes-widgets-v0.4.1) - 2026-12-28

### Added

- *(panes-widgets)* support palette-core themes in ratatui

## [0.4.0](https://github.com/jostled-org/panes/compare/panes-widgets-v0.3.0...panes-widgets-v0.4.0) - 2026-12-28

### Added

- *(panes-widgets)* [**breaking**] add choice values, tones and text-colored icons

## [0.3.0](https://github.com/jostled-org/panes/compare/panes-widgets-v0.2.0...panes-widgets-v0.3.0) - 2026-12-28

### Added

- [**breaking**] Add `TextFlow::Clamp(n)` for captions with a line limit. Exhaustive matches on `TextFlow` need a new arm.
- Add `CanvasStyle` for native focus fills, ring widths, text and icon sizes, corner radii, gutters and host-provided row images. Existing drawing methods keep their defaults.

### Changed

- Reduce wrapping measurements with a bounded search over UTF-8 prefixes.

## [0.2.0](https://github.com/jostled-org/panes/compare/panes-widgets-v0.1.1...panes-widgets-v0.2.0) - 2026-12-28

### Added

- [**breaking**] add interactive charts and reactive Leptos components

### Fixed

- [**breaking**] preserve telemetry accuracy and add Leptos keyboard navigation

## [0.1.1](https://github.com/jostled-org/panes/compare/panes-widgets-v0.1.0...panes-widgets-v0.1.1) - 2026-12-28

### Added

- *(panes-widgets)* render 39 controls across all five exporters
