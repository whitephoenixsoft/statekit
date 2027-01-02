# Statekit

A lightweight, immutable state-machine data structure for validation, inspection, and traversal.

Statekit separates the definition of permitted state relationships from the application logic that consumes them.

A machine definition consists of a set of logical states and a set of permitted directed transitions. Definitions can be constructed programmatically or from data supplied at runtime.

## Why use Statekit?

A state machine's structure can be useful independently of the code that executes it. Statekit provides a reusable, validated definition without requiring applications to encode their transition relationships directly into application logic.

Statekit supports three primary capabilities:

- **Validation:** Determine whether a directed transition is permitted.
- **Inspection:** Query states, transitions, and structural properties.
- **Traversal:** Maintain independent traversal state over a shared, immutable machine definition.

Applications can use any of these capabilities without adopting a particular execution model or framework. A machine remains useful even when no instance is created.

Statekit is designed to remain small, provide a simple public API, and keep its internal representation independent of its structural and behavioral contracts.

## Use Cases

### Transition validation

- Validate proposed changes to the lifecycle of an order, ticket, document, or other entity.
- Validate transitions defined by business processes, database records, configuration files, or plugins.
- Check the structural validity of state sequences recorded in application logs.
- Validate transitions between states in a communication protocol while the host handles protocol events and data.

### Structural inspection

- Inspect configuration-driven state machines before using them.
- Identify terminal and isolated states in a model.
- Generate state-machine diagrams or expose structurally permitted next states in a user interface.
- Compare machine definitions to detect logical changes in a model or configuration.

### Controlled traversal

- Track the lifecycle of game entities, devices, or other application objects.
- Maintain independent traversal state for multiple jobs or sessions using the same machine definition.
- Simulate sequences of state transitions or use a machine definition as a structural reference for testing another application.

### Foundations for larger systems

