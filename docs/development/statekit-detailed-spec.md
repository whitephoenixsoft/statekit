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

Allocate the [Foundation Specification](../statekit-specification.md) contracts to components and describe current representation decisions separately. The [Project Core](../project-core.md) governs durable intent.

## Guidelines

Public types and interfaces represent logical concepts and consumer capabilities. They should not expose internal storage or ownership guarantees unless those guarantees are intentional parts of the public contract.

### Specification Identifiers

Identifiers are assigned to independently traceable normative statements.

Normative statements may include responsibilities, invariants, guarantees, architectural relationships, constraints, and representation decisions. Explanatory text, examples, and references to existing contracts do not require independent identifiers.

Identifiers remain stable regardless of document organization or statement classification. A statement has one authoritative definition. Other statements reference, refine, realize, establish, or preserve that definition.

### Contract Ownership and Propagation

An invariant is assigned to the component responsible for establishing or maintaining it. Components may rely on guarantees provided by other components. Delegating components reference inherited contracts rather than duplicate their definitions. Public guarantees describe observable behavior regardless of which internal components fulfill them.

The relationship meanings in the Foundation Specification apply here. Representation decisions describe the current implementation and may change while the semantic contracts remain satisfied.

---
## `Machine`

### Purpose

Provide public access to an immutable machine definition.

### Responsibilities

- **DS-001:** Provide the public interface for a machine whose logical identities are validated state names.
- **DS-002:** Provide the entry point for creating a `MachineBuilder`.
- **DS-003:** Provide the entry point for creating a `MachineInstance`.

### Inherited Contracts

- Preserves: FS-011 and FS-012, machine construction and immutability.
- Exposes: FS-013 through FS-022 and FS-045 through FS-051, FS-058, structural and identity queries.
- Exposes: FS-023, FS-054 and FS-055, instance creation and shared definition access.

### Guarantees

- **DS-004:** The public interface does not provide mutable access to the machine definition. Preserves: FS-012
- **DS-006:** Expose the inner definition's state membership result under FS-014.
- **DS-021:** Successful transition validation requires both endpoints to belong to the definition. Preserves: FS-003
- **DS-007:** Expose the inner definition's distinct state count and enumeration under FS-045 and FS-047.
- **DS-008:** Expose the inner definition's distinct transition count and enumeration under FS-046 and FS-048.

### Relationships

- Delegates structural queries and equality to `MachineInner`.
- Exposes the transition validation contract defined by DS-005.
- Constructs `MachineInstance` with access to the same definition.

### Representation

- **DS-009:** Holds a shared `Arc` handle to `MachineInner`.

---
## `MachineBuilder`

### Purpose

Validate registrations and construct the immutable definition.

### Responsibilities

- **DS-010:** Provide the public interface for fallible state registration. Realizes: FS-032
- **DS-011:** Provide the public interface for fallible transition registration. Realizes: FS-031
- **DS-012:** Construct the validated immutable machine definition. Realizes: FS-035

### Inherited Contracts

- Preserves: FS-031 through FS-035, FS-052 and FS-059, registration and construction behavior.
- Exposes: FS-045 and FS-046, counts of the distinct registrations so far.

### Guarantees

- **DS-013:** State registration either succeeds completely or introduces no changes to the definition under construction.
- **DS-014:** Transition registration either succeeds completely, including required endpoint registration, or introduces no changes to the definition under construction.
- **DS-015:** Validate a state identity before registering it. Realizes: FS-033
- **DS-016:** Validate both transition endpoints before registering either endpoint or the transition. Realizes: FS-033
- **DS-017:** Report registration failures through the registration operation. Realizes: FS-033
- **DS-018:** Report construction failures, when applicable, through the build operation. Realizes: FS-034
- **DS-031:** Coordinate registration so both endpoints are registered before their directed relationship is recorded. Establishes: FS-003

### Relationships

- Delegates name validation to `StateName`, state registration to `StateRegistry`, and directed-pair insertion to `Transitions`.
- Constructs `MachineInner` from the coordinated components and exposes the resulting `Machine`.
- **DS-060:** Registration methods consume the builder. A failed call returns an error and does not return a reusable builder.

### Representation

- **DS-019:** Uses `StateRegistry` to maintain registered state identities.
- **DS-020:** Uses `Transitions` to maintain registered directed relationships.

---
## `MachineInner`

### Purpose

Coordinate the completed definition and provide authoritative structural operations to the public interfaces.

### Responsibilities

- **DS-022:** Coordinate state identity resolution and structural transition queries.
- **DS-023:** Provide resolved projections of states and transitions.
- **DS-024:** Provide the structural query behavior used by `Machine` and `MachineInstance`. Realizes: FS-013 through FS-019, FS-045 through FS-051

### Invariants

- **DS-025:** Every transition endpoint references a registered state identity. Preserves: FS-003
- **DS-026:** The logical machine definition remains unchanged after construction. Preserves: FS-012

### Guarantees

- **DS-005:** Transition validation succeeds if and only if the specified directed transition belongs to the definition and reports the failure described by FS-051. Realizes: FS-051
- **DS-027:** State projections preserve the logical identity of the registered states they represent. Preserves: FS-047
- **DS-028:** Transition projections preserve the source and target identities of the directed relationships they represent. Preserves: FS-048
- **DS-032:** Compare definitions by their logical states and directed transitions, independently of local identity assignment. Realizes: FS-022

