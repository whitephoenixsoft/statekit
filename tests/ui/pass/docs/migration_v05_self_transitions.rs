// Source: MIGRATION.md
// Section: Self-transitions are now permitted
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    // BEGIN DOCUMENTATION EXAMPLE
    
    let machine = Machine::builder()
        .try_allow("running", "running")?
        .build()?;
    
    assert_eq!(machine.state_count(), 1);
    assert_eq!(machine.transition_count(), 1);
    assert!(machine.can_transition("running", "running"));
    
    let mut instance = machine.instance("running")?;
    
    instance.transition_to("running")?;
    assert_eq!(instance.state(), "running");
    
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
