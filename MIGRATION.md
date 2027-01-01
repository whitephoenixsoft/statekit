# Statekit Migration Guide

This document describes breaking and behaviorally significant changes between Statekit releases and provides guidance for migrating existing code.

Code examples in historical migration sections describe the behavior and public API of the referenced versions and may not compile against the latest release.

The newest migration information appears first.

## 0.4 -> 0.5

Version 0.5 establishes Statekit as a more general-purpose state-machine data structure by allowing states to exist independently of transitions and removing previously imposed
structural restrictions.

Most existing validation and traversal code remains compatible. However, applications that rely on the previous structural restrictions or transition representation may require changes.

### Empty machine definitions are now permitted

In version 0.4, a machine was required to contain at least one transition.

Version 0.4:

```rust
let result = Machine::builder().build();

assert!(matches!(
    result,
    Err(StateError::NoTransitions)
));
```

Version 0.5:

```rust
let machine = Machine::builder().build()?;

assert!(machine.is_empty());
assert_eq!(machine.state_count(), 0);
assert_eq!(machine.transition_count(), 0);
```

`MachineBuilder::build()` retains its `Result<Machine, StateError>` return type.

Applications that require at least one transition must now enforce that requirement independently.

`StateError::NoTransitions` has been removed.

An empty machine cannot initialize a `MachineInstance` because it contains no valid initial state.

### Self-transitions are now permitted

Version 0.5 permits transitions whose source and target represent the same logical state.

Version 0.4:

```rust
let result = Machine::builder()
    .try_allow("running", "running");

assert!(matches!(
    result,
    Err(StateError::SelfTransition { .. })
));
```

Version 0.5:

```rust
let machine = Machine::builder()
    .try_allow("running", "running")?
    .build()?;

assert_eq!(machine.state_count(), 1);
assert_eq!(machine.transition_count(), 1);
assert!(machine.can_transition("running", "running"));

let mut instance = machine.instance("running")?;

instance.transition_to("running")?;
assert_eq!(instance.state(), "running");
```

A self-transition must be explicitly registered to be permitted. It is not automatically available for every state.

Applications that prohibit self-transitions must now enforce that restriction independently.

`StateError::SelfTransition` has been removed.

### States can exist independently of transitions

Version 0.5 introduces `MachineBuilder::try_state()` for registering
states without requiring a transition.

```rust
let machine = Machine::builder()
    .try_state("manual-review")?
    .build()?;

assert!(machine.contains_state("manual-review"));
assert_eq!(machine.state_count(), 1);
assert_eq!(machine.transition_count(), 0);
assert!(!machine.is_empty());
```

Adding transitions through `try_allow()` continues to register their endpoint states automatically.

Independently registered states follow the same state-name validation and uniqueness requirements as transition endpoints.

As a result:

- `states()` enumerates all registered states, including states  that are not part of a transition.
- `contains_state()` determines membership in the machine's  state set rather than membership among transition endpoints.
- `state_count()` includes independently registered states,  both during construction and after the machine is built.
- A `MachineInstance` may be initialized at a registered state  that has no transitions.

`sources()` continues to enumerate only states that have at least one outgoing transition.

### Unknown states are no longer considered terminal

Version 0.4 considered unknown states terminal because they had no configured outgoing transitions.

Version 0.5 requires a terminal state to belong to the machine definition and have no outgoing transitions.

Given a machine containing the transition `draft -> approved`:

Version 0.4:

```rust
assert!(machine.is_terminal("approved"));
assert!(machine.is_terminal("unknown"));
```

Version 0.5:

```rust
assert!(machine.is_terminal("approved"));
assert!(!machine.is_terminal("unknown"));
```

Applications should use `contains_state()` when they need to distinguish unknown states from registered states.

Applications that only need to determine whether a supplied name has no outgoing transitions can use:

```rust
let has_no_targets =
    machine.targets_from("unknown").next().is_none();
```

The behavior of `targets_from()` is unchanged.

### Isolated states can now be identified

Version 0.5 introduces `Machine::is_isolated()` and `MachineInstance::is_isolated()`.

An isolated state belongs to the machine definition but has neither incoming nor outgoing transitions.

```rust
let machine = Machine::builder()
    .try_allow("draft", "approved")?
    .try_state("manual-review")?
    .build()?;

assert!(!machine.is_isolated("draft"));
assert!(!machine.is_isolated("approved"));

assert!(machine.is_isolated("manual-review"));
assert!(machine.is_terminal("manual-review"));

assert!(!machine.is_isolated("unknown"));

let instance = machine.instance("manual-review")?;
assert!(instance.is_isolated());
assert!(instance.is_terminal());
```

Every isolated state is also terminal, but not every terminal state is isolated.