### Relationships

- `MachineBuilder` supplies coordinated components. Construction relies on the builder's DS-031 and the registry's DS-041 to maintain DS-025. The current constructor does not revalidate the pair collection.
- Resolves transition endpoints through `StateRegistry` and delegates direct pair operations to `Transitions`.
- Classification uses state membership together with the relevant incoming or outgoing relationships. Absence from a transition collection alone does not establish membership.

### Representation

- **DS-029:** Uses `StateRegistry` for identity resolution.
- **DS-030:** Uses `Transitions` for directed relationship storage and queries.

---
## `MachineInstance`

### Purpose

Maintain an independently mutable traversal position over a shared immutable definition.

### Responsibilities

- **DS-033:** Initialize and maintain a current member state. Realizes: FS-023, FS-024, FS-054
- **DS-034:** Validate a requested transition relative to the current state. Realizes: FS-025, FS-056

### Guarantees

- **DS-035:** On successful traversal, the current state becomes the requested target. Realizes: FS-053; Preserves: FS-024
- **DS-036:** Failed traversal leaves the instance unchanged. Preserves: FS-026
- **DS-037:** Traversal changes only the receiving instance's position. Preserves: FS-029
- **DS-038:** Expose the same logical machine definition through `machine()` independently of position and retain access for the instance lifetime. Realizes: FS-055, FS-060
- **DS-039:** Compare instances by logical machine equality and current logical state equality. Realizes: FS-030

### Relationships

- `Machine` creates instances over the shared definition.
- Delegates transition validation and terminality and isolation queries to `MachineInner` relative to the current state. The classifications follow FS-027 and FS-028.
- The successful DS-034 check establishes that the target can be resolved before the position is updated.

### Representation

- **DS-059:** Holds a shared `Arc<MachineInner>` and a local current-state identifier.

---
## `StateRegistry`

### Purpose

Maintain the logical states and resolve their identities for the definition.

### Responsibilities

- **DS-040:** Register each distinct logical state once and return the existing identity on repeated registration. Realizes: FS-002
- **DS-041:** Resolve registered names to identities and registered identities back to the corresponding states. Unrecognized names or identities have no result.
- **DS-042:** Each registered logical state has exactly one internal identity. Its assigned identity remains valid and unchanged from registration throughout the lifetime of the constructed definition. Distinct logical states have distinct internal identities.
- **DS-043:** Count and enumerate the distinct registered states, including states without transitions. Realizes: FS-045, FS-047
- **DS-044:** Compare registries by their logical states independently of registration order or identity assignment. Realizes: FS-022 for the state-set comparison

### Relationships

- Accepts validated `StateName` values from `MachineBuilder`.
- Supplies identities for `Transitions`. The registry alone does not establish that every stored transition endpoint is registered.
- Supplies resolved states to `MachineInner`. Identities are local to their registry.

### Representation

- **DS-055:** The current registry stores `StateName` values in a vector and uses their positions as internal identifiers.

---
## `Transitions`

### Purpose

Maintain the directed relationships between resolved state identities.

### Responsibilities

- **DS-045:** Insert a directed pair once, with repeated insertion having no additional effect. Realizes: FS-005
- **DS-046:** Report membership of the ordered pair, distinguishing its reverse. Realizes: FS-013 after identity resolution by `MachineInner`
- **DS-047:** Count and enumerate the distinct stored pairs. Realizes: FS-046, FS-048
- **DS-048:** Enumerate each target directly associated with the supplied source identity. Realizes: FS-050
- **DS-049:** Enumerate each distinct source identity that occurs in a stored pair. Realizes: FS-049

### Relationships

- Operates on identities supplied by the coordinator. It does not validate names or establish endpoint membership on its own. DS-031 and DS-025 cover that coordination.
- Pair equality within one registry uses its resolved identities. Cross-definition equality requires logical resolution through the corresponding registries, as in DS-032.

### Representation

- **DS-056:** The current collection uses a `HashSet<(usize, usize)>`.

---
## `StateName`

### Purpose

Represent the validated symbolic identity used by the current string-based API.

### Responsibilities

- **DS-050:** Validate a supplied name before constructing a `StateName`. Realizes: FS-039, FS-040, FS-052
- **DS-051:** Preserve and compare the exact supplied name without normalization. Realizes: FS-020, FS-042 through FS-044

### Representation

- **DS-057:** The current implementation owns a `String`.

---
## `Transition`

### Purpose

Expose the logical endpoints of a directed relationship.

### Guarantees

- **DS-052:** Expose the source and target identities of the represented relationship without permitting endpoint modification. Realizes: FS-036, FS-037
- **DS-053:** Compare transitions by their logical source and target. Realizes: FS-038

### Non-guarantees

**DS-061:** A transition does not expose internal identities or promise independent ownership of its endpoints.

### Representation

- **DS-058:** The current public view borrows two `StateName` values.

---
## `StateError`

### Purpose

Expose matchable failures from registration, transition validation, and instance initialization.

### Guarantees

- **DS-054:** Implement the standard Rust error interface and expose the failure variants specified by FS-051, FS-052 and FS-054. Realizes: FS-057

---
Last ID: DS-061
