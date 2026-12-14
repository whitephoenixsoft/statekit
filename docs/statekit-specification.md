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

This specification defines the Statekit domain model and the behavioral contracts between its components. It describes the semantics that implementations of Statekit must preserve while remaining subordinate to the durable intent and invariants defined by the Project Core.

## Structural Model

A machine definition consists of a set of logical
states and a set of directed transitions.

$M = (S, E)$

Where:
- $S$ is a finite set of logical states.
- $E$ is a set of directed relationships.
- $E \subseteq S x S$.

### State Membership

**FS-001: Independent State Membership**

A state may belong to a machine definition without
participating in a transition.

Refines: INV-015

**FS-002: State Uniqueness**

Registering an existing logical state does not
introduce an additional state into the definition.

Refines: INV-017

### Transition Membership

**FS-003: Endpoint Membership**

Every transition endpoint belongs to the machine's
state set.

Refines: INV-015

**FS-004: Implicit State Registration**

Adding a transition registers its endpoints when
they do not already belong to the machine.

Refines: INV-015

**FS-005: Transition Uniqueness**

Adding an existing logical transition does not
introduce an additional transition.

Refines: INV-004

### Valid Structures

**FS-006: Empty Definition**

A machine may contain no states and no transitions.

**FS-007: Self Relationships**

A state may have a transition to itself. This type of transition is referred to as a self transition.

**FS-008: Cycles**

Cycles may exist between states through transitions.

**FS-009: Terminal States**

A machine may contain terminal states, which are states without any outgoing transitions. An unknown state is not terminal. A self transition is also not terminal.

Refines: INV-018

**FS-010: Isolated States**

A machine may contain isolated states, which are states without any incoming or outgoing transitions. An unknown state is not isolated.  A self transition is also not isolated.

Refines: INV-016

## Machine

Machine is an immutable value-like definition of the allowed states and transitions. 
### Construction
- FS-011: Contains only validated state names and transitions.
- FS-012: Once constructed, its definition cannot change. Refines: INV-001
### Queries
- FS-013: Determines whether an edge exists between two states.
- FS-014: Determines whether a state exists.
- FS-015: Exposes states, sources, transitions, and outgoing targets.
- FS-016:  Querying the transitions from a state with no outgoing transitions produces an empty result. This includes states that appear only as transition targets and unknown states.
- FS-017: Determines whether a state is terminal. Refines: INV-018; Preserves: FS-009.
- FS-018: Determines whether a state is isolated; such a state has neither incoming or outgoing transitions. Refines: INV-016; Preserves: FS-010
- FS-019: Determines whether the machine definition has no states and no transitions.
### Identity and Equality
- FS-020: State names are matched exactly. Refines: INV-005
- FS-021: Query input is not normalized or trimmed. 
- FS-022: A machine definition is equal if and only if both the logical states and transitions are equal. That explicitly excludes insertion order and internal identity assignment from equality. Refines: INV-013

## Machine Instance

Represents mutable traversal state over an immutable Machine definition.
### Construction
- FS-023: The initial state of the instance must already exist in the machine definition.
### Current State
- FS-024: The current state is always a state in the machine definition.
### Traversal
- FS-025: The instance can transition from its current state only to a target allowed by the machine definition. Refines: INV-010
- FS-026: A failed transition attempt has no observable effect on the instance. Refines: INV-011
- FS-027: An instance is terminal when its current state has no outgoing transitions.
- FS-028: An instance is isolated when its current state has no incoming or outgoing transitions.
### Independence
- FS-029: Two instances referencing the same machine definition do not change each other's traversal state. Refines: INV-012
### Equality 
- FS-030: Two instances are equal when their machine definitions are equal and their current states are equal. Refines: INV-014

## Machine Builder

Validates and builds the state-machine.
### State and Transition Membership 
- FS-031: Adds transitions between source and target states to the machine definition.
- FS-032: Adds states to the machine definition independent of a transition.
### Validation Timing
- FS-033: Validates requirements knowable about a proposed transition when the transition is added. Refines: INV-007
- FS-034: Validates requirements knowable about the completed definition on build. Refines: INV-007
### Machine Construction
- FS-035: A successful build produces a `Machine`.

## Transition

Represents a directed transition from a source state to a target state.
### Construction 
- FS-036: A transition is defined by its source and target states.
- FS-037: Once constructed, its source and target cannot change.
### Equality 
- FS-038: Two transitions with the same source and target represent the same logical transition. Refines: INV-004

## State Name

Represents the symbolic identity of a state.
### Construction
- FS-039: A state name must not begin or end with Unicode whitespace.
- FS-040: A state name must contain at least one non-whitespace character.
- FS-041: State names may contain UTF-8 text.
- FS-042: State names are not normalized or trimmed during construction.
### Identity
- FS-043: Two states with the same state name represent the same logical state. Refines: INV-017
- FS-044: State names are case-sensitive. Refines: INV-005

## Component Relationships

```
[Machine] -- Contains --> [Transition] -- Has Source --> [State Name]

                                       -- Has Target --> [State Name]
                                                  -- Contains --> [State Name]
          -- Creates --> [Machine Instance]
```

```
MachineBuilder
      │
      │ builds
      ▼
   Machine -----------------
      │                    |
      │   defines allowed  |
      ▼                    ▼
 Transition              State
   │       │
 source   target
   │       │
   ▼       ▼
 State   State

Machine
   │
   │ creates / defines traversal for
   ▼
MachineInstance
```

## Compatibility

Public API changes follow semantic versioning.
Internal storage is not part of the Statekit domain contract.

Strengthening an invariant that causes previously valid input to be rejected is considered a behavioral compatibility change and must be intentional.

## Relationship Meanings

| Relationship | Meaning                                               |
| ------------ | ----------------------------------------------------- |
| Refines      | Makes higher level rule more precise                  |
| Realizes     | Allocates a semantic contract to an internal contract |
| Establishes  | Creates a required invariant                          |
| Preserves    | Maintains an existing invariant                       |
| Verifies     | Provides test evidence                                |
| Evaluates    | Provides performance or memory evidence               |

## Evidence

See [Project Core](./project-core.md).

Related testing documentation:

- [Unit Test Outline](./unit-test-outline.md)
- [Property Test Outline](./property-test-outline.md)