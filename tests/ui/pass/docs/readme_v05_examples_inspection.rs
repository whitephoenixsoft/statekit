// Source: README.md
// Section: Examples/Validation
// Compatibility: current
// Introduced: 0.5.0
// BEGIN DOCUMENTATION EXAMPLE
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
// END DOCUMENTATION EXAMPLE