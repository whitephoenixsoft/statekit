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

A state may have a transition to itself.

**FS-008: Cycles**

Cycles may exist between states through transitions.

## Machine

Machine is an immutable value-like definition of the allowed states and transitions. 
### Construction
- FS-009: Contains only validated state names and transitions.
- FS-010: Once constructed, its definition cannot change.
### Queries
- FS-011: Determines whether an edge exists between two states.
- Determines whether a state exists.
- FS-012: Exposes states, sources, transitions, and outgoing targets.
- FS-013:  Querying the transitions from a state with no outgoing transitions produces an empty result. This includes states that appear only as transition targets and names that do not occur in the machine.
- FS-014: Determines whether a state is terminal.
- FA-015: Determines whether a state isolated; such a state has neither incoming or outgoing transitions.
- FS-016: Determines whether the machine definition is empty.
### Identity and Equality
- FS-017: State names are matched exactly.
- FS-018: Query input is not normalized or trimmed. 
- FS-019: Machine equality is based on the logical states and transitions of the machine definition, independent of shared allocation identity.

## Machine Instance

Represents mutable traversal state over an immutable Machine definition.
### Construction
- FS-020: The initial state of the instance must already exist in the machine definition.
### Current State
- FS-021: The current state is always a state in the machine definition.
### Traversal
- FS-022: The instance can transition from its current state only to a target allowed by the machine definition.
- FA-023: A failed transition attempt has no observable effect on the instance.
- FA-024: An instance is terminal when its current state has no outgoing transitions.
- FS-025: A terminal instance cannot successfully transition.
- An isolated instance cannot successfully transition.
### Independence
- FS-026: Two instances referencing the same machine definition do not change each other's traversal state.
### Equality 
- FS-027: Two instances are equal when their machine definitions are equal and their current states are equal.

## Machine Builder

Validates and builds the state-machine.
### State and Transition Membership 
- FS-028: Adds transitions between source and target states to the machine definition.
- Adds states to the machine definition.
### Validation Timing
- FS-029: Validates requirements knowable about a proposed transition when the transition is added.
- FS-030: Validates requirements knowable about the completed definition on build.
### Machine Construction
- FS-031: A successful build produces a `Machine`.

## Transition

Represents a directed transition from a source state to a target state.
### Construction 
- FS-032: A transition is defined by its source and target states.
- FS-033: Once constructed, its source and target cannot change.
### Equality 
- FA-034: Two transitions with the same source and target represent the same logical transition.

## State Name

Represents the symbolic identity of a state.
### Construction
- FS-035: A state name must not begin or end with Unicode whitespace.
- FA-036: A state name must contain at least one non-whitespace character.
- FS-037: State names may contain UTF-8 text.
- FS-038: State names are not normalized or trimmed during construction.
### Identity
- FS-039: Two states with the same state name represent the same logical state.
- FS-040: State names are case-sensitive.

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