
Cycles may exist between states through transitions.


A machine may contain terminal states, which are states without any outgoing transitions.

**FS-010: Isolated States**

A machine may contain isolated states, which are states without any incoming or outgoing transitions.

## Machine

Machine is an immutable value-like definition of the allowed states and transitions. 
### Construction
- FS-009: Contains only validated state names and transitions.
- FS-011: Contains only validated state names and transitions.
- FS-012: Once constructed, its definition cannot change.
### Queries
- FS-011: Determines whether an edge exists between two states.
- FS-013: Determines whether an edge exists between two states.
- FS-014: Determines whether a state exists.
- FS-015: Exposes states, sources, transitions, and outgoing targets.
- FS-016:  Querying the transitions from a state with no outgoing transitions produces an empty result. This includes states that appear only as transition targets and names that do not occur in the machine.
- FS-017: Determines whether a state is terminal.
- FS-018: Determines whether a state isolated; such a state has neither incoming or outgoing transitions.
- FS-019: Determines whether the machine definition has no states and no transitions.
### Identity and Equality
- FS-017: State names are matched exactly.
- FS-020: State names are matched exactly.
- FS-021: Query input is not normalized or trimmed. 
- FS-022: Machine equality is based on the logical states and transitions of the machine definition, independent of shared allocation identity.

## Machine Instance

Represents mutable traversal state over an immutable Machine definition.
### Construction
- FS-020: The initial state of the instance must already exist in the machine definition.
- FS-023: The initial state of the instance must already exist in the machine definition.
### Current State
- FS-021: The current state is always a state in the machine definition.
- FS-024: The current state is always a state in the machine definition.
### Traversal
- FS-022: The instance can transition from its current state only to a target allowed by the machine definition.
- FS-025: The instance can transition from its current state only to a target allowed by the machine definition.
- FS-026: A failed transition attempt has no observable effect on the instance.
- FS-027: An instance is terminal when its current state has no outgoing transitions.
- FS-028: An instance is isolated when its current state has no incoming or outgoing transitions.
### Independence
- FS-026: Two instances referencing the same machine definition do not change each other's traversal state.
- FS-029: Two instances referencing the same machine definition do not change each other's traversal state.
### Equality 
- FS-027: Two instances are equal when their machine definitions are equal and their current states are equal.
- FS-030: Two instances are equal when their machine definitions are equal and their current states are equal.

## Machine Builder

Validates and builds the state-machine.
### State and Transition Membership 
- FS-028: Adds transitions between source and target states to the machine definition.
- FS-031: Adds transitions between source and target states to the machine definition.
- FS-032: Adds states to the machine definition independent of a transition.
### Validation Timing
- FS-029: Validates requirements knowable about a proposed transition when the transition is added.
- FS-033: Validates requirements knowable about a proposed transition when the transition is added.
- FS-034: Validates requirements knowable about the completed definition on build.
### Machine Construction
- FS-031: A successful build produces a `Machine`.
- FS-035: A successful build produces a `Machine`.

## Transition

Represents a directed transition from a source state to a target state.
### Construction 
- FS-032: A transition is defined by its source and target states.
- FS-036: A transition is defined by its source and target states.
- FS-037: Once constructed, its source and target cannot change.
### Equality 
- FA-034: Two transitions with the same source and target represent the same logical transition.
- FS-038: Two transitions with the same source and target represent the same logical transition.

## State Name

Represents the symbolic identity of a state.
### Construction
- FS-035: A state name must not begin or end with Unicode whitespace.
- FS-039: A state name must not begin or end with Unicode whitespace.
- FS-040: A state name must contain at least one non-whitespace character.
- FS-041: State names may contain UTF-8 text.
- FS-042: State names are not normalized or trimmed during construction.
### Identity
- FS-039: Two states with the same state name represent the same logical state.
- FS-043: Two states with the same state name represent the same logical state.
- FS-044: State names are case-sensitive.

## Component Relationships

