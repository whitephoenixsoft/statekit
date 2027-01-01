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
        .build()?;

    machine.validate_transition("queued", "running")?;

    assert!(machine.can_transition("queued", "running"));
    assert!(!machine.can_transition("queued", "completed"));
    assert!(machine.validate_transition("queued", "completed").is_err());

    Ok(())
}
// END DOCUMENTATION EXAMPLE