A state with a self-transition is neither terminal nor isolated.

### `Transition` now borrows its endpoint states

Version 0.5 changes `Transition` from an owned value to a borrowed representation of a directed transition.

Its type is now `Transition<'a>`.

Consequently, `Machine::transitions()` returns an iterator over `Transition<'_>` values instead of references to owned `Transition` values.

Version 0.4:

```rust
let transitions: Vec<&Transition> =
    machine.transitions().collect();
```

Version 0.5:

```rust
let transitions: Vec<Transition<'_>> =
    machine.transitions().collect();
```

Code that previously cloned transitions into an owned collection must migrate accordingly.

Version 0.4:

```rust
let transitions: Vec<Transition> =
    machine.transitions().cloned().collect();
```

Version 0.5:

```rust
let transitions: Vec<Transition<'_>> =
    machine.transitions().collect();
```

Cloning a `Transition<'_>` does not create an independently owned copy of its endpoint state names.

Applications that need to retain transition information independently of the machine definition can copy the names into owned values:

```rust
let transitions: Vec<(String, String)> = machine
    .transitions()
    .map(|transition| {
        (
            transition.source().to_owned(),
            transition.target().to_owned(),
        )
    })
    .collect();
```

Code using method references on the iterator may also require an adjustment.

Version 0.4:

```rust
let sources: Vec<_> = machine.transitions()
    .map(Transition::source)
    .collect();
```

Version 0.5:

```rust
let sources: Vec<_> = machine.transitions()
    .map(|transition| transition.source())
    .collect();
```

Ordinary transition inspection remains unchanged:

```rust
for transition in machine.transitions() {
    println!("{} -> {}",
        transition.source(),
        transition.target());
}
```

### Machine equality includes independent states

Two machines are equal when their logical state sets and directed transition sets are equal.

Machines that contain identical transitions but different independently registered states are not equal.

```rust
let first = Machine::builder()
    .try_allow("a", "b")?
    .build()?;

let second = Machine::builder()
    .try_allow("a", "b")?
    .try_state("c")?
    .build()?;

assert_ne!(first, second);
```

Registration order and internal identity assignment do not affect equality.

Machine instance equality continues to compare both the logical machine definition and the current logical state.

### Internal architectural changes

Version 0.5 separates state storage from transition storage.

Logical states are registered independently and assigned internal identities. Transitions reference those identities rather than owning their endpoint state names.

Machine instances also reference internal state identities rather than storing independently owned current-state names.

These changes support the structural independence of states and transitions and reduce duplication of stored state names.

Internal state identities and storage representations are not part of Statekit's public API.

### Migration summary

Applications migrating from version 0.4 should:

- Remove references to `StateError::NoTransitions` and  `StateError::SelfTransition`.
- Enforce minimum transition counts and self-transition restrictions independently when required.
- Review logic that relies on unknown states being terminal.
- Review assumptions that every state belongs to a transition.
- Update explicitly typed `Transition` collections and code that clones or retains transition values.

Existing uses of `try_allow()`, `build()`, transition validation, and ordinary stateful traversal generally require no changes.

State-name validation, machine immutability, logical transition uniqueness, and safe traversal failure remain unchanged.
## 0.3 -> 0.4

Version 0.4 adds stateful traversal through `MachineInstance`. The release is additive and requires no changes to existing 0.3 code.

### New `MachineInstance` for stateful traversal of `Machine`

Version 0.4 introduces `MachineInstance` to allow for traversal of `Machine` states.

```rust
let machine = Machine::builder()
    .try_allow("draft", "approved")?
    .try_allow("approved", "draft")?
    .build()?;
    
let mut instance = machine.instance("draft")?;
assert_eq!(instance.state(), "draft");

instance.transition_to("approved")?;
assert_eq!(instance.state(), "approved");
assert!(instance.can_transition_to("draft"));

instance.transition_to("draft")?;
assert_eq!(instance.state(), "draft");
assert!(instance.can_transition_to("approved"));
```

Two `MachineInstance` values are equal when their machine definitions and current states are equal.

```rust
let machine1 = Machine::builder()
    .try_allow("draft", "approved")?
    .build()?;
    
let machine2 = Machine::builder()
    .try_allow("draft", "approved")?
    .build()?;

// Equal definitions constructed independently
let instance1 = machine1.instance("draft")?;
let instance2 = machine2.instance("draft")?;

assert_eq!(instance1, instance2);

// Instances created from the same Machine are also equal
// when their current states are equal.
let instance3 = machine1.instance("draft")?;
assert_eq!(instance1, instance3);
```
#### `StateError::UnknownInitialState` for `MachineInstance` errors 

The initial state of a `MachineInstance` must already exist in `Machine`. If initialized with a non-existent state then it will return `StateError::UnknownInitialState`.

