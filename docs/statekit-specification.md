---
project: statekit
category: specification
category-level: foundational
version: 0.5
status: active
review-status: needs-review
---
# Statekit Specification

## Purpose

This specification defines the Statekit domain model and behavioral contracts. The [Project Core](./project-core.md) defines the durable intent and invariants. The [Detailed Specification](./development/statekit-detailed-spec.md) allocates these contracts to components.

## Structural Model

A machine definition consists of a finite set of logical states and a set of directed transitions.

$M = (S, E)$

Where

- $S$ is a finite set of logical states.
- $E$ is a set of ordered source-target pairs with $E \subseteq S \times S$.

The pair $(a,b)$ denotes a direct transition from $a$ to $b$. It does not imply $(b,a)$ or a path through other states.

### State Membership

**FS-001: Independent State Membership**

A state may belong to a machine definition without participating in a transition.

Refines: INV-015

**FS-002: State Uniqueness**

Registering an existing logical state does not introduce an additional state into the definition.

Refines: INV-017

### Transition Membership

**FS-003: Endpoint Membership**

Every transition endpoint belongs to the machine's state set.

Refines: INV-015

**FS-004: Implicit State Registration**

Adding a transition registers its endpoints when they do not already belong to the machine.

Establishes: FS-003

**FS-005: Transition Uniqueness**

Adding an existing logical transition does not introduce an additional transition. Direction is part of the pair.

Refines: INV-004

### Valid Structures

**FS-006: Empty Definition**

A machine may contain no states and no transitions. A machine may also contain states and no transitions.

**FS-007: Self Relationships**

A state may have a transition to itself. This type of transition is referred to as a self transition.

**FS-008: Cycles**

Cycles may exist between states through transitions.

**FS-009: Terminal States**

A member state is terminal if and only if it has no outgoing transitions. An unknown state is not terminal. A self transition makes its state nonterminal.

Refines: INV-018

**FS-010: Isolated States**

A member state is isolated if and only if it has no incoming or outgoing transitions. An unknown state is not isolated. A self transition makes its state non-isolated. An isolated state is also terminal.

Refines: INV-016

## Machine

A `Machine` is an immutable value-like definition of the allowed states and transitions.

### Construction

- **FS-011: Validated Definition** A machine contains valid state names and transitions between its member states. Self transitions and cycles are valid.
- **FS-012: Definition Immutability** Once constructed, its logical definition cannot change. Preserves: INV-001

### Queries

- **FS-013: Direct Transition Membership** `can_transition(from, to)` is true if and only if the ordered pair belongs to the definition.
- **FS-014: State Membership** `contains_state(state)` is true if and only if the logical state belongs to the definition.
- **FS-015: Structural Enumeration** A machine exposes its states, transition origins, transitions, and direct outgoing targets.
- **FS-016: No Outgoing Targets** `targets_from(state)` is empty when the state has no outgoing transitions, including when it is unknown.
- **FS-017: Terminal Query** `is_terminal(state)` reports the classification defined by FS-009. Refines: INV-018. Preserves: FS-009
- **FS-018: Isolation Query** `is_isolated(state)` reports the classification defined by FS-010. Refines: INV-016. Preserves: FS-010
- **FS-019: Empty Query** `is_empty()` is true if and only if the definition has no states and no transitions.
- **FS-045: State Count** `state_count()` returns the number of distinct member states, including independently registered states.
- **FS-046: Transition Count** `transition_count()` returns the number of distinct directed transitions.
- **FS-047: State Enumeration** `states()` enumerates each member state once, including isolated states. Refines: FS-015
- **FS-048: Transition Enumeration** `transitions()` enumerates each logical transition once with its source and target. Refines: FS-015
- **FS-049: Origin Enumeration** `sources()` enumerates each distinct state with at least one outgoing transition once. An origin may have incoming transitions and may be part of a cycle. Refines: FS-015
- **FS-050: Direct Outgoing Targets** `targets_from(source)` enumerates each target of a direct transition from that source once. It does not include targets reachable only through intermediate states. Refines: FS-015
- **FS-051: Transition Validation** `validate_transition(from, to)` succeeds if and only if FS-013 is true. Otherwise it returns `StateError::InvalidTransition` with the supplied `from` and `to`, including when either name is unknown.
- **FS-058: Legacy Target Query** The deprecated `targets(from)` returns `None` when FS-050 has no results and otherwise returns the outgoing targets.
- **FS-060: Enumeration Order** The enumeration order is unspecified. 

Direct origins and targets are projections of transitions. They do not classify roots or compute transitive reachability.

### Identity and Equality

- **FS-020: Exact Name Matching** State names are matched by their exact UTF-8 contents. Refines: INV-005
- **FS-021: Query Input** Query inputs are not normalized or trimmed. A name that does not exactly match a member is unknown, including a name that would be invalid for registration.
- **FS-022: Machine Equality** Two machines are equal if and only if their logical state sets and directed transition sets are equal. Registration order and internal identity assignment do not affect equality. Refines: INV-013

## Machine Instance

A `MachineInstance` represents mutable traversal state over an immutable machine definition.

### Construction

- **FS-023: Initial Membership** The initial state must already exist in the machine definition.
- **FS-054: Unknown Initial State** If the supplied initial name is not a member, instance construction returns `StateError::UnknownInitialState` containing that name. A member name initializes the instance at that state. Establishes: FS-023

### Current State

