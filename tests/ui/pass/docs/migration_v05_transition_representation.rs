// Source: MIGRATION.md
// Section: Transition now borrows its endpoint states
// Compatibility: current
// Introduced: 0.5
use statekit::{Machine, StateError, Transition};

#[allow(unused_variables)]
fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("draft", "approved")?
        .try_state("manual-review")?
        .build()?;
    
    // BEGIN DOCUMENTATION EXAMPLE
    
    let transitions: Vec<Transition<'_>> =
        machine.transitions().collect();
    
    let transitions: Vec<(String, String)> = machine
        .transitions()
        .map(|transition| {
            (
                transition.source().to_owned(),
                transition.target().to_owned(),
            )
        })
        .collect();
    
    let sources: Vec<_> = machine.transitions()
        .map(|transition| transition.source())
        .collect();
    
    let sources: Vec<_> = machine.transitions()
    .map(|transition| transition.source())
    .collect();
    
    for transition in machine.transitions() {
        println!("{} -> {}",
            transition.source(),
            transition.target());
    }
    
    // END DOCUMENTATION EXAMPLE

    Ok(())
}
