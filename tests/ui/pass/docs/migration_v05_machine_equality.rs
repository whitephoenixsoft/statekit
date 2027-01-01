// Source: MIGRATION.md
// Section: Machine equality includes independent states
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    // BEGIN DOCUMENTATION EXAMPLE
    
    let first = Machine::builder()
        .try_allow("a", "b")?
        .build()?;
    
    let second = Machine::builder()
        .try_allow("a", "b")?
        .try_state("c")?
        .build()?;
    
    assert_ne!(first, second);
        
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