- **FS-024: Current Membership** The current state is always a state in the machine definition.

### Traversal

- **FS-025: Traversal Restriction** An instance can transition from its current state only along a direct transition in its machine. Refines: INV-010
- **FS-026: Failed Traversal** A failed transition attempt returns `StateError::InvalidTransition` with the current state and supplied target and has no observable effect on the instance. Refines: INV-011
- **FS-027: Instance Terminality** An instance is terminal when its current state satisfies FS-009.
- **FS-028: Instance Isolation** An instance is isolated when its current state satisfies FS-010.
- **FS-053: Successful Traversal** `transition_to(target)` succeeds if and only if the direct transition from the current state to `target` exists. On success the current state is `target`, including for a self transition. Refines: FS-025
- **FS-056: Traversal Query** `can_transition_to(target)` reports whether the direct transition from the current state to `target` exists without changing the instance.

### Independence

- **FS-029: Independent Instances** Two instances referencing the same machine definition do not change each other's traversal state. Refines: INV-012
- **FS-055: Shared Definition Access** Instances can share an immutable machine definition. The instance's `machine()` exposes the same logical definition independently of its current state. Refines: INV-009
- **FS-060: Definition Lifetime** An instance remains usable after the `Machine` handle that created it is dropped.

### Equality

- **FS-030: Instance Equality** Two instances are equal if and only if their machine definitions are equal and their current logical states are equal. Refines: INV-014

## Machine Builder

The builder validates registrations and constructs a machine.

### State and Transition Membership

- **FS-031: Transition Registration** `try_allow` adds the directed transition and registers its endpoints as needed. Repeated registrations follow FS-002 and FS-005. Establishes: FS-003
- **FS-032: Independent Registration** `try_state` registers a state independently of transitions. Refines: FS-001
- **FS-059: Legacy Registration** The deprecated `allow` performs the same registration as `try_allow` and panics on invalid input.

### Validation Timing

- **FS-033: Registration Validation** `try_state` and `try_allow` reject invalid names during registration. Neither endpoint nor the transition is registered if either endpoint is invalid. Refines: INV-007
- **FS-034: Construction Validation** Validates requirements knowable about the completed definition on build. Refines: INV-007
- **FS-052: Registration Errors** An empty or whitespace-only name returns `StateError::EmptyState`. A name containing a non-whitespace character and leading or trailing Unicode whitespace returns `StateError::AmbiguousStateName` with the supplied name.

### Machine Construction

- **FS-035: Build Result** After successful registrations, `build` returns a `Machine` containing exactly the registered states and transitions, including for an empty definition.
- **FS-045** and **FS-046** also describe the builder's state and transition counts.
- **FS-019** describes the builder's check for an empty machine definition before construction.

## Transition

A transition represents a directed relationship from a source state to a target state.

### Construction

- **FS-036: Endpoints** A transition is defined by its source and target states.
- **FS-037: Immutable Endpoints** Once constructed, its source and target cannot change.

### Equality

- **FS-038: Transition Equality** Two transitions represent the same logical transition if and only if their logical sources and targets respectively match. Refines: INV-004

## State Name

A state name is the current symbolic representation of a logical state.

### Construction

- **FS-039: Name Boundaries** A state name must not begin or end with Unicode whitespace.
- **FS-040: Nonempty Name** A state name must contain at least one non-whitespace character.
- **FS-041: Text** State names may contain UTF-8 text.
- **FS-042: Identity Preservation** Valid names are preserved without normalization or trimming. Invalid names are rejected during registration.

### Identity

- **FS-043: Name Identity** In the current string API, two names denote the same logical state if and only if their UTF-8 contents are equal. Refines: INV-017
- **FS-044: Case Sensitivity** State names are case-sensitive. Refines: INV-005

## State Error

- **FS-057: Standard Error Integration** `StateError` implements `std::error::Error` and exposes matchable variants for the failures described by FS-051, FS-052, and FS-054. Refines: INV-008

## Component Relationships

| Relationship | Meaning |
| --- | --- |
| Builder to states and transitions | Registration can add states independently. Transition registration also establishes endpoint membership. |
| Machine to states and transitions | The definition contains both sets. The state set can include states outside the transition endpoints. |
| Transition to states | A directed pair exposes its logical source and target. |
| Instance to machine and state | The instance shares the immutable definition and maintains its own current member state. |
| Direct queries to transitions | Origins, outgoing targets, and transition membership describe direct pairs. Terminality and isolation additionally depend on membership in the state set. |

## Compatibility

Public API changes follow semantic versioning. Internal storage is not part of the Statekit domain contract.

Strengthening an invariant that causes previously valid input to be rejected is considered a behavioral compatibility change and must be intentional.

## Relationship Meanings

| Relationship | Meaning                                                     |
| ------------ | ----------------------------------------------------------- |
| Refines      | Makes a higher-level rule more precise                      |
| Realizes     | Allocates a semantic contract to an internal contract       |
| Establishes  | Creates a required invariant                                |
| Preserves    | Maintains an existing invariant                             |
| Exposes      | Makes an existing contract accessible through an interface. |
| Verifies     | Provides test evidence                                      |
| Evaluates    | Provides performance or memory evidence                     |

## Evidence

See the [Project Core](./project-core.md).

- [Unit Test Outline](./unit-test-outline.md)
- [Property Test Outline](./property-test-outline.md)

---
Last ID: FS-061
