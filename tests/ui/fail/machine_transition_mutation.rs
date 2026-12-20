use statekit::{Machine, StateError, Transition};

fn main() -> Result<(), StateError> {
    let machine = Machine::builder()
        .try_allow("queued", "running")?
        .build()?;

    let transition = machine.transitions().next().unwrap();
    
    let mut mutable_transition: Transition = transition;
    
    *mutable_transition.source = "fail";
    *mutable_transition.target = "fail";

    Ok(())
}