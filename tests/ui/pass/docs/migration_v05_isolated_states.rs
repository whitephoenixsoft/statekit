// Source: MIGRATION.md
// Section: Isolated states can now be identified
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    // BEGIN DOCUMENTATION EXAMPLE
    
    let machine = Machine::builder()
        .try_allow("draft", "approved")?
        .try_state("manual-review")?
        .build()?;
    
    assert!(!machine.is_isolated("draft"));
    assert!(!machine.is_isolated("approved"));
    
    assert!(machine.is_isolated("manual-review"));
    assert!(machine.is_terminal("manual-review"));
    
    assert!(!machine.is_isolated("unknown"));
    
    let instance = machine.instance("manual-review")?;
    assert!(instance.is_isolated());
    assert!(instance.is_terminal());
        
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
