---
project: statekit
category: review
version: 0.5
status: draft
review-status: needs-review
---
# Statekit v0.5 Roadmap Alignment

## Scope

This report evaluates future readiness against [feature/ds-functions at 2921c0acde8344bef7cb2957e67aaf12766a30ad](https://github.com/whitephoenixsoft/statekit/commit/2921c0acde8344bef7cb2957e67aaf12766a30ad). It uses the [active roadmap](statekit/docs/roadmap.md), the [post-1.0 roadmap](./roadmap-1.x.md), and the [specification reconciliation](statekit-v0.5-specification-review.md).

The roadmap describes possibilities. The [Foundation Specification](statekit/statekit-specification.md) and [Detailed Specification](statekit/statekit-detailed-spec.md) retain the current string-based contract. The following observations are proposals for future evaluation.

## 1. Structural contracts expected to survive

| Contract | Meaning to preserve |
| --- | --- |
| State membership | States may exist independently of transitions. Registration of an existing logical state does not add another. FS-001, FS-002. |
| Directed membership | Each transition is an ordered pair of member states. Repeated pairs collapse. Reversing a pair with different endpoints produces a distinct pair. FS-003–FS-005. |
| Valid structures | Empty definitions, states without transitions, self transitions, and cycles are valid. FS-006–FS-008. |
| Classification | Terminal means a member with no outgoing transition. Isolated means a member with no incoming or outgoing transition. Unknown states satisfy neither classification. FS-009, FS-010. |
| Queries | Membership, counts, and complete unique enumerations describe the same logical sets. `sources()` returns outgoing origins and `targets_from()` returns direct targets. FS-013–FS-019, FS-045–FS-050. |
| Equality | Machine equality compares both logical sets. Instance equality also compares the current logical state. FS-022, FS-030. |
| Traversal | A known initial state is required. A successful direct move sets the target, and failure leaves the instance unchanged. Instances have independent positions and share immutable definitions. FS-023–FS-029, FS-053–FS-056, FS-060. |
| Projections | Transition endpoints retain the logical source and target. No ordering or internal identifier assignment is implied. FS-036–FS-038, FS-047–FS-050. |

These contracts are the comparison surface for alternative representations. A derived lookup or adjacency structure may accelerate queries, but the authoritative information remains the logical state set and directed transition set. A derived result must agree with those sets, including independent states, without exposing its maintenance strategy.

## 2. String-specific contracts to evaluate later

| Current contract | Future question |
| --- | --- |
| FS-020, FS-021, FS-043, FS-044 | Which exact-match and case-sensitive rules remain specific to strings, and what defines equality for other identities? |
| FS-039–FS-042, FS-052 | How should string validation and its whitespace errors remain available when another identity form is considered? |
| FS-051, FS-054, FS-057 | Existing errors retain supplied strings. How would errors describe other identities while preserving current matching behavior? |
| DS-001, DS-050, DS-051, DS-057 | The public facade currently accepts names and the private name type validates and preserves them. Where would a future design place string specialization? |
| FS-047, FS-049, FS-050, FS-055 and transition projections | Current public results use string views. Any change to result types or lifetimes requires a compatibility review. |

The logical identity of a state and the private identity used to address it are separate concepts. Generic consumer identity and private numeric indexing are independent decisions. The [identity compatibility research](./research/pre-1.0/statekit-generic-state-identity-compatibility-research.md) and [spike handoff](./research/pre-1.0/generic-state-identity-spike-handoff.md) discuss alternatives and compatibility risks. Neither makes a public generic API an accepted requirement.

## 3. Internal contracts sensitive to representation

| Contract | What may change | What must survive |
| --- | --- | --- |
| DS-040–DS-044 | Identity storage, lookup strategy, and assignment | Unique registration, consistent resolution, valid local identities, logical equality |
| DS-045–DS-049 | Pair storage and direct-query algorithms | Directed uniqueness, accurate count, complete pair and neighbor projections |
| DS-022–DS-028, DS-031, DS-032 | Coordination and projection mechanisms | Registered endpoints, coherent queries, immutable definitions, logical equality |
| DS-033–DS-039 | How an instance records its current state and accesses its definition | Valid current state, relative traversal, failure preservation, independent positions |
| DS-009, DS-019, DS-020, DS-029, DS-030, DS-055–DS-059 | Current component and ownership choices | The associated semantic contracts remain valid |

Local identities are meaningful in their own definition. Equal numeric assignments in different definitions do not establish logical equality, and different assignments do not establish inequality. The current borrowed public views and Rust signatures remain compatibility considerations even when physical storage changes.

## 4. Potential specification changes for planned capabilities

- The active roadmap considers incoming neighbors, source classification, and instance-relative neighbor queries in Phase 10. Specify direct incoming membership and unknown-state behavior before promoting them. Define how instance-relative results follow the current state.
- Phase 11 explores alternative identity-facing APIs. Evaluate public compatibility, inference, validation, errors, and consumer needs before deciding whether to generalize, specialize, or retain the existing string facade. No public type or bound is selected here.
- Phase 13 proposes measurement-led indexing. Preserve the logical results above and compare construction, runtime, and memory costs before retaining any derived representation.
- The post-1.0 plan considers root and terminal enumeration and later reachability. Specify membership, direct versus transitive behavior, zero-length paths, and unknown inputs separately. Ordinary traversal and direct queries retain their current scope.

These are future review items. The current specifications contain no index-specific invariants or planned API guarantees.

## 5. Reference-model readiness

The foundation now gives an independent implementation a finite state set, a directed pair set, exact current name identity, explicit registration outcomes, query results, and traversal postconditions. This is sufficient to compare the specified current structural behavior. It does not specify application policy, pathfinding, or future generic identity.

| Comparison concern | Current rule or remaining limit |
| --- | --- |
| Independent states | A model derived only from transition endpoints misses explicitly registered states. Compare the full state set. |
| Direct versus transitive | `can_transition`, `sources`, and `targets_from` concern direct pairs. A path is insufficient. |
| Unknown inputs | Membership and classification are false, outgoing targets are empty, transition validation returns `InvalidTransition`, and unknown initialization returns `UnknownInitialState`. Query inputs are not trimmed. |
| Name errors | Registration rejects empty/whitespace-only names separately from names with boundary whitespace. The precedence of multiple invalid inputs is unspecified. |
| Traversal | Compare success, resulting position, error payload on failure, and unchanged instance state. A successful self transition need not change the position. |
| Equality | Compare logical states and directed pairs, then current position for instances. Ignore local identity assignment and enumeration order. |
| Enumeration | Compare contents and multiplicity without assuming order. Set conversion alone can hide duplicate yields. |
| Implementation assumptions | Borrowed views, local numeric identities, and the current collection types are not model semantics. Public string and lifetime signatures remain part of API compatibility. |

The existing `tests/property_tests.rs` edge-set model is useful evidence for direct pairs and traversal. It derives states from edges, so it does not cover independently registered isolated states. Its set comparisons can also hide duplicate enumeration. The review does not implement or design a replacement reference model. Future identity types, error representation, and any future reachability conventions remain unresolved.

## 6. Roadmap inconsistencies

| Location | Observation |
| --- | --- |
| Active roadmap, Phase 8 | The completed item mentions `is_empty` on the builder and machine. The reviewed API has `Machine::is_empty` but no builder method. Clarify whether the builder item remains intended. |
| Active roadmap, Phase 10 | `sources()` currently means states with outgoing transitions. The proposed `is_source` discussion uses the graph-theoretic zero-incoming meaning. Clarify terminology before adding a predicate. |
| Active roadmap, Phase 10 | The text calls `is_isolated` a source and terminal state. An isolated member has zero incoming and outgoing transitions. State classification and the predicate name need separate wording. |
| Active roadmap, Phase 7 | The phase describes terminality as a breaking change to 0.4, while the core records the retirement of the old restrictions in v0.5. Confirm the intended version history. |
| Post-1.0 Phase 1 and active Phase 10 | Both discuss incoming or root-like inspection. The post-1.0 plan also considers plural terminal enumeration, distinct from the existing single-state predicate. Reconcile scope and timing. |
| Active roadmap, Phases 11 and 13 | The generic identity exploration precedes indexing. The post-1.0 roadmap describes structural analysis and feature organization without settling the generic identity decision. Align the plans when the compatibility decision is made. |
| Post-1.0 Phase 2 | The zero-length reachability note mentions a forbidden self transition. Self transitions are currently permitted. Clarify that zero-length reachability and direct self transitions are independent, and specify unknown-state behavior when reachability is designed. |

No roadmap was edited. The observations above identify planning questions and do not change current semantics.
