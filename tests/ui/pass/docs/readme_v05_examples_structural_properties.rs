// Source: README.md
// Section: Examples/Validation
// Compatibility: current
// Introduced: 0.5.0
// BEGIN DOCUMENTATION EXAMPLE
use statekit::{Machine, StateError};

fn main() -> Result<(), StateError> {
    let empty = Machine::builder().build()?;
    assert!(empty.is_empty());

    let isolated = Machine::builder()
        .try_state("manual-review")?
        .build()?;

    assert!(!isolated.is_empty());
    assert_eq!(isolated.transition_count(), 0);
    assert!(isolated.is_isolated("manual-review"));

    let first = Machine::builder()
        .try_allow("a", "b")?
        .try_state("c")?
        .build()?;

    let second = Machine::builder()
        .try_state("c")?
        .try_allow("a", "b")?
        .try_allow("a", "b")?
        .build()?;

    assert_eq!(first, second);

    let third = Machine::builder()
        .try_allow("a", "b")?
        .build()?;

    assert_ne!(first, third);

    Ok(())
}
// END DOCUMENTATION EXAMPLE