```rust
let machine = Machine::builder()
    .try_allow("draft", "approved")?
    .build()?;
    
let result = machine.instance("unknown");

if let Err(StateError::UnknownInitialState { state }) = result {
    println!("Failed to initialize with {}!", state);
}
```
### `Machine::is_terminal` for stateless terminality queries

Version 0.4 introduces `Machine::is_terminal(state)` to determine whether a state has no outgoing transitions.

```rust
let machine = Machine::builder()
    .try_allow("draft", "approved")?
    .build()?;
    
assert!(!machine.is_terminal("draft"));
assert!(machine.is_terminal("approved"));
    
let mut instance = machine.instance("draft")?;
assert!(!instance.is_terminal());

instance.transition_to("approved")?;
assert!(instance.is_terminal());
```

### Migration summary 

Version 0.4 is additive and requires no changes to existing v0.3 code. 

- An instance over the machine definition can be created.
- Whether a state is terminal can be determined.

## 0.2 -> 0.3

Version 0.3 introduces first-class transition inspection and simplifies transition-target queries.

### Transitions can be enumerated directly

Version 0.3 introduces the public `Transition` type and `Machine::transitions`, allowing callers to inspect the directed transitions in a machine directly.

```rust
for transition in machine.transitions() {
    println!("{} -> {}", transition.source(), transition.target());
}
```

A `Transition` exposes its source and target state names through `source()` and `target()`.

Transitions are immutable and are exposed through `Machine::transitions()`.
Machine definitions continue to be constructed through `MachineBuilder`.

### `Machine::targets_from` now returns an iterator directly

Version 0.3 changes `Machine::targets_from` to return an iterator directly rather than `Option<impl Iterator>`.

When the source has no outgoing transitions, the returned iterator is empty. This includes unknown states and states that appear only as transition targets.

Version 0.2:
```rust
if let Some(targets) = machine.targets_from("source") {
    for target in targets { 
        println!("{target}");
    }
}
```

```rust
if machine.targets_from("completed").is_none() {
    // ...
}
```

Version 0.3:
```rust
let targets = machine.targets_from("source");

for target in targets { 
    println!("{target}");
}
```

```rust
let mut targets = machine.targets_from("no_source");

if targets.next().is_none() {
    println!("no outgoing transitions");
}
```

```rust
let targets: Vec<_> = machine.targets_from("no_source").collect();

if targets.is_empty() {
    println!("no outgoing transitions");
}
```

### `StateError::AmbiguousStateName` contains a `state` field
 
`StateError::AmbiguousStateName` now preserves the invalid state name in a `state` field, allowing callers to report the exact value that contained leading or trailing Unicode whitespace.

Version 0.2:
```rust
match result {
    Err(StateError::AmbiguousStateName) => { println!("{err}"); }
    _ => {}
}
```

Version 0.3:
```rust
match result {
    Err(StateError::AmbiguousStateName { state }) => { println!("{state}"); }
    _ => {}
}
```

### `MachineBuilder` no longer implements `Default` or `PartialEq`

Version 0.3 removes the `Default` and `PartialEq` implementations from `MachineBuilder`.

Machine builders should be created through `Machine::builder()` rather than `MachineBuilder::default()`.

Version 0.2:

```rust
let builder = MachineBuilder::default();
```

Version 0.3:

```rust
let builder = Machine::builder();
```

`PartialEq` was also removed because equality between builders is not part of Statekit's public domain contract. Code that directly compares `MachineBuilder` values must be updated to verify the resulting machine or other observable behavior instead.

Both trait removals are breaking changes.

### Migration summary

Most 0.2 consumers need to update code that handles `Machine::targets_from` or exhaustively matches `StateError::AmbiguousStateName`.

- `Machine::targets_from` now returns an iterator directly. No outgoing
  transitions are represented by an empty iterator.
- `StateError::AmbiguousStateName` now contains the invalid state name.
- `MachineBuilder::default()` is no longer available; use `Machine::builder()`.
- `MachineBuilder` no longer implements `PartialEq`.
- `Machine::transitions()` can be used to inspect transitions directly.

## 0.1 -> 0.2

Version 0.2 strengthens Statekit's domain invariants and moves validation closer to the point where state names and transitions are created.

### `MachineBuilder::allow` is deprecated

`MachineBuilder::allow` has been deprecated in favor of `MachineBuilder::try_allow`.

Version 0.1:
```rust
let machine = Machine::builder()
    .allow("queued", "running")
    .allow("running", "completed")
    .build()?;
```

Version 0.2:
```rust
let machine = Machine::builder()
    .try_allow("queued", "running")?
    .try_allow("running", "completed")?
    .build()?;
```