Statekit can serve as a structural building block for process and workflow engines, low-code platforms, configuration compilers, state-machine modeling tools, and governance systems. These consumers can build their own execution, analysis, and domain-specific capabilities on top of Statekit.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
statekit = "0.5.0"
```

## Examples

### Defining a Machine

States and transitions can be defined from data. Register states independently with `try_state()` or implicitly by adding transitions with `try_allow()`. Once built, the machine definition is immutable.

```rust
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let transitions = [
        ("queued", "running"),
        ("running", "completed"),
        ("running", "failed"),
    ];

    let mut builder = Machine::builder()
        .try_state("manual-review")?;

    for (source, target) in transitions {
        builder = builder.try_allow(source, target)?;
    }

    let machine = builder.build()?;

    assert_eq!(machine.state_count(), 5);
    assert_eq!(machine.transition_count(), 3);

    Ok(())
}
```

In an application, the transition data could come from a configuration file, a database, or another model. Statekit does not prescribe how that data is stored or loaded.

### Validation

A machine can validate transitions without maintaining a current state. A direct transition is permitted if and only if it belongs to the definition; the existence of a path through intermediate states does not make a direct transition valid.

```rust
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("queued", "running")?
        .try_allow("running", "completed")?
        .build()?;

    machine.validate_transition("queued", "running")?;

    assert!(machine.can_transition("queued", "running"));
    assert!(!machine.can_transition("queued", "completed"));
    assert!(machine.validate_transition("queued", "completed").is_err());

    Ok(())
}
```

### Inspection

Inspect the state and transition sets without creating a machine instance.

```rust
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("queued", "running")?
        .try_allow("running", "completed")?
        .try_state("manual-review")?
        .build()?;

    assert_eq!(machine.state_count(), 4);
    assert_eq!(machine.transition_count(), 2);
    assert!(machine.contains_state("manual-review"));

    // A terminal state has no outgoing transitions.
    assert!(machine.is_terminal("completed"));

    // An isolated state has no incoming or outgoing transitions.
    assert!(machine.is_isolated("manual-review"));
    assert!(machine.is_terminal("manual-review"));

    // Unknown states are neither terminal nor isolated.
    assert!(!machine.contains_state("unknown"));
    assert!(!machine.is_terminal("unknown"));
    assert!(!machine.is_isolated("unknown"));

    for state in machine.states() {
        println!("{state}");
    }

    for source in machine.sources() {
        for target in machine.targets_from(source) {
            println!("{source} -> {target}");
        }
    }

    for transition in machine.transitions() {
        println!("{} -> {}", transition.source(), transition.target());
    }

    Ok(())
}
```

`states()` enumerates all member states, including isolated states. `sources()` enumerates states with at least one outgoing transition, not necessarily states with no incoming transitions. `targets_from()` enumerates direct outgoing targets and returns an empty iterator when no such transitions exist, including for unknown states. `transitions()` exposes immutable transition values with source and target state names.

Iteration order is unspecified.

### Traversal

Create a mutable `MachineInstance` to track a current state and traverse only permitted transitions. Different instances can share the same machine definition while maintaining independent traversal state.

```rust
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("queued", "running")?
        .try_allow("running", "running")?
        .try_allow("running", "completed")?
        .build()?;

    let mut first = machine.instance("queued")?;
    let second = machine.instance("queued")?;

    first.transition_to("running")?;

    // A self transition is permitted when explicitly registered.
    first.transition_to("running")?;
    assert_eq!(first.state(), "running");

    assert_eq!(second.state(), "queued");

    // A failed transition does not change the instance.
    assert!(first.transition_to("queued").is_err());
    assert_eq!(first.state(), "running");

    assert!(first.can_transition_to("completed"));
    first.transition_to("completed")?;
    assert!(first.is_terminal());

    Ok(())
}
```

A self transition is a permitted transition to the same logical state. Its application-specific meaning, if any, is determined by the host.

### Structural Properties

An empty definition and a definition containing only states are valid machines. Machine equality reflects logical state and transition membership rather than registration order or internal storage.

```rust
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let empty = Machine::builder().build()?;
    assert!(empty.is_empty());

    let isolated = Machine::builder()
        .try_state("manual-review")?
        .build()?;

    assert!(!isolated.is_empty());
    assert_eq!(isolated.transition_count(), 0);
    assert!(isolated.is_isolated("manual-review"));

    let first = Machine::builder()
        .try_allow("a", "b")?
        .try_state("c")?
        .build()?;

    let second = Machine::builder()
        .try_state("c")?
        .try_allow("a", "b")?
        .try_allow("a", "b")?
        .build()?;

    assert_eq!(first, second);

    let third = Machine::builder()
        .try_allow("a", "b")?
        .build()?;

    assert_ne!(first, third);

    Ok(())
}
```

## Structural and Behavioral Guarantees

### Machine definitions

- A constructed machine definition cannot be modified.
- Every transition endpoint belongs to the machine's state set.
- States may exist independently of transitions. Empty definitions, self transitions, and cycles are permitted.
- Duplicate logical states and duplicate directed transitions are represented only once.
- A member state is terminal if it has no outgoing transitions and isolated if it has no incoming or outgoing transitions. An isolated state is also terminal.
- Two machines are equal if and only if both their logical state sets and directed transition sets are equal.

### State identity and validation

- State names are case-sensitive and are matched exactly, without normalization or trimming.
- State names must not be empty or consist entirely of whitespace, and must not begin or end with Unicode whitespace.
- The builder rejects invalid state names during registration through `try_state()` and `try_allow()`, rather than deferring these errors to traversal.
- `validate_transition()` rejects a transition that does not belong to the machine definition.
- Statekit provides matchable errors implementing `std::error::Error`.

### Machine instances

- Instances must be initialized with an existing state and can only traverse permitted directed transitions.
- Failed transitions have no observable effect on an instance.
- Instances sharing a machine definition maintain independent mutable traversal state.
- Two instances are equal if their machine definitions are equal and their current logical states are equal.
- Instances retain access to their shared immutable definition even after the original machine handle is dropped. Synchronization and scheduling of mutable instances are the responsibility of the host application.

## Architectural Boundaries

Statekit is a state-machine data structure, not a process engine, workflow engine, policy engine, or general-purpose pathfinding library.

Statekit provides structural state-machine capabilities without defining application-specific execution semantics, events, actions, guards, scheduling, or persistence. It validates whether a transition belongs to the definition, not whether the transition satisfies an application's business rules.

Applications can build these additional capabilities on top of Statekit without coupling their meaning to its internal representation.

## Status

This README describes Statekit v0.5.0.

Statekit is under active development and follows semantic versioning. As a pre-1.0 crate, its public API may evolve between minor releases.

## Documentation

- [API Documentation](https://docs.rs/statekit) — public Rust API
- [Project Core](docs/project-core.md) — durable intent, decisions, and invariants
- [Statekit Specification](docs/statekit-specification.md) — domain definitions and behavioral contracts
- [Migration Guide](MIGRATION.md) — guidance for upgrading between releases
- [Changelog](CHANGELOG.md) — notable changes by release
- [Benchmarks](docs/benchmarks/README.md) — performance measurements and methodology for Statekit

## Acknowledgements

Statekit is built with help from the Rust ecosystem and uses the following crates:

- [`thiserror`](https://crates.io/crates/thiserror) — ergonomic error definitions
- [`proptest`](https://crates.io/crates/proptest) — property-based testing
- [`criterion`](https://crates.io/crates/criterion) — benchmarking
- [`trybuild`](https://crates.io/crates/trybuild) — UI testing

Thank you to the maintainers and contributors of these projects.

## License

MIT
