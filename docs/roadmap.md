---
project: statekit
category: planning
version: 0.5
status: active
review-status: reviewed
---

# Statekit Implementation Roadmap

## Purpose
To define how statekit will evolve over next versions.

## Phases

### Phase 1 - Publishable MVP (v0.1.x) -- COMPLETED

**Goal:** A small, polished crate that does one thing well.

Focus on:
- idiomatic Rust
- Excellent documentation
- Tests
- Clippy clean
- Initial code and file documentation
- README
- CI (GitHub Actions)
- crates.io publication

Expose Models:
- Machine
- MachineBuilder
- StateError

### Phase 2 - Strengthen the model (v0.2) -- COMPLETED

**Goal:** Introduce stronger invariants; make invalid state impossible.

- Further define `StateName`
- `TryFrom`
- Finalize `try_allow()`
- earlier validation
- deprecate `allow()`
- deprecate `targets()`
- add `targets_from()`
- add `sources()`
- add `states()`

### Phase 3 - Better domain model (v0.3) -- COMPLETED

**Goal:** Refactor for better maintenance

Introduce:
- `Transition`
- `Transitions`

These will help correct the domain concepts and start reading like English.

### Phase 4 - Benchmarking -- COMPLETED
**Goal:** Introduce benchmarking to see if it's worth adding indexing

Introduce:
- Benchmarking to measure current design properly
- Property testing 

### Phase 5 - Stateful execution (v0.4) -- COMPLETED

**Goal** Add a machine instance for relative transitions.

Go from:
> "Can this transition occur?"

To:
> "I am currently in this state."

Consider:
- `MachineInstance` for stateful execution
- whether `Machine` should remain the definition type or be renamed
- Adding memory benchmarks preparation for indexing changes.
- Benchmarking for instances

Stateful execution:
- MachineInstance
- current state
- transition_to()
- can_transition_to()
- failed transitions do not mutate state
- settle ownership model

### Phase 6 - Tighten Product Direction (v0.4.1) -- COMPLETED 

**Goal:** Review Core Project document and align direction with evidence.

Consider:
- analysis of product identity and direction (done)
- add traceability to application invariants (done)
- additional doc tests (done)
- add/modify tests to cover core to invariants (done)
- make current readme and migration examples part of the executable tests. (done)
- add passing historical document examples to preserve traceability. Mark each file with provenance information. (done)

Cleanup:
- Changelog (done)
- Final review (done)

### Phase 7 - Data Structure Conversion -- COMPLETED

**Goal:** Establish Statekit as a general, immutable state-transition data structure without imposing consumer-specific configuration restrictions.

Not a release.

Consider:
- updating the project core to remove opinionated restrictions (done)
- updating iterators to support new infrastructure ie empty transitions (done)
- updating specification to match the new architecture (done)
Todo:
- update specification (done)
- change existing validation to match Invariant changes (done)
- update unit tests. Add reversal of the Invariants removed. (done)
- update property tests. Check for test that successful transition does not always change the state. Also update generators to include self transitions. (done)
- update README (done)
- update test outlines (done)

Items to address:
- Self-transitions are valid (done)
- A machine may have zero transitions (done)
- A completely empty machine is valid (done)
- An instance still requires a known initial state (done)
- Terminality is only for existing states. This is a breaking change to 0.4 (done)

### Phase 8 - Additional Data Structure Functions (v0.5) -- COMPLETED

**Goal:** Add API that further support for direct neighbor analysis.

Consider: 
- adding `try_state` to add an independent list of states (done)
- adding `is_isolated` for orphaned single states to machine and machine instance (done)
- adding `is_empty` to the builder and machine (done)
- adding `state_count` to machine (done)

Todo:
- add design document (done)
- update specification (done)
- adding additional api tests (done)
- update outline documents (done)
- update README and add new examples (done)
- add doc tests (done)
- add missing unit tests for state_name fromstr (done)
- change cargo tags and description (done)
- change the lib.rs introduction (done)
- move old README examples to retired compile-time tests (done)
- add new README examples to document compile-time tests (done)
- migration guide updates (done)
- fix historical migration compile tests (done)
- change log updates (done)
- final review (done)
- update GitHub description (done)
- close out roadmap for the phase (done)

Items to address:
- States may exist independently of transitions (done)
- Machine equality includes both states and transitions (done)
- Transition endpoints may continue to introduce state implicitly (done)
- states are isolated when they are not in a transition (done)
- Isolated states are also terminal states because they have no outgoing transitions. (done)

### Phase 9 - Data Structure Tests and Benchmarks (v0.5.1)

**Goal:** Update property tests and benchmarks

Consider:
- adding new memory benchmarks
- adding additional property tests to cover new invariants
- adding new performance benchmarks
- updating benchmark documents
- update outline documents
- adding failing historical document examples to preserve traceability. Mark each file with provenance information.

### Phase 10 - Extended Data Structure Features (v0.6)

**Goal:** Complete queries for direct neighbors and allow machine instance to find its direct neighbors while traversing.

Consider:
- changing machine `sources` to include isolated states because the have no incoming transitions.
- adding `sources_to` for iterating incoming states.
- adding `is_source` for states with no incoming transactions. 
- adding `sources` to machine instance, mapping to `machine.sources_to`.
- adding `targets` to machine instance, mapping to `machine.targets_from`.
- adding new memory benchmarks
- expanding property tests for better coverage
- adding new performance benchmarks
- updating benchmark documents

Items to address:
- `is_isolated` is both a source and a terminal state.
- an independent state is both a source and a terminal state because it's isolated.
- an unknown state is not isolated, a source, or terminal.
- self transitions are not isolated, a source, or terminal.
- states with both incoming and outgoing transitions are not isolated, a source, or terminal.
- `is_source` classifies states mathematically if they are a source, regardless of a transition.

### Phase 11 - Reference Model
**Goal:** Establish an executable semantic baseline

Consider:
- creating a simple self contained model that accurately imitates statekit invariants.
- add property tests for the reference model
- replace the statekit property test model with the reference model.

### Phase 12 - Multiple Representations (v0.7)

**Goal:** Update the public runtime model to support different state identities

Consider:
- exploring one shared structural core with string and generic identity-facing APIs.
- adding additional property tests to cover new implementation

Todo:
Runtime state identity / lowering
- keep original Machine public API
- define generic IdentityMachine\<S\> as an alternative to compare, not the default assumption
- reference MachineInner and make it generic 
- potentially change Machine to call MachineInner\<S\> with StateName as the type

## Phase 13 - Multiple Representation Tests and Benchmarks (v0.7.1)

**Goal:** Update property tests and benchmarks

Consider:
- adding new memory benchmarks
- expanding property tests for better coverage
- adding new performance benchmarks
- updating benchmark documents

### Phase 14 - Optimization (v0.8)

**Goal:** Runtime-oriented internal representation
Evidence-driven indexing and memory tradeoffs

Consider:
- performance/indexing changes for that benchmarks justify them.
- keeping only indexes that justify the tradeoff
- publishing updated benchmark document

Todo:
Runtime indexing / representation optimization. Examples include:
- transition membership index
- adjacency/source index
- state membership index
- cached states/sources
- memory benchmarking
- construction/runtime/memory tradeoff analysis

### Phase 15 - API Freeze (v0.9)

No new features.

Answer questions:
- Should this type exist?
- Is this the right name?
- Should this method return `Result`?
- Should this be &str or `StateName`?
- Is this the API I'd be happy maintaining for five years?


### Phase 16 - Production polish (v1.0)

Only when the API seems acceptable.

Consider:
- publishing post 1.x direction
- removing all deprecated API functions

