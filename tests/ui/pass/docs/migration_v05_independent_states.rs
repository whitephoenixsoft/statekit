// Source: MIGRATION.md
// Section: States can exist independently of transitions
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    // BEGIN DOCUMENTATION EXAMPLE
    
    let machine = Machine::builder()
        .try_state("manual-review")?
        .build()?;
    
    assert!(machine.contains_state("manual-review"));
    assert_eq!(machine.state_count(), 1);
    assert_eq!(machine.transition_count(), 0);
    assert!(!machine.is_empty());
    
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