`try_allow` validates the transition immediately and returns `Result<MachineBuilder, StateError>`.

The deprecated `allow` method remains available for compatibility but panics when given an invalid transition. New code should use `try_allow`.

> **Important:** Although `allow` remains available for source compatibility, its error behavior has changed. In 0.1, invalid transitions were generally rejected by `build()`. In 0.2, invalid input passed to `allow` causes an immediate panic. Code that handles invalid or externally supplied state names should migrate to `try_allow`.

### Validation now occurs when transitions are added

In 0.1, invalid transition definitions could be stored temporarily in `MachineBuilder` and were rejected by `build()`.

In 0.2, `try_allow` validates state names and transition-level invariants before storing the transition.

As a result, errors such as invalid state names and self-transitions are returned by `try_allow` rather than being deferred until `build`.

`build()` is responsible for machine-level validation, including requiring at least one transition.

### State-name validation is stricter

Version 0.2 introduces stronger state-name invariants. This is a behavioral compatibility change: state names accepted by 0.1 may be rejected by 0.2.

A state name:

- must contain at least one non-whitespace character;
- must not begin with Unicode whitespace;
- must not end with Unicode whitespace;
- remains case-sensitive;
- may contain whitespace internally;
- supports UTF-8.

For example:

```
"running"          valid
"In Progress"      valid
" running"         invalid
"running "         invalid
"   "              invalid
```

Applications that previously used state names containing leading or trailing whitespace must correct those values before upgrading.

Statekit rejects invalid names rather than silently trimming or normalizing them.

### `StateError::AmbiguousStateName` is added

State names containing leading or trailing whitespace now produce:

```
StateError::AmbiguousStateName
```

Consumers that exhaustively match `StateError` variants may need to handle this additional variant.

### Self-transitions fail earlier

Self-transitions remain invalid:

```
running -> running
```

When using `try_allow`, the error is now returned when the transition is added rather than when the machine is built:

```rust
let result = Machine::builder()
    .try_allow("running", "running");

assert_eq!(
    result,
    Err(StateError::SelfTransition {
        state: "running".to_owned(),
    })
);
```

Cycles between distinct states remain valid:

```
queued  -> running
running -> queued
```

### `Machine::targets` is deprecated in favor of `Machine::targets_from`

`Machine::targets` remains available in 0.2 for compatibility, but is deprecated. Existing code continues to compile with a deprecation warning.

New code should use `targets_from`.

Version 0.1:

```rust
machine.targets("running");
```

Version 0.2:

```rust
machine.targets_from("running");
```

`targets_from` returns the states directly reachable from the specified source state.

### Source states can be enumerated

Version 0.2 adds a source-state iterator:

```rust
for source in machine.sources() {
    if let Some(targets) = machine.targets_from(source) {
        for target in targets {
            println!("{source} -> {target}");
        }
    }
}
```

`sources()` returns states that have at least one outgoing transition. States that appear only as transition targets are not included. The iteration order is unspecified.

This complements `targets_from` and allows callers to inspect the transition graph without exposing Statekit's internal storage representation.

### Unique states can be enumerated

Version 0.2 adds an iterator over all unique states in the machine:

```rust
for state in machine.states() {
    println!("{state}");
}
```

`states()` returns every unique state that appears as either the source or target of a transition. Each state is returned once, and iteration order is unspecified.

Because a valid machine contains at least one transition and self-transitions are prohibited, a machine contains at least two unique states.

### Internal architectural changes

The following changes are important to Statekit's architecture but do not themselves form part of the public storage contract.

#### State names are represented internally by `StateName`

In version 0.2, Machine definitions store validated domain values rather than raw strings.

Conceptually:

```rust
HashMap<StateName, HashSet<StateName>>
```

This ensures that invalid state names cannot exist inside a successfully constructed builder or machine.

The internal storage representation is not part of Statekit's public API and may change in future releases.

#### Validation responsibilities are separated

Version 0.2 establishes clearer invariant boundaries:

- `StateName` guarantees a valid state name.
- `MachineBuilder::try_allow` guarantees a valid transition relationship.
- `MachineBuilder::build` guarantees that a machine contains at least one transition.
- `Machine` represents an immutable, valid machine definition.

This separation is intended to keep invalid domain states from propagating through the library.

### Migration summary

Most 0.1 consumers should migrate builder calls from:

```rust
.allow(from, to)
```

to:

```rust
.try_allow(from, to)?
```

and transition-target queries from:

```rust
.targets(from)
```

to:

```rust
.targets_from(from)
```

Applications should also verify that persisted or externally supplied state names do not contain leading or trailing whitespace.

Consumers that exhaustively match `StateError` should add handling for `StateError::AmbiguousStateName`.
