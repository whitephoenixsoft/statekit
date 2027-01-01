// Source: README.md
// Section: Examples/Validation
// Compatibility: current
// Introduced: 0.5.0
// BEGIN DOCUMENTATION EXAMPLE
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
// END DOCUMENTATION EXAMPLE