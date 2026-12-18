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

### Contract Ownership and Propagation

An invariant should be assigned to the component
responsible for establishing or maintaining it.

Components may rely on guarantees provided by other components.

Delegating components should reference inherited contracts rather than duplicate their definitions.

A component introduces additional guarantees when it transforms, combines, caches, or otherwise changes the behavior of an underlying contract.

Public guarantees describe observable behavior
regardless of which internal components are responsible for fulfilling them.

---
## `Machine`
### Purpose 
Public handle providing shared access to an immutable machine definition.
### Responsibilities 
- DS-001: Provides the public interface for a
  `StateName`-based machine definition.
- DS-002: Provides the entry point for creating
  a `MachineBuilder`.
- DS-003: Provides the entry point for creating
  a `MachineInstance`.
### Invariants 
See [Foundation Specification - Machine](../statekit-specification.md#Machine) for details.

- Preserves: FS-011 and FS-012 - Machine Construction
- Preserves: FS-013 to FA-019 - Machine Queries 
- Preserves: FS-020 to FS-022 - Machine Identity and Equality
### Guarantees
- DS-004: The public interface does not provide mutable access to the machine definition. Preserves: FS-012
- DS-006: State membership queries confirm membership if and only if the specified logical state belongs to the machine definition. Realizes: FS-014
- DS-021: Successful transition validation requires both endpoints to belong to the machine definition. Preserves: FS-003
- DS-007: State enumeration and counting operate on distinct logical states, regardless of how many times each state was registered. Realizes: FS-002
- DS-008: Transition enumeration and counting operate on distinct logical transitions, regardless of how many times each transition was registered. Realizes: FS-005
- Exposes the transition validation guarantee  defined by DS-005.
### Relationships
- Delegates structural machine queries
  to `MachineInner`.
- Constructs `MachineInstance` using `MachineInner`.
### Representation
- DS-009: Shared handle to `MachineInner`.

---
## `MachineBuilder`
### Purpose
Validate and build the machine definition.
### Responsibilities
- DS-010: Provides the public interface for fallible state registration. 
- DS-011: Provides the public interface for fallible transition registration.
- DS-012: Constructs a validated immutable
  machine definition. Realizes:  FS-035
### Invariants 
See [Foundation Specification - Machine Builder](../statekit-specification.md#Machine-Builder) for details.
- Preserves: FS-031 to FS-035
### Guarantees
- DS-013: State registration either succeeds completely or introduces no changes to the machine definition under construction.
- DS-014: Transition registration either succeeds completely, including any required endpoint registration, or introduces no changes to the machine definition under construction.
- DS-015: State identities are validated before registration.
- DS-016: Both transition endpoints are validated before the transition or its implicit states are registered. Realizes: FS-033
- DS-017: Registration failures are reported by
  the registration operation rather than deferred
  until machine construction.
- DS-018: Machine construction failures are
  reported by the build operation rather than
  deferred until machine inspection or traversal. Realizes: FS-034
### Relationships
- Delegates state validation to `StateName`.
- Delegates state counting to `StateRegistry`.
- Delegates transition counting to `Transitions`.
- Delegates state registration to `StateRegistry`. 
- Delegates transition registration to `Transitions`.
- Coordinates state and transition registration.
- Constructs `MachineInner` from the validated
  state registry and transition collection.
### Representation
- DS-019: Uses `StateRegistry` to maintain
  registered state identities.
- DS-020: Uses `Transitions` to maintain
  registered directed relationships.

---
## `MachineInner`
### Purpose
Maintain the immutable machine definition and
provide representation-independent structural
operations.
### Responsibilities
- DS-022: Coordinate state identity resolution and structural transition queries.
- DS-023: Provide resolved projections of states and transitions.
- DS-024: Provide authoritative structural query behavior for `Machine` and `MachineInstance`.
### Invariants
- DS-025: Every transition endpoint references a registered state identity. Preserves: FS-003
- DS-026: The logical machine definition remains unchanged after construction. Preserves: FS-012
### Guarantees
- DS-005: Transition validation succeeds if and only if the specified directed transition belongs to the machine definition.  Refines: FS-013
- DS-027: State projections preserve the logical identity  of the registered states they represent.
- DS-028: Transition projections preserve the source and target identities of the directed relationships they represent.
### Relationships
- `MachineBuilder` constructs `MachineInner`.
### Representation
- DS-029: `StateRegistry` for identity resolution.
- DS-030: `Transitions` for directed relationship storage and queries.

---
## `MachineInstance`

### Purpose
Preserves traversal validity and queries based relative to saved source position.
### Responsibilities 
- Expose machine definition queries from a fixed source state.
- Provide a way to traverse the machine definition.
### Invariants 
- The initial state must be an existing state in the machine definition.
- A transition is valid if and only if that transition exists in the machine definition.
- A transition is only posible from the state saved in the machine instance.
### Guarantees
- The machine instance position is an existing state in the machine definition.
### Relationships
- `Machine` constructs `MachineInstance`.
- Constructs `Machine` using `MachineInner`.
- Delegates machine queries to `MachineInner` with the source being the current state.


---
## `StateRegistry`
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
- Distinct logical states have distinct internal
  identities.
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

---
Last ID: DS-030
