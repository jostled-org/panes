# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.26.2](https://github.com/jostled-org/panes/compare/panes-v0.26.1...panes-v0.26.2) - 2026-12-30

### Added

- *(panes-widgets)* add a two-axis virtual grid with keyed cell focus

## [0.26.1](https://github.com/jostled-org/panes/compare/panes-v0.26.0...panes-v0.26.1) - 2026-12-29

### Other

- name Jostled, LLC as copyright holder

## [0.26.0](https://github.com/jostled-org/panes/compare/panes-v0.25.1...panes-v0.26.0) - 2026-12-28

### Added

- [**breaking**] add interactive charts and reactive Leptos components

## [0.25.1](https://github.com/jostled-org/panes/compare/panes-v0.25.0...panes-v0.25.1) - 2026-12-28

### Added

- *(panes-widgets)* render 39 controls across all five exporters
- *(panes-widgets)* import the crate and add 39 shared controls

## [0.25.0](https://github.com/jostled-org/panes/compare/panes-v0.24.1...panes-v0.25.0) - 2026-12-16

### Other

- *(deps)* [**breaking**] upgrade taffy to 0.17 and refresh workspace dependencies

## [0.24.1](https://github.com/jostled-org/panes/compare/panes-v0.24.0...panes-v0.24.1) - 2026-12-16

### Added

- *(panes-femtovg)* add scoped panel and overlay drawing

### Fixed

- *(ci)* correct cargo-deny version syntax for libloading

## [0.24.0](https://github.com/jostled-org/panes/compare/panes-v0.23.0...panes-v0.24.0) - 2026-12-05

### Other

- *(deps)* [**breaking**] update dependencies, taffy to 0.16, egui to 0.38

## [0.23.0](https://github.com/jostled-org/panes/compare/panes-v0.22.0...panes-v0.23.0) - 2026-10-25

### Added

- [**breaking**] add grid row spans, tree card spans, and css skeleton

## [0.22.0](https://github.com/jostled-org/panes/compare/panes-v0.21.0...panes-v0.22.0) - 2026-10-23

### Other

- *(deps)* [**breaking**] update dependencies, taffy to 0.15, egui to 0.37
- ignore docs by default and publish public guides by negation

## [0.21.0](https://github.com/jostled-org/panes/compare/panes-v0.20.0...panes-v0.21.0) - 2026-07-22

### Other

- flatten nesting to satisfy pedant max-depth
- *(deps)* [**breaking**] update dependencies, taffy to 0.12, egui to 0.35

## [0.20.0](https://github.com/jostled-org/panes/compare/panes-v0.19.0...panes-v0.20.0) - 2026-06-18

### Other

- add check subcommand to pedant invocation
- *(deps)* [**breaking**] update dependencies and migrate taffy to 0.11

## [0.19.0](https://github.com/jostled-org/panes/compare/panes-v0.18.5...panes-v0.19.0) - 2026-04-13

### Added

- [**breaking**] grid containers, decoration panels, focus outcome API, and validation hardening

### Other

- add pedant override for wasm json_types and gitignore memory/

## [0.18.5](https://github.com/jostled-org/panes/compare/panes-v0.18.4...panes-v0.18.5) - 2026-04-07

### Fixed

- *(ci)* disable taffy default features to exclude MPL-2.0 cssparser

### Other

- update taffy 0.9→0.10 and egui 0.33→0.34

## [0.18.4](https://github.com/jostled-org/panes/compare/panes-v0.18.3...panes-v0.18.4) - 2026-04-07

### Other

- update dependencies
- updated README

## [0.18.3](https://github.com/jostled-org/panes/compare/panes-v0.18.2...panes-v0.18.3) - 2026-03-27

### Added

- *(panes-egui)* add EguiFrame resolve wrapper for DX consistency

### Other

- add .mcp.json to gitignore

## [0.18.2](https://github.com/jostled-org/panes/compare/panes-v0.18.1...panes-v0.18.2) - 2026-03-26

### Fixed

- *(panes-ratatui)* fix resolve_layout lifetime, update docs for TerminalFrame

## [0.18.1](https://github.com/jostled-org/panes/compare/panes-v0.18.0...panes-v0.18.1) - 2026-03-26

### Added

- *(panes-ratatui)* add TerminalFrame resolve-and-convert pipeline

## [0.18.0](https://github.com/jostled-org/panes/compare/panes-v0.17.2...panes-v0.18.0) - 2026-03-25

### Other

- strip redundant docs, merge DFS, reduce duplication

## [0.17.2](https://github.com/jostled-org/panes/compare/panes-v0.17.1...panes-v0.17.2) - 2026-03-23

### Other

- cache kind sort in resolver, replace serde Value with Serialize derives

## [0.17.1](https://github.com/jostled-org/panes/compare/panes-v0.17.0...panes-v0.17.1) - 2026-03-23

### Other

- add hit-testing, sizing, diff cost, and CSS emit benchmarks
- audit fixes — boundary DFS, deterministic ordering, builder macros

## [0.17.0](https://github.com/jostled-org/panes/compare/panes-v0.16.0...panes-v0.17.0) - 2026-03-22

### Added

- *(panes-wasm)* WasmRuntime/WasmLayout with diffs, scroll, hit-testing
- [**breaking**] content-sizing keywords, overlay/scroll/transition CSS emission

## [0.16.0](https://github.com/jostled-org/panes/compare/panes-v0.15.0...panes-v0.16.0) - 2026-03-22

