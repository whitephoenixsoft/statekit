use crate::{Machine, MachineInner, StateError, StateName, StateRegistry, Transitions};

/// A builder for constructing a [`Machine`].
///
/// Transitions are added with [`MachineBuilder::try_allow`] and validated
/// immediately before being stored.
///
/// State names are case-sensitive. Empty or whitespace-only state names, and
/// names with leading or trailing whitespace are rejected. Cycles are allowed.
#[derive(Debug)]
pub struct MachineBuilder {
    states: StateRegistry,
    transitions: Transitions,
}

impl MachineBuilder {
    /// Creates an empty builder.
    pub(crate) fn new() -> Self {
        Self {
            states: StateRegistry::new(),
            transitions: Transitions::new(),
        }
    }

    /// Adds an allowed transition from one state to another.
    ///
    /// Adding the same transition more than once has no additional effect.
    #[deprecated(
        since = "0.2.0",
        note = "use `try_allow` to handle invalid transitions without panicking"
    )]
    pub fn allow(self, from: impl AsRef<str>, to: impl AsRef<str>) -> Self {
        self.try_allow(from, to)
            .expect("invalid transition passed to MachineBuilder::allow")
    }

    /// Adds an allowed transition from one state to another.
    ///
    /// Adding the same transition more than once has no additional effect.
    ///
    /// # Errors
    ///
    /// Returns:
    ///
    /// - [`StateError::AmbiguousStateName`] if an endpoint has leading or trailing
    ///   Unicode whitespace.
    /// - [`StateError::EmptyState`] if an endpoint is empty or whitespace-only.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// Machine::builder().try_allow("a", "a")?;
    ///
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn try_allow(
        mut self,
        from: impl AsRef<str>,
        to: impl AsRef<str>,
    ) -> Result<Self, StateError> {
        let source = StateName::try_from(from.as_ref())?;
        let target = StateName::try_from(to.as_ref())?;

        let source_id = self.states.get_or_insert(source);
        let target_id = self.states.get_or_insert(target);
        self.transitions.insert(source_id, target_id);

        Ok(self)
    }

    /// Adds a state that may not already be part of a transition.
    ///
    /// Adding the same state more than once has no additional effect.
    ///
    /// # Errors
    ///
    /// Returns:
    ///
    /// - [`StateError::AmbiguousStateName`] if an endpoint has leading or trailing
    ///   Unicode whitespace.
    /// - [`StateError::EmptyState`] if an endpoint is empty or whitespace-only.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// Machine::builder().try_state("a")?;
    ///
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn try_state(mut self, state: impl AsRef<str>) -> Result<Self, StateError> {
        let state = StateName::try_from(state.as_ref())?;

        _ = self.states.get_or_insert(state);

        Ok(self)
    }

    /// Builds an immutable [`Machine`].
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let builder = Machine::builder();
    /// ```
    pub fn build(self) -> Result<Machine, StateError> {
        let machine = MachineInner::new(self.states, self.transitions);
        Ok(Machine::new(machine))
    }

    /// Returns the number of unique transitions added to the state machine.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let builder = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "b")?
    ///     .try_allow("b", "c")?;
    ///
    /// assert_eq!(builder.transition_count(), 2);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn transition_count(&self) -> usize {
        self.transitions.len()
    }

    /// Returns the number of unique states used by the configured transitions.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let builder = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "c")?
    ///     .try_allow("b", "c")?;
    ///
    /// assert_eq!(builder.state_count(), 3);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn state_count(&self) -> usize {
        self.states.len()
    }

    /// Returns whether there are no states and transitions.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let builder = Machine::builder();
    ///
    /// assert!(builder.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.states.len() == 0 && self.transitions.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl MachineBuilder {
        ///Function to assist with testing machine inner
        pub(crate) fn build_inner(self) -> Result<MachineInner, StateError> {
            Ok(MachineInner::new(self.states, self.transitions))
        }
    }

    mod empty {
        use super::*;

        #[test]
        fn state_count_new_builder_returns_0() {
            let builder = MachineBuilder::new();

            assert_eq!(builder.state_count(), 0);
        }

        #[test]
        fn transition_count_new_builder_returns_0() {
            let builder = MachineBuilder::new();

            assert_eq!(builder.transition_count(), 0);
        }

        #[test]
        fn is_empty_new_builder_returns_true() {
            let builder = MachineBuilder::new();

            assert!(builder.is_empty());
        }

        #[test]
        fn is_empty_adding_transition_is_not_empty() -> Result<(), StateError> {
            let builder = MachineBuilder::new().try_allow("1", "1")?;

            assert!(!builder.is_empty());

            Ok(())
        }

        #[test]
        fn is_empty_adding_state_is_not_empty() -> Result<(), StateError> {
            let builder = MachineBuilder::new().try_state("1")?;

            assert!(!builder.is_empty());

            Ok(())
        }
    }

    mod allow {
        use super::*;

        #[test]
        #[allow(deprecated)]
        fn allow_once_has_two_states() {
            let builder = MachineBuilder::new();
            let builder = builder.allow("start", "finish");

            assert_eq!(builder.state_count(), 2);
        }

        #[test]
        #[allow(deprecated)]
        fn allow_once_has_one_transition() {
            let builder = MachineBuilder::new();
            let builder = builder.allow("start", "finish");

            assert_eq!(builder.transition_count(), 1);
        }

        #[test]
        #[allow(deprecated)]
        #[should_panic(expected = "invalid transition passed to MachineBuilder::allow")]
        fn allow_panics_for_empty_source_state() {
            MachineBuilder::new().allow("", "running");
        }
    }

    mod build {
        use super::*;

        #[test]
        fn build_allows_cycles() -> Result<(), StateError> {
            let machine = MachineBuilder::new()
                .try_allow("start", "finish")?
                .try_allow("finish", "start")?
                .build();

            assert!(machine.is_ok());

            Ok(())
        }

        #[test]
        fn build_allows_empty_machine() -> Result<(), StateError> {
            let machine = MachineBuilder::new().build();

            assert!(machine.is_ok());

            Ok(())
        }
    }

    mod try_allow {
        use super::*;

        #[test]
        fn try_allow_self_transition_has_one_state() -> Result<(), StateError> {
            let builder = MachineBuilder::new().try_allow("1", "1")?;

            assert_eq!(builder.state_count(), 1);

            Ok(())
        }

        #[test]
        fn try_allow_self_transition_is_one_transition() -> Result<(), StateError> {
            let builder = MachineBuilder::new().try_allow("1", "1")?;

            assert_eq!(builder.transition_count(), 1);

            Ok(())
        }

        #[test]
        fn try_allow_self_transition_twice_is_one_transition() -> Result<(), StateError> {
            let builder = MachineBuilder::new()
                .try_allow("1", "1")?
                .try_allow("1", "1")?;

            assert_eq!(builder.transition_count(), 1);

            Ok(())
        }

        #[test]
        fn try_allow_once_has_two_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;

            assert_eq!(builder.state_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_once_has_one_transition() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;

            assert_eq!(builder.transition_count(), 1);

            Ok(())
        }

        #[test]
        fn try_allow_twice_same_from_state_has_three_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "finish2")?;

            assert_eq!(builder.state_count(), 3);

            Ok(())
        }

        #[test]
        fn try_allow_twice_same_from_state_has_two_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "finish2")?;

            assert_eq!(builder.transition_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_twice_same_from_state_same_transition_has_two_states() -> Result<(), StateError>
        {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "finish")?;

            assert_eq!(builder.state_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_duplicate_transition_is_ignored() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "finish")?;

            assert_eq!(builder.transition_count(), 1);

            Ok(())
        }

        #[test]
        fn try_allow_twice_different_states_has_four_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start2", "finish2")?;

            assert_eq!(builder.state_count(), 4);

            Ok(())
        }

        #[test]
        fn try_allow_twice_different_states_has_two_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start2", "finish2")?;

            assert_eq!(builder.transition_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_twice_connected_transitions_have_three_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "mid")?;
            let builder = builder.try_allow("mid", "finish")?;

            assert_eq!(builder.state_count(), 3);

            Ok(())
        }

        #[test]
        fn try_allow_twice_connected_transitions_have_two_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "mid")?;
            let builder = builder.try_allow("mid", "finish")?;

            assert_eq!(builder.transition_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_case_sensitive_from_has_three_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("Start", "finish")?;

            assert_eq!(builder.state_count(), 3);

            Ok(())
        }

        #[test]
        fn try_allow_case_sensitive_from_has_two_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("Start", "finish")?;

            assert_eq!(builder.transition_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_case_sensitive_to_has_three_states() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "Finish")?;

            assert_eq!(builder.state_count(), 3);

            Ok(())
        }

        #[test]
        fn try_allow_case_sensitive_to_has_two_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_allow("start", "finish")?;
            let builder = builder.try_allow("start", "Finish")?;

            assert_eq!(builder.transition_count(), 2);

            Ok(())
        }

        #[test]
        fn try_allow_error_for_empty_source_state() {
            let result = MachineBuilder::new().try_allow("", "running");

            assert!(matches!(result, Err(StateError::EmptyState)));
        }

        #[test]
        fn try_allow_error_for_empty_target_state() {
            let result = MachineBuilder::new().try_allow("running", "");

            assert!(matches!(result, Err(StateError::EmptyState)));
        }

        #[test]
        fn try_allow_errors_for_ambiguous_target_state() {
            let result = MachineBuilder::new().try_allow("start", "running ");

            assert!(matches!(
                result,
                Err(StateError::AmbiguousStateName { ref state }) if state == "running "
            ));
        }

        #[test]
        fn try_allow_errors_for_ambiguous_source_state() {
            let result = MachineBuilder::new().try_allow("start ", "running");

            assert!(matches!(
                    result,
                    Err(StateError::AmbiguousStateName { ref state }) if state == "start "
            ));
        }
    }

    mod try_state {
        use super::*;

        #[test]
        fn try_state_adds_state_count() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_state("1")?;

            assert_eq!(builder.state_count(), 1);

            Ok(())
        }

        #[test]
        fn try_state_no_transitions() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_state("1")?;

            assert_eq!(builder.transition_count(), 0);

            Ok(())
        }

        #[test]
        fn try_state_duplicate_state_not_counted() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_state("1")?.try_state("1")?;

            assert_eq!(builder.state_count(), 1);

            Ok(())
        }

        #[test]
        fn try_state_is_case_sensitive() -> Result<(), StateError> {
            let builder = MachineBuilder::new();
            let builder = builder.try_state("a")?.try_state("A")?;

            assert_eq!(builder.state_count(), 2);

            Ok(())
        }

        #[test]
        fn try_state_error_for_empty_state() {
            let result = MachineBuilder::new().try_state("");

            assert!(matches!(result, Err(StateError::EmptyState)));
        }

        #[test]
        fn try_state_errors_for_ambiguous_state() {
            let result = MachineBuilder::new().try_state("running ");

            assert!(matches!(
                result,
                Err(StateError::AmbiguousStateName { ref state }) if state == "running "
            ));
        }
    }
}
