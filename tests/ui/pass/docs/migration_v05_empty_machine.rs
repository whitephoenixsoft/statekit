// Source: MIGRATION.md
// Section: Empty machine definitions are now permitted
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    // BEGIN DOCUMENTATION EXAMPLE
    
    let machine = Machine::builder().build()?;

    assert!(machine.is_empty());
    assert_eq!(machine.state_count(), 0);
    assert_eq!(machine.transition_count(), 0);

    // END DOCUMENTATION EXAMPLE

    Ok(())
}
