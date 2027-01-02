# Changelog

All notable changes to Statekit are documented in this file.

## [Unreleased]
## [0.5.0]

Version 0.5 establishes Statekit as a general-purpose, immutable state-machine data structure for validation, inspection, and traversal. States and transitions are now independent structural elements, and previously imposed structural restrictions have been removed.

For breaking changes, see [MIGRATION.md](MIGRATION.md).

### Added

- Added `MachineBuilder::try_state()` for registering states independently of transitions.
- Added `Machine::state_count()` for determining the number of unique states in a machine definition.
- Added `MachineBuilder::is_empty()` and `Machine::is_empty()` for determining whether a definition contains no states and no transitions.
- Added `Machine::is_isolated()` and `MachineInstance::is_isolated()` for identifying states with no incoming or outgoing transitions.

### Changed

- Machine definitions may now contain zero states and zero transitions, or states without transitions.
- Self-transitions are now permitted when explicitly registered.
- State membership is no longer derived exclusively from transition endpoints. `states()`, `contains_state()`, and state counts now include independently registered states.
- Machine instances may now be initialized at independently registered states.
- `Machine::is_terminal()` now requires the specified state to belong to the machine definition. Unknown states are no longer considered terminal. This is a breaking behavioral change.
- Changed `Transition` to a borrowed representation, `Transition<'a>`. `Machine::transitions()` now returns transition values borrowing their endpoints rather than references to owned transition values. This is a breaking API change.
- Machine equality now compares both logical state membership and directed transition membership, regardless of registration order or internal identity assignment.
- `MachineBuilder::build()` now permits empty definitions while retaining its existing `Result<Machine, StateError>` return type.

### Removed

- Removed `StateError::NoTransitions` because machine definitions are no longer required to contain transitions. This is a breaking change.
- Removed `StateError::SelfTransition` because self-transitions are now valid. This is a breaking change.

### Internal Architecture

- Introduced an internal state registry that manages unique logical states and their internal identities.
- Separated state storage from transition storage.
- Changed transition storage to reference internal state identities rather than owning endpoint state names.
- Changed machine instances to maintain their current state using an internal state identity rather than an independently owned state name.
- Refactored structural queries and equality comparisons to preserve logical behavior independently of internal identity assignment.

### Testing

- Expanded unit and integration tests to cover
  independent states, empty definitions, self-transitions, state counting, isolation, terminality, and logical equality.
- Updated property tests and their underlying generators and models to accommodate empty definitions and self-transitions.
- Updated compile-time tests to reflect the borrowed transition representation.
- Added compile-time tests for v0.5 README and migration guide examples.
- Preserved historical documentation examples separately from current documentation tests.
- Added Rust CI for formatting, Clippy, automated testing, documentation testing, and package verification.
- Added automated dependency security auditing.

### Documentation

- Updated the Project Core to establish independent state membership, logical state uniqueness, isolation, and revised terminality semantics.
- Retired the invariants prohibiting self-transitions and empty transition sets.
- Revised the foundation specification to describe representation-independent structural and behavioral contracts.
- Added a detailed specification allocating contracts and responsibilities to implementation components. Can only be found in the public GitHub site.
- Updated the unit and property test outlines to reflect the revised invariants and test coverage.
- Rewrote the README and crate documentation to establish validation, inspection, and traversal as Statekit's primary capabilities.
- Updated crate metadata and keywords to reflect Statekit's identity as a state-machine data structure.
- Updated the migration guide with v0.4 to v0.5 compatibility guidance.
- Updated the implementation roadmap and project governance documentation.

## [0.4.1]

### Added

- Added doc tests to each of the public API functions.
- Added `trybuild` compile-time API tests to further verify invariants and for more testing coverage.
- Added more unit test, integration tests, and property tests.

### Documentation 