### Added

- [**breaking**] content-driven sizing and hit-testing primitives

## [0.15.0](https://github.com/jostled-org/panes/compare/panes-v0.14.0...panes-v0.15.0) - 2026-03-21

### Fixed

- *(ci)* remove stale pedant config path

### Other

- [**breaking**] collapse dashboard variants, remove deprecated APIs, double-buffer resolve

## [0.14.0](https://github.com/jostled-org/panes/compare/panes-v0.13.1...panes-v0.14.0) - 2026-03-20

### Added

- cross-container resize with runtime and strategy refactoring

## [0.13.1](https://github.com/jostled-org/panes/compare/panes-v0.13.0...panes-v0.13.1) - 2026-03-19

### Other

- update for CardSpan::FullWidth, deprecated grid/columns, render_overlays

## [0.13.0](https://github.com/jostled-org/panes/compare/panes-v0.12.0...panes-v0.13.0) - 2026-03-18

### Added

- [**breaking**] add CardSpan::FullWidth, consolidate grid strategies into Dashboard, optimize hot paths

## [0.12.0](https://github.com/jostled-org/panes/compare/panes-v0.11.2...panes-v0.12.0) - 2026-03-18

### Added

- [**breaking**] complete responsive layout implementation

## [0.11.2](https://github.com/jostled-org/panes/compare/panes-v0.11.1...panes-v0.11.2) - 2026-03-14

### Other

- link live wasm demo in README

## [0.11.1](https://github.com/jostled-org/panes/compare/panes-v0.11.0...panes-v0.11.1) - 2026-03-13

### Other

- skip CI on docs-only changes and link demo app

## [0.11.0](https://github.com/jostled-org/panes/compare/panes-v0.10.1...panes-v0.11.0) - 2026-03-13

### Fixed

- *(focus)* [**breaking**] prefer cross-axis overlap in spatial navigation and error on unsupported strategies

## [0.10.1](https://github.com/jostled-org/panes/compare/panes-v0.10.0...panes-v0.10.1) - 2026-03-11

### Added

- *(runtime)* make Frame cloneable and expose arc() accessor

## [0.10.0](https://github.com/jostled-org/panes/compare/panes-v0.9.0...panes-v0.10.0) - 2026-03-11

### Added

- [**breaking**] add overlay system, frame diffing, and audit remediation
- [**breaking**] add overlay system, frame diffing, and audit remediation
- [**breaking**] add overlay system, frame diffing, and audit remediation

## [0.9.0](https://github.com/jostled-org/panes/compare/panes-v0.8.2...panes-v0.9.0) - 2026-03-10

### Added

- [**breaking**] unify add_panel API with strategy-aware rebuild and add snapshots

## [0.8.2](https://github.com/jostled-org/panes/compare/panes-v0.8.1...panes-v0.8.2) - 2026-03-09

### Added

- *(runtime)* add swap_next and swap_prev methods

## [0.8.1](https://github.com/jostled-org/panes/compare/panes-v0.8.0...panes-v0.8.1) - 2026-03-09

### Other

- split strategy.rs into module directory and extract resize helpers

## [0.8.0](https://github.com/jostled-org/panes/compare/panes-v0.7.0...panes-v0.8.0) - 2026-03-09

### Other

- [**breaking**] replace stringly-typed errors with structured enums and audit remediation

## [0.7.0](https://github.com/jostled-org/panes/compare/panes-v0.6.0...panes-v0.7.0) - 2026-03-08

### Other

- *(runtime)* [**breaking**] make focus methods infallible and simplify from_tree_and_strategy

## [0.6.0](https://github.com/jostled-org/panes/compare/panes-v0.5.2...panes-v0.6.0) - 2026-03-08

### Added

- [**breaking**] add strategy-independent panel splitting with auto direction

## [0.5.2](https://github.com/jostled-org/panes/compare/panes-v0.5.1...panes-v0.5.2) - 2026-03-08

### Added

- add directional focus navigation

## [0.5.1](https://github.com/jostled-org/panes/compare/panes-v0.5.0...panes-v0.5.1) - 2026-03-08

### Added

- *(ratatui)* add focus-enriched panel iterators

## [0.5.0](https://github.com/jostled-org/panes/compare/panes-v0.4.0...panes-v0.5.0) - 2026-03-08

### Other

- [**breaking**] ergonomic builder API with infallible closures and method splits

## [0.4.0](https://github.com/jostled-org/panes/compare/panes-v0.3.0...panes-v0.4.0) - 2026-03-08

### Added

- [**breaking**] add preset catalog and kind-group index to PanelEntry

## [0.3.0](https://github.com/jostled-org/panes/compare/panes-v0.2.0...panes-v0.3.0) - 2026-03-08

### Other

- [**breaking**] replace FxHashMap with Vec-indexed storage for rects and node_map

## [0.2.0](https://github.com/jostled-org/panes/compare/panes-v0.1.2...panes-v0.2.0) - 2026-03-08

### Added

- add strategy-based runtime mutations and unified panel iteration

## [0.1.2](https://github.com/jostled-org/panes/compare/panes-v0.1.1...panes-v0.1.2) - 2026-03-07

### Other

- add doc comments to all public items and reorganize READMEs

## [0.1.1](https://github.com/jostled-org/panes/compare/panes-v0.1.0...panes-v0.1.1) - 2026-03-07

### Other

- cargo fmt
