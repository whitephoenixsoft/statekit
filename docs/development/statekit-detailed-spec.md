---
project: statekit
category: specification
category-level: detailed
status: draft
version: 0.5
review-status: needs-review
---
# Statekit Detailed Specification

## Purpose

To describe internal domain responsibilities, invariants, relationships, and representations.

## Guidelines 

Public types and interfaces represent logical concepts and consumer capabilities. They should not expose internal storage or ownership guarantees unless those guarantees are intentional parts of the public contract.

### Specification Identifiers

Identifiers are assigned to independently traceable
normative statements.

Normative statements may include:

- Responsibilities
- Invariants
- Guarantees
- Architectural relationships
- Constraints
- Representation decisions

Explanatory text, examples, and references to existing contracts do not require independent identifiers.

Identifiers remain stable regardless of changes to
document organization or statement classification.

A statement should have one authoritative definition. Other statements should reference, refine, realize, establish, or preserve that definition rather than duplicate it.

---
## Machine
### Purpose 
Shared Public immutable machine definition handle.
### Responsibilities 
- DS-001: Provides the public interface for a
  `StateName`-based machine definition.
- DS-002: Provides the entry point for creating
  a `MachineBuilder`.
- DS-003: Provides the entry point for creating
  a `MachineInstance`.
### Invariants 
- Preserves: [Foundation Specification - Machine](../statekit-specification.md#Machine)
### Guarantees
- The public interface does not provide mutable
  access to the machine definition.
- Confirms whether a transition exists in the machine definition.
- Validates whether a transition is allowed in the machine definition.
- Returns the number of unique transitions in the state machine.
- Returns the number of unique states used by the machine definition.
- Confirms whether the given state belongs to the machine definition.
- Confirms whether a state in the machine definition is terminal.
- Confirms whether the machine definition is empty.
- Confirms whether a state in the machine definition is isolated.
- Enumerates every transition with source and target states.
- Enumerates every registered states exactly once.
- Enumerates states that exist in outgoing transitions from a specified source.
- Enumerates every state that has outgoing transitions.
### Relationships
- Delegates machine operations to MachineInner.
### Representation
- Shared handle to `MachineInner`.

---
## MachineBuilder
### Purpose
Validate and build the machine definition.
### Responsibilities
- Public interface for fallible state construction
- Public interface for fallible transition construction
### Guarantees
- that both state and transition construction is atomic.
- that states are validated before construction.
- that transitions are validated before construction.
### Invariants 
- Preserves: [Foundation Specification - Machine Builder](../statekit-specification.md#Machine+Builder)
### Representation
- State Registry for the states
- Transitions for the transitions

---
## MachineInner
### Purpose
Shared Immutable machine definition storage and operations.

### Responsibilities
- return public projections of states as State Name
- return public projections of transitions State Name or Transition
### Relationships
-  `MachineBuilder` builds `MachineInner`.
### Representation
- State Registry
- Transitions

---
## Machine Instance


---
## State Registry
### Purpose
Maintain the identities of states belonging to a machine definition.
### Responsibilities
- Register valid states independently of transition creation.
- Resolve state names to internal identifiers
- Resolve internal identifiers to state names.
- Prevent duplicate logical state registration.
### Invariants
- Every registered state has exactly one internal identity.
- A state name resolves consistently throughout construction.
- Registering an existing state does not create another logical state.
- Internal identities remain valid for the lifetime of the constructed machine.
### Relationships
- `MachineBuilder` coordinates registration.
- `Transitions` references registered identities.
- `MachineInner` provides access to the validated state set.
### Representation
Vector of State Name.

---
## Transitions
Maintain a collection of the relationships between state identities in the machine definition.

### Responsibilities
- inserts a transition to the collection
- prevents duplicate logical transitions
- returns projections of the transitions

### Representation
HashSet of a Tuple of (usize, usize).

---
## State Name
The semantic identity of the state.

### Reponsibilities
- maintain invariants for the the state name identity

### Representation
String

---
## Transition

### Responsibilities 
- Expose a directed relationship between two states.
### Guarantees
- Exposes a source state.
- Exposes a target state.
- Equality is based on logical endpoints.
- Does not permit modification of the machine.
### Ownership decisions
- Does not require independent ownership.
- May borrow state identities from the machine.
### Non-guarantees
- Internal state IDs.
- Physical edge representation.
- Storage location.
### Representation 
- source: Reference of StateName 
- target: Reference of StateName 
