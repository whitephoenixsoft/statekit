use crate::StateName;

/// A validated directed transition between two states.
///
/// A `Transition` guarantees that both state names are valid.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Transition<'a> {
    source: &'a StateName,
    target: &'a StateName,
}

impl<'a> Transition<'a> {
    /// Creates a validated transition from `source` to `target`.
    pub(crate) fn new(source: &'a StateName, target: &'a StateName) -> Self {
        Self { source, target }
    }

    /// Returns the source state of the transition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// let transition = machine.transitions().next().unwrap();
    /// let source = transition.source();
    ///
    /// assert_eq!(source, "a");
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn source(&self) -> &'a str {
        self.source.as_str()
    }

    /// Returns the target state of the transition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// let transition = machine.transitions().next().unwrap();
    /// let target = transition.target();
    ///
    /// assert_eq!(target, "b");
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn target(&self) -> &'a str {
        self.target.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StateError;

    #[test]
    fn source_returns_correct_value() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;

        let transition = Transition::new(&state1, &state2);

        assert_eq!(transition.source(), "1");

        Ok(())
    }

    #[test]
    fn target_returns_correct_value() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;

        let transition = Transition::new(&state1, &state2);

        assert_eq!(transition.target(), "2");

        Ok(())
    }

    #[test]
    fn similar_transitions_are_equal() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;

        let transition1 = Transition::new(&state1, &state2);

        let transition2 = Transition::new(&state1, &state2);

        assert_eq!(transition1, transition2);

        Ok(())
    }

    #[test]
    fn different_transitions_are_not_equal() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;
        let state3 = StateName::try_from("3")?;
        let transition1 = Transition::new(&state1, &state2);

        let transition2 = Transition::new(&state2, &state3);

        assert_ne!(transition1, transition2);

        Ok(())
    }

    #[test]
    fn different_source_are_not_equal() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;
        let state3 = StateName::try_from("3")?;
        let transition1 = Transition::new(&state1, &state2);

        let transition2 = Transition::new(&state3, &state2);

        assert_ne!(transition1, transition2);

        Ok(())
    }

    #[test]
    fn different_target_are_not_equal() -> Result<(), StateError> {
        let state1 = StateName::try_from("1")?;
        let state2 = StateName::try_from("2")?;
        let state3 = StateName::try_from("3")?;
        let transition1 = Transition::new(&state1, &state2);

        let transition2 = Transition::new(&state1, &state3);

        assert_ne!(transition1, transition2);

        Ok(())
    }
}
