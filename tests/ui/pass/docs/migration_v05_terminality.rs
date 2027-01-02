// Source: MIGRATION.md
// Section: Unknown states are no longer considered terminal
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

#[allow(unused_variables)]
fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("draft", "approved")?
        .try_state("manual-review")?
        .build()?;
    
    // BEGIN DOCUMENTATION EXAMPLE
    
    assert!(machine.is_terminal("approved"));
    assert!(!machine.is_terminal("unknown"));
    
    let has_no_targets = 
        machine.targets_from("unknown").next().is_none();
    
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
