// Source: README.md
// Section: Examples/Defining a Machine
// Compatibility: current
// Introduced: 0.5.0
// BEGIN DOCUMENTATION EXAMPLE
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
// END DOCUMENTATION EXAMPLE