- Statekit project keywords have been updated to include validation, graph, and data-structure.
- Updated README and added section Terminality to include examples on how to use `is_terminal`.
- Corrected README and MIGRATION document wording and examples.
- Updated property test and unit test outlines with additional coverage support. They also now represent the source of truth for the traceability of each.
- Updated project roadmap to include next canditates for the next few releases.

## [0.4.0]

### Added

- Added `MachineInstance` for stateful traversal of a `Machine` definition through `Machine::instance()`. Instances maintain independent traversal state and are thread-safe. See [MIGRATION.md](MIGRATION.md) for details.
- Added `StateError::UnknownInitialState` for invalid instance construction.
- Added `Machine::is_terminal(state)` to determine whether a state has no outgoing transitions.
- Added memory benchmarks alongside the existing performance benchmarks. All benchmarks can be run with `cargo bench`.
- Added v0.4 performance and memory benchmark baselines.

### Documentation

- Updated the README and API documentation with `MachineInstance` usage examples.
- Updated benchmark documentation to cover instance operations and memory measurements.
- Added a Project Core document defining Statekit's project intent, invariants, and architectural decisions.
- Added a unit-test outline, mapping project invariants to unit and integration test evidence.
- Updated the property-test outline to map property tests to project invariants.
- Refined the specification to focus on domain requirements and behavioral contracts.

## [0.3.1]

### Added

- Added property-based testing with `proptest`; property tests run with the existing test suite using `cargo test`.
- Added Criterion benchmarks for machine construction and query operations; run them with `cargo bench`.

### Documentation 

- Added a property test outline describing the property-test coverage.
- Added benchmark baseline documents, showing performance for v0.3. 
- Added acknowledgements for ecosystem crates and linked the benchmark documentation from the README.
- Updated `lib.rs` documentation to remove version-specific GitHub documentation links.
- Updated `MIGRATION.md` for clarity.

## [0.3.0]

For breaking changes, [Please see MIGRATION.md](MIGRATION.md) for details.

### Added

- Added the public `Transition` type for representing directed transitions with `source()` and `target()` accessors.
- Added `Machine::transitions()` for iterating over all transitions in the machine.

### Changed

- Refactored internal transition storage around validated `Transition` values.
- Changed `Machine::targets_from()` to return an iterator directly instead of an optional iterator. Sources with no outgoing transitions now produce an empty iterator. This is a breaking change.
- Changed `StateError::AmbiguousStateName` to include the offending state name in a `state` field. This is a breaking change.
- Changed `StateError` display messages to quote state values with double quotes instead of backticks.
- Removed the `Default` and `PartialEq` implementations from `MachineBuilder`. Machine construction should use `Machine::builder()`, and builder equality is no longer part of the public API. This is a breaking change.
- Improved `StateError` display messages, including clearer reporting of whitespace-related state-name errors and double-quoted diagnostic values.

### Documentation

- Updated specification to include updated domain responsibilities.
- Updated README examples and API documentation for transition inspection.

## [0.2.0]

### Added

- Added `MachineBuilder::try_allow` for fallible transition construction.
- Added validation that rejects state names with leading or trailing Unicode whitespace.
- Added `StateError::AmbiguousStateName`.
- Added `Machine::sources` for iterating states with outgoing transitions.
- Added `Machine::states` for iterating over all unique states in the machine.
- Added `Machine::targets_from` as a clearer transition-target query.

### Changed

- State names are validated when transitions are added rather than during `build`.
- Internal machine storage now uses validated state-name domain types.
- `MachineBuilder::allow` now validates transitions immediately and panics on invalid input.

### Deprecated

- Deprecated `MachineBuilder::allow` in favor of `MachineBuilder::try_allow`.
- Deprecated `Machine::targets` in favor of `Machine::targets_from`.

### Documentation

- Added the Statekit specification.
- Added a migration guide.

## [0.1.0]

### Added

- Initial Statekit release.
- Immutable state-machine definitions.
- Builder-based machine construction.
- Transition validation.
- State and transition inspection.
