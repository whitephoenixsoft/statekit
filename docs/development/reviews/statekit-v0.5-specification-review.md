---
project: statekit
category: review
version: 0.5
status: draft
review-status: needs-review
---
# Statekit v0.5 Specification Reconciliation

## Baseline and scope

This review proposes documentation changes against [feature/ds-functions at 2921c0acde8344bef7cb2957e67aaf12766a30ad](https://github.com/whitephoenixsoft/statekit/commit/2921c0acde8344bef7cb2957e67aaf12766a30ad). The branch resolved to this commit when retrieved. The commit is titled `updated machine instance`.

The review used the repository tree at that commit. All 79 file blobs were retrieved and their Git blob hashes matched the tree. The relevant source modules, test files and outlines, governance, document structure, both roadmaps, and selected pre-1.0 research informed the review. Benchmark implementation and historical benchmark results were retained in the snapshot and were outside the semantic review. The specification changes are proposals for maintainer review.

The traceability method was [project-traceability](https://github.com/whitephoenixsoft/skills-methodologies/blob/7609e22420e8e834958c8a9dacd67cf6ba59d683/skills/project-traceability/SKILL.md), version 0.3.1, at commit `7609e22420e8e834958c8a9dacd67cf6ba59d683`. The [knowledge management method](https://github.com/whitephoenixsoft/skills-methodologies/blob/7609e22420e8e834958c8a9dacd67cf6ba59d683/skills/knowledge-management-promotion/SKILL.md), version 0.1.0, informed the separation of proposals from accepted decisions.

## Project Core findings

The core remains minimal and unchanged. INV-015 and INV-017 support independent membership and logical uniqueness. INV-016 and INV-018 distinguish isolation from terminality. INV-001 and INV-009 through INV-014 support immutable definitions, independent traversal, failure preservation, and logical equality. INV-002 and INV-003 remain retired.

INV-005 describes the current string identity. INV-017 already allows a name or identifier, so the current string contract can be specialized later without requiring a generic API now. BI-001 limits the meaning of inspection to structural facts and keeps workflow and pathfinding policy outside the library.

No new durable invariant is proposed. If generic identity is accepted later, review the wording and scope of INV-005 and D-013 with the maintainer. Any change to the durable meaning of identity requires a separate decision. The Project Core, tests, test outlines, source, benchmarks, and roadmaps are unchanged.

## Documentation changes

| Artifact | Change |
| --- | --- |
| [Foundation Specification](statekit/statekit-specification.md) | Completes the two-set model, registration, direct queries, counts, enumeration, classification, errors, instance behavior, and current string identity. Replaces the misleading component sketches with the independent state-set relationship. |
| [Detailed Specification](statekit/statekit-detailed-spec.md) | Completes component ownership, cross-component coordination, delegation, logical equality, and representation decisions. Adds a focused `StateError` section for the public error contract. |
| This report | Records the core review, identifier changes, discrepancies, and verification evidence. |
| [Roadmap alignment](statekit-v0.5-roadmap-alignment.md) | Records future generalization and indexing considerations separately from current contracts. |

### Foundation identifiers

All FS-001 through FS-044 retain their identities. FS-004 now establishes FS-003 through implicit registration. FS-005 makes direction explicit. FS-006 explicitly permits nonempty state sets without transitions. FS-009 and FS-010 state membership-sensitive classifications and the effect of self transitions. FS-011 makes the retired self-transition restriction inapplicable. FS-012 links to INV-001.

FS-013 through FS-019 clarify direct membership, enumeration scope, unknown inputs, and emptiness. FS-020 through FS-022 clarify exact name matching and logical equality. FS-023 through FS-030 clarify instance initialization, current-state traversal, failure, sharing, and equality. FS-031 through FS-035 identify registration, timing, and the complete build result. FS-036 through FS-044 clarify endpoint and name semantics. These changes make existing behavior explicit. The former implication that a self transition itself is terminal or isolated was corrected to refer to its state.

New identifiers after FS-044 describe independent contracts.

| IDs | Meaning |
| --- | --- |
| FS-045, FS-046 | Distinct state and transition counts, including builder counts |
| FS-047, FS-048 | Complete, unique state and transition enumeration |
| FS-049, FS-050 | Transition origins and direct outgoing targets |
| FS-051, FS-052 | Transition validation and registration error outcomes |
| FS-053, FS-054 | Successful traversal and unknown initial state |
| FS-055, FS-056 | Shared definition access and the relative traversal query |
| FS-057 | Standard error integration |
| FS-058, FS-059 | Behavior of the existing deprecated query and registration APIs |
| FS-060 | Instance usability after the creating machine handle is dropped |

FS-015 remains the overview. The new enumeration contracts specify each projection. FS-026 now records the error payload on failure, while FS-053 records success. FS-052 records the two name-error categories without promising which error wins when multiple inputs are invalid. FS-030 and FS-022 use “if and only if” to state the observed equality boundary explicitly. FS-038 likewise makes transition inequality for differing endpoints explicit. FS-030 and FS-038 previously stated only the equal case, so the proposed wording strengthens the written contract. FS-053 adds the success condition and postcondition to the earlier one-way traversal restriction. FS-034 and FS-035 make the absence of additional build restrictions explicit. These commitments follow the reviewed implementation and are proposed for review. They do not introduce new input restrictions.

### Detailed identifiers

DS-001 through DS-030 retain their historical responsibilities. The invalid `FA-019` reference is corrected to `FS-019`. The existing DS-005 remains the `MachineInner` transition-validation contract, and the facade references it. DS-021 remains the necessary endpoint condition. DS-006 through DS-008 link to the completed foundation contracts. DS-009 identifies the current shared handle as a representation choice.

New identifiers after DS-030 allocate contracts as follows.

| IDs | Owner and meaning |
| --- | --- |
| DS-031 | Builder establishes endpoint membership before recording a pair |
| DS-032 | Inner compares full logical definitions across registries |
| DS-033–DS-039 | Instance initialization, relative validation, success, failure, independence, definition access, and equality |
| DS-040–DS-044 | Registry registration, resolution, identity lifetime, enumeration/counting, and logical equality |
| DS-045–DS-049 | Transition collection insertion, membership, count/enumeration, outgoing targets, and unique origins |
| DS-050–DS-051 | Name validation and exact symbolic identity |
| DS-052–DS-053 | Transition endpoint projection and equality |
| DS-054 | Error interface and matchable variants |
| DS-055–DS-059 | Current registry, pair collection, name, transition view, and instance representations |

The representation identifiers describe current implementation choices. They do not constrain future public identity or storage. The public facade references the delegated contracts. The builder establishes cross-component membership, and `MachineInner` relies on it. `Transitions` alone cannot validate that its identities belong to the registry. The current inner constructor does not repeat that validation.

### Relationship changes

| Relationship | Application |
| --- | --- |
| Refines | Foundation contracts narrow applicable core invariants and the structural enumeration overview, including INV-001, INV-004, INV-005, INV-007 through INV-012, and INV-013 through INV-018. |
| Establishes | FS-004 and FS-031 establish FS-003. FS-054 establishes initial membership under FS-023. DS-031 identifies the coordinating owner. |
| Realizes | Component contracts allocate foundation behavior, including registry membership, transition projection, instance traversal, and equality. |
| Preserves | The immutable definition, membership-sensitive classifications, and failed traversal preserve their referenced contracts. |

The links describe semantic responsibility. They do not assert that a test ran.

## Discrepancies and unresolved decisions

All findings below are L3 source inspections against the baseline above. No finding asserts a successful Rust run.

| Finding | Observation and action |
| --- | --- |
| R-01 · Stale comment | `src/transition.rs` says the source and target differ. The builder and tests permit self transitions, consistent with FS-007 and retired INV-002. Correct the source comment in a separate change. |
| R-02 · Stale comment | `src/machine.rs::is_empty` documents the absence of transitions. The implementation checks both states and transitions. Correct the comment to include independent states. |
| R-03 · Incomplete comments | `src/builder.rs::state_count` and `src/inner.rs::contains_state` describe states only through transitions. Both include independent states. Correct the comments separately. |
| R-04 · Structural omission | The original foundation diagrams omit independent membership. The replacement table includes both state and transition sets. |
| R-05 · Broken reference | The original detailed specification contained an invalid `FA-019` reference and incomplete component sections. The reference is corrected and ownership is allocated. |
| R-06 · Stale traceability | The unit outline covers the older active invariant set and contains `differe nt_machines_are_not_equal`. INV-015 through INV-018 need outline review. The locator is `src/inner.rs::partial_eq::different_machines_are_not_equal`. Leave the outline for a separate task. |
| R-07 · Overstated evidence | The unit outline describes transition references. The API returns `Transition` values with private borrowed fields. The failing UI case checks field privacy, not a mutable iterator item type. Revise the evidence description in a separate outline update. |

The current code validates the source before the target when both names are invalid. No precedence guarantee is proposed. The stability of exact display text beyond the existing tests is also uncommitted. Future generic identity and indexing decisions are recorded in the separate roadmap report. No unresolved design proposal has been promoted into the Project Core.

## Open decisions

- Error precedence when both registration inputs are invalid remains unspecified. The current implementation checks the source first. Decide whether callers need a stable precedence before adding a promise.
- Exact display-message stability remains unspecified. The existing tests assert particular messages, while the proposed public contract identifies matchable variants and payloads.
- Public generic identity, future incoming queries, reachability, and indexing remain planning decisions. The separate roadmap report records the questions without selecting a design.

No unresolved decision blocks the current structural contracts. Any proposed change to durable intent remains subject to maintainer approval.

## Verification evidence

The inventory below uses source and test locators at the baseline. A named test is evidence of an assertion in source. It does not establish a successful run. L3 denotes semantic inspection of the cited behavior. L4 requires successful or failed execution evidence for the exact revision.

### Execution discovery

- GitHub Actions run searches for the pinned SHA used push, pull request, schedule, and workflow dispatch. Each returned no matching runs. The repository Actions endpoint filtered by `head_sha` returned zero runs, as did the branch-filtered query.
- The commit check-suite and check-run endpoints returned zero entries. The combined status contained no statuses. There were no matching jobs, steps, logs, or artifacts to inspect.
- The workflow definition `.github/workflows/rust-ci.yml` specifies formatting, Clippy, unit/integration/property/UI tests, doc tests, and packaging. Its push triggers cover `develop` and `main`, so the feature branch does not itself trigger that workflow on push. Manual or pull request runs remain possible.
- A local attempt to run `cargo test --locked --offline --all-targets` failed before execution with exit 127 because `cargo` was unavailable. No Rust tests, doc tests, or benchmarks were executed locally. No matching CI record was found in the searched surfaces. This does not establish that tests have never run elsewhere.

### Contract evidence and gaps

| Contracts | Existing source evidence | Remaining verification opportunity |
| --- | --- | --- |
| FS-001–FS-006, FS-031–FS-035 | `src/builder.rs::try_state` tests include independent, duplicate and invalid states. `src/builder.rs::build_allows_empty_machine`; `tests/transition_tests.rs::exposes_machine_structure_for_inspection` includes an independent state. Builder source establishes endpoints before insertion. | Check successful build preserves an explicit state added without any edge and all duplicate combinations. The consuming builder cannot be recovered after an error. |
| FS-007–FS-010, FS-017–FS-018 | `src/builder.rs::build_allows_cycles`, `try_allow_self_transition_is_one_transition`. `src/inner.rs::unknown_state_returns_false` in isolation tests; `src/machine.rs::isolated_state_is_terminal`; `tests/transition_tests.rs::terminal_states_report_correctly`. | Add focused instance isolation cases and classification checks for unknown, self-loop and independent states where not directly asserted. |
| FS-011–FS-012 | `tests/ui/fail/machine_internal_access.rs`, `machine_transition_mutation.rs`, and `tests/compile_tests.rs::public_api_contracts` specify external privacy checks. Source inspection shows no public definition mutation. | Compile-time checks establish the tested access restrictions, not every possible public mutation route. |
| FS-013–FS-016, FS-045–FS-050 | `src/inner.rs::targets_from_target_only_state_returns_empty`, `targets_from_self_transition_returns_itself`; `src/machine.rs::try_state_returns_1_item` in state-count tests; `tests/transition_tests.rs::exposes_machine_structure_for_inspection`; `tests/property_tests.rs::model_and_machine_agree_on_sources`, `model_and_machine_agree_on_targets_from`, and `model_and_machine_agree_on_transitions`. | The property model derives states from endpoints. Add generated independent states and compare enumeration lengths as well as sets to detect duplicate yields. |
| FS-019–FS-022 | `src/inner.rs::is_empty_state`, `similar_machines_in_different_order_are_equal`; `src/registry.rs::similar_registries_are_equal`; `tests/property_tests.rs::case_distinct_names_are_different`. | Add public equality cases with identical edges and different isolated states, and reordered independent registrations. Test canonically equivalent but distinct Unicode spellings if exact identity is important to consumers. |
| FS-023–FS-030, FS-053–FS-056, FS-060 | `src/instance.rs::initial_unknown_state_fails_with_unknown_initial_state_error`, `transition_validation_uses_current_state_not_initial`, `transition_to_failure_does_not_change_the_state`, `two_instances_are_independent`, and `machine_returns_handle_to_same_machine_inner` and `instance_functions_with_no_handle`. Equality tests cover differing position and definition. `tests/property_tests.rs::model_and_instance_agree_on_attempts` compares successive outcomes and positions. | Extend failure assertions to the observable machine and classification results. Add instance equality across independently built definitions with different isolated states. |
| FS-036–FS-044 | `src/transition.rs::source_returns_correct_value`, `target_returns_correct_value`, `similar_transitions_are_equal`, `different_transitions_are_not_equal`; `src/state_name.rs::validate_state_name_unicode_leading_whitespace_returns_error` and name equality tests. | Include Unicode trailing whitespace and normalization-distinct valid names in focused or generated cases. |
| FS-051–FS-052, FS-057–FS-059 | `src/inner.rs::validate_transition_not_exists_returns_invalid_error`; `src/builder.rs::try_allow_errors_for_ambiguous_source_state`, `allow_panics_for_empty_source_state`. `tests/error_tests.rs::verify_std_error_compliance`; `src/machine.rs::targets_returns_none_when_source_has_no_outgoing_transitions`. | Check unknown and invalid-looking query inputs preserve payloads across each error path. Keep legacy compatibility checks while those methods remain public. |

### Internal contract evidence

| Contracts | Evidence and limits |
| --- | --- |
| DS-001–DS-009, DS-021 | `src/machine.rs` delegates to `MachineInner`. Public and compile-time evidence is listed above. DS-005 is implemented in `src/inner.rs::validate_transition`. |
| DS-010–DS-020, DS-031 | `src/builder.rs::try_allow` validates both names before either registration; `try_state` validates before insertion. Existing focused builder tests exercise the failure and duplicate cases. Inspect the order of operations for atomic registration. |
| DS-022–DS-030, DS-032 | `src/inner.rs` resolves endpoints and compares logical pairs; `similar_machines_in_different_order_are_equal` checks reordered edges. Construction relies on the builder. Directly test or inspect cross-component consistency when changing the constructor. |
| DS-033–DS-039 | `src/instance.rs` construction, traversal, equality and sharing tests cover the current position and shared definition. No focused instance-isolation test was located. |
| DS-040–DS-044 | `src/registry.rs::duplicate_state_returns_old_id`, `id_maps_back_state`, `new_state_preserves_existing_ids`, `similar_registries_are_equal`. Check local identity validity across registration and logical equality across different assignments. |
| DS-045–DS-049 | `src/transitions.rs::duplicate_transition_is_stored_once`, `contains_is_directional`, `targets_from_one_source_multiple_targets`, `sources_returns_all_source_states`. Endpoint validity depends on the coordinator. |
| DS-050–DS-054 | `src/state_name.rs` validation and equality tests, `src/transition.rs` endpoint and equality tests, `src/error.rs` display tests and `tests/error_tests.rs` trait bound. |
| DS-055–DS-059 | Source inspection of the respective component fields establishes the current representation. These are not public behavioral obligations. |

INV-006 is exercised by `tests/transition_tests.rs::machine_can_be_built_from_runtime_owned_transitions`. INV-009 and INV-012 also have the external `independent_multi_threaded_instances` case. Retired invariants do not require positive coverage. INV-015 through INV-018 require their own outline updates in a later testing task.

Coverage has been partially evaluated. The denominator is the active Project Core invariants and the current FS and DS contracts in the proposed files. Existing evidence is uneven for independent states, cross-representation equality, and some facade behavior. No executed Rust evidence was established at this revision. The test outlines and tests were left untouched.

### Local documentation checks

`git diff --check` passed. The identifier check found one definition for every FS-001–FS-060 and DS-001–DS-059, with no missing or duplicate identifiers. Relative document links resolved. The working diff changed only the four documentation files listed above. These checks do not execute Rust behavior.
