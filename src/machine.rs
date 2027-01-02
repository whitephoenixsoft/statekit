use crate::{MachineBuilder, MachineInner, MachineInstance, StateError, Transition};
use std::sync::Arc;

/// An immutable state-machine definition.
///
/// A `Machine` contains at zero or more states and transitions.
/// Every stored state name and
/// transition has already been validated by the builder.
#[derive(Debug, PartialEq, Eq)]
pub struct Machine {
    pub(crate) inner: Arc<MachineInner>,
}

impl Machine {
    /// Constructs a machine from a new MachineInner.
    pub(crate) fn new(inner: MachineInner) -> Self {
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Constructs a machine handle from an already shared MachineInner.
    pub(crate) fn from_shared(inner: Arc<MachineInner>) -> Self {
        Self { inner }
    }

    /// Returns a builder for constructing a [`Machine`].
    ///
    /// This is the public entry point for creating machine definitions.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// assert!(machine.can_transition("a", "b"));
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn builder() -> MachineBuilder {
        MachineBuilder::new()
    }

    /// Creates a mutable machine instance initialized to the specified state.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::UnknownInitialState`] when `initial` is not an
    /// existing state.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// let instance = machine.instance("a")?;
    ///
    /// assert_eq!(instance.state(), "a");
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn instance(&self, initial: &str) -> Result<MachineInstance, StateError> {
        MachineInstance::try_new(Arc::clone(&self.inner), initial)
    }

    /// Returns whether the transition from `from` to `to` is allowed.
    ///
    /// State names are matched exactly. This method does not trim, normalize,
    /// or otherwise modify the supplied names.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// assert!(machine.can_transition("a", "b"));
    /// assert!(!machine.can_transition("A", "b"));
    /// assert!(!machine.can_transition("a ", "b"));
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn can_transition(&self, from: &str, to: &str) -> bool {
        self.inner.can_transition(from, to)
    }

    /// Validates that the transition from `from` to `to` is allowed.
    ///
    /// State names are matched exactly. This method does not trim, normalize,
    /// or otherwise modify the supplied names.
    ///
    /// # Errors
    ///
    /// Returns [`StateError::InvalidTransition`] when the machine does not
    /// contain the requested transition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// let result = machine.validate_transition("a", "invalid");
    ///
    /// assert_eq!(
    ///     result,
    ///     Err(StateError::InvalidTransition {
    ///         from: "a".to_owned(),
    ///         to: "invalid".to_owned(),
    ///     })
    /// );
    ///
    /// machine.validate_transition("a", "b")?;
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn validate_transition(&self, from: &str, to: &str) -> Result<(), StateError> {
        self.inner.validate_transition(from, to)
    }

    /// Returns the number of transitions in the state machine.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "b")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// assert_eq!(machine.transition_count(), 2);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn transition_count(&self) -> usize {
        self.inner.transition_count()
    }

    /// Returns the number of unique states used by the machine definition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "c")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// assert_eq!(machine.state_count(), 3);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn state_count(&self) -> usize {
        self.inner.state_count()
    }

    /// Returns whether the given state belongs
    /// to the machine definition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// assert!(machine.contains_state("c"));
    /// assert!(!machine.contains_state("unknown"));
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn contains_state(&self, state: &str) -> bool {
        self.inner.contains_state(state)
    }

    /// Returns an iterator over states directly reachable from `from`.
    ///
    /// Returns `None` when `from` has no outgoing transitions, including when
    /// `from` is unknown or appears only as a transition target.
    ///
    /// The iteration order is unspecified.
    #[deprecated(since = "0.2.0", note = "use `targets_from` instead")]
    pub fn targets(&self, from: &str) -> Option<impl Iterator<Item = &str>> {
        let mut targets = self.targets_from(from).peekable();

        if targets.peek().is_none() {
            None
        } else {
            Some(targets)
        }
    }

    /// Returns an iterator over states directly reachable from `from`.
    ///
    /// Returns an empty iterator when `from` has no outgoing transitions,
    /// including when `from` is unknown or appears only as a transition target.
    ///
    /// The iteration order is unspecified.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "c")?
    ///     .build()?;
    ///
    /// let mut targets: Vec<_> = machine.targets_from("a").collect();
    /// targets.sort_unstable();
    ///
    /// assert_eq!(targets, vec!["b", "c"]);
    /// assert_eq!(machine.targets_from("c").count(), 0);
    /// assert_eq!(machine.targets_from("unknown").count(), 0);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn targets_from(&self, from: &str) -> impl Iterator<Item = &str> {
        self.inner.targets_from(from)
    }

    /// Returns an iterator over all unique states that have at least one outgoing transition.
    ///
    /// The iteration order is unspecified.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "c")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// let mut sources: Vec<_> = machine.sources().collect();
    /// sources.sort_unstable();
    ///
    /// assert_eq!(sources, vec!["a", "b"]);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn sources(&self) -> impl Iterator<Item = &str> {
        self.inner.sources()
    }

    /// Returns an iterator over all unique states.
    ///
    /// The iteration order is unspecified.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("a", "c")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// let mut states: Vec<_> = machine.states().collect();
    /// states.sort_unstable();
    ///
    /// assert_eq!(states, vec!["a", "b", "c"]);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn states(&self) -> impl Iterator<Item = &str> {
        self.inner.states()
    }

    /// Returns an iterator over all the transitions in the state machine.
    ///
    /// The iteration order is unspecified.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_allow("b", "c")?
    ///     .build()?;
    ///
    /// let mut edges: Vec<_> = machine
    ///     .transitions()
    ///     .map(|transition| (transition.source(), transition.target()))
    ///     .collect();
    /// edges.sort_unstable();
    ///
    /// assert_eq!(edges, vec![("a", "b"), ("b", "c")]);
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn transitions(&self) -> impl Iterator<Item = Transition<'_>> {
        self.inner.transitions()
    }

    /// Returns whether `state` has no outgoing transitions.
    ///
    /// Unknown states are not considered terminal because they are not
    /// part of the machine definition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// assert!(!machine.is_terminal("a"));
    /// assert!(machine.is_terminal("b"));
    /// assert!(!machine.is_terminal("unknown"));
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn is_terminal(&self, state: &str) -> bool {
        self.inner.is_terminal(state)
    }

    /// Returns whether there are no states and transitions.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .build()?;
    ///
    /// assert!(!machine.is_empty());
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Returns whether `state` is not part of a transition.
    ///
    /// Unknown states are not considered isolated because they are not
    /// part of the machine definition.
    ///
    /// # Examples
    /// ```
    /// use statekit::{Machine, StateError};
    ///
    /// let machine = Machine::builder()
    ///     .try_allow("a", "b")?
    ///     .try_state("c")?
    ///     .build()?;
    ///
    /// assert!(!machine.is_isolated("a"));
    /// assert!(!machine.is_isolated("b"));
    /// assert!(!machine.is_isolated("unknown"));
    /// assert!(machine.is_isolated("c"));
    /// # Ok::<(), StateError>(())
    /// ```
    pub fn is_isolated(&self, state: &str) -> bool {
        self.inner.is_isolated(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod construction {
        use super::*;

        #[test]
        fn empty_machine_has_zero_states() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            assert_eq!(machine.states().count(), 0);

            Ok(())
        }

        #[test]
        fn empty_machine_has_zero_transitions() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            assert_eq!(machine.transition_count(), 0);

            Ok(())
        }
    }

    mod validate_transition {
        use super::*;

        #[test]
        fn validate_transition_accepts_configured_transition() -> Result<(), StateError> {
            let builder = Machine::builder()
                .try_allow("start", "finish")?
                .try_allow("1", "2")?;

            let m = builder.build()?;

            assert!(m.validate_transition("start", "finish").is_ok());

            Ok(())
        }

        #[test]
        fn validate_transition_not_exists_returns_invalid_error() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;

            assert_eq!(
                m.validate_transition("start", "invalid"),
                Err(StateError::InvalidTransition {
                    from: "start".to_string(),
                    to: "invalid".to_string(),
                })
            );

            Ok(())
        }

        #[test]
        fn validate_transition_empty_returns_invalid_error() -> Result<(), StateError> {
            let builder = Machine::builder();

            let m = builder.build()?;

            assert_eq!(
                m.validate_transition("start", "invalid"),
                Err(StateError::InvalidTransition {
                    from: "start".to_string(),
                    to: "invalid".to_string(),
                })
            );

            Ok(())
        }
    }

    mod transition_count {
        use super::*;

        #[test]
        fn transition_count_counts_transitions() -> Result<(), StateError> {
            let builder = Machine::builder()
                .try_allow("start", "finish")?
                .try_allow("1", "2")?;

            let m = builder.build()?;

            assert_eq!(m.transition_count(), 2);

            Ok(())
        }
    }

    mod can_transition {
        use super::*;

        #[test]
        fn can_transition_exists_returns_true() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;

            assert!(m.can_transition("start", "finish"));

            Ok(())
        }

        #[test]
        fn can_transition_not_exists_returns_false() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;

            assert!(!m.can_transition("start", "invalid"));

            Ok(())
        }

        #[test]
        fn can_transition_empty_returns_false() -> Result<(), StateError> {
            let builder = Machine::builder();

            let m = builder.build()?;

            assert!(!m.can_transition("start", "invalid"));

            Ok(())
        }
    }

    mod contains_state {
        use super::*;

        #[test]
        fn contains_state_finds_target_only_state() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;

            assert!(m.contains_state("finish"));

            Ok(())
        }

        #[test]
        fn contains_state_rejects_unknown_state() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;

            assert!(!m.contains_state("other"));

            Ok(())
        }

        #[test]
        fn contains_state_finds_source_state() -> Result<(), StateError> {
            let builder = Machine::builder()
                .try_allow("start", "end")?
                .try_allow("rest", "finish")?;

            let m = builder.build()?;

            assert!(m.contains_state("rest"));

            Ok(())
        }
    }

    mod targets_from {
        use super::*;

        #[test]
        fn targets_from_one_transition_key_does_not_exist_returns_empty() -> Result<(), StateError>
        {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;
            let collected: Vec<_> = m.targets_from("other").collect();

            assert!(collected.is_empty());

            Ok(())
        }

        #[test]
        fn targets_from_one_transition_one_value() -> Result<(), StateError> {
            let builder = Machine::builder().try_allow("start", "finish")?;

            let m = builder.build()?;
            let collected: Vec<_> = m.targets_from("start").collect();

            assert_eq!(collected, vec!["finish"]);

            Ok(())
        }

        #[test]
        fn targets_from_empty_transition_no_values() -> Result<(), StateError> {
            let builder = Machine::builder();

            let m = builder.build()?;
            let collected: Vec<_> = m.targets_from("start").collect();

            assert!(collected.is_empty());

            Ok(())
        }
    }

    mod targets {
        use super::*;

        #[allow(deprecated)]
        #[test]
        fn targets_returns_none_when_source_has_no_outgoing_transitions() -> Result<(), StateError>
        {
            let machine = Machine::builder().try_allow("start", "finish")?.build()?;

            assert!(machine.targets("finish").is_none());
            assert!(machine.targets("unknown").is_none());

            Ok(())
        }

        #[allow(deprecated)]
        #[test]
        fn targets_returns_some_when_source_has_outgoing_transitions() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("start", "finish")?.build()?;

            assert!(machine.targets("start").is_some());

            Ok(())
        }
    }

    mod sources {
        use super::*;

        #[test]
        fn returns_all_source_states() -> Result<(), StateError> {
            let machine = Machine::builder()
                .try_allow("1", "0")?
                .try_allow("2", "0")?
                .try_allow("3", "0")?
                .build()?;

            let mut sources: Vec<_> = machine.sources().collect();
            sources.sort();

            assert_eq!(sources, vec!["1", "2", "3"]);

            Ok(())
        }

        #[test]
        fn sources_returns_empty() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            let sources: Vec<_> = machine.sources().collect();

            assert!(sources.is_empty());

            Ok(())
        }
    }

    mod states {
        use super::*;

        #[test]
        fn returns_unique_source_and_target_states() -> Result<(), StateError> {
            let machine = Machine::builder()
                .try_allow("1", "2")?
                .try_allow("1", "3")?
                .try_allow("2", "3")?
                .try_allow("3", "4")?
                .build()?;

            let mut states: Vec<_> = machine.states().collect();
            states.sort();

            assert_eq!(states, vec!["1", "2", "3", "4"]);

            Ok(())
        }

        #[test]
        fn states_returns_empty() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            let states: Vec<_> = machine.states().collect();

            assert!(states.is_empty());

            Ok(())
        }
    }

    mod transitions {
        use super::*;

        #[test]
        fn one_transition_returns_matching_fields() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            let transitions: Vec<_> = machine.transitions().collect();

            assert_eq!(transitions[0].source(), "1");
            assert_eq!(transitions[0].target(), "2");

            Ok(())
        }

        #[test]
        fn one_transition_returns_one_item() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            let transitions: Vec<_> = machine.transitions().collect();

            assert_eq!(transitions.len(), 1);

            Ok(())
        }

        #[test]
        fn transitions_returns_empty() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            let transitions: Vec<_> = machine.transitions().collect();

            assert!(transitions.is_empty());

            Ok(())
        }
    }

    mod is_terminal {
        use super::*;

        #[test]
        fn source_is_not_terminal() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            assert!(!machine.is_terminal("1"));

            Ok(())
        }

        #[test]
        fn target_with_no_outgoing_source_is_terminal() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            assert!(machine.is_terminal("2"));

            Ok(())
        }

        #[test]
        fn unknown_source_is_not_terminal() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            assert!(!machine.is_terminal("not-exist"));

            Ok(())
        }

        #[test]
        fn isolated_state_is_terminal() -> Result<(), StateError> {
            let machine = Machine::builder().try_state("1")?.build()?;

            assert!(machine.is_isolated("1"));
            assert!(machine.is_terminal("1"));

            Ok(())
        }
    }

    mod equality {
        use super::*;

        #[test]
        fn similar_machines_are_equal() -> Result<(), StateError> {
            let machine1 = Machine::builder().try_allow("1", "2")?.build()?;
            let machine2 = Machine::builder().try_allow("1", "2")?.build()?;

            assert_eq!(machine1, machine2);

            Ok(())
        }

        #[test]
        fn different_machines_are_not_equal() -> Result<(), StateError> {
            let machine1 = Machine::builder().try_allow("1", "2")?.build()?;
            let machine2 = Machine::builder().try_allow("1", "3")?.build()?;

            assert_ne!(machine1, machine2);

            Ok(())
        }

        #[test]
        fn with_additional_state_are_not_equal() -> Result<(), StateError> {
            let machine1 = Machine::builder().try_allow("1", "2")?.build()?;
            let machine2 = Machine::builder()
                .try_allow("1", "2")?
                .try_state("4")?
                .build()?;

            assert_ne!(machine1, machine2);

            Ok(())
        }
    }

    mod is_empty {
        use super::*;

        #[test]
        fn is_empty_no_transitions() -> Result<(), StateError> {
            let machine = Machine::builder().build()?;

            assert!(machine.is_empty());

            Ok(())
        }

        #[test]
        fn is_empty_transitions() -> Result<(), StateError> {
            let machine = Machine::builder().try_allow("1", "2")?.build()?;

            assert!(!machine.is_empty());

            Ok(())
        }

        #[test]
        fn is_empty_states() -> Result<(), StateError> {
            let machine = Machine::builder().try_state("1")?.build()?;

            assert!(!machine.is_empty());

            Ok(())
        }
    }

    mod is_isolated {
        use super::*;

        #[test]
        fn single_state_returns_true() -> Result<(), StateError> {
            let m = MachineBuilder::new().try_state("1")?.build()?;

            assert!(m.is_isolated("1"));

            Ok(())
        }

        #[test]
        fn transition_source_returns_false() -> Result<(), StateError> {
            let m = MachineBuilder::new().try_allow("1", "2")?.build()?;

            assert!(!m.is_isolated("1"));

            Ok(())
        }
    }

    mod state_count {
        use super::*;

        #[test]
        fn no_items_returns_0_items() -> Result<(), StateError> {
            let m = MachineBuilder::new().build()?;

            assert_eq!(m.state_count(), 0);

            Ok(())
        }

        #[test]
        fn transition_returns_2_items() -> Result<(), StateError> {
            let m = MachineBuilder::new().try_allow("2", "1")?.build()?;

            assert_eq!(m.state_count(), 2);

            Ok(())
        }

        #[test]
        fn try_state_returns_1_item() -> Result<(), StateError> {
            let m = MachineBuilder::new().try_state("1")?.build()?;

            assert_eq!(m.state_count(), 1);

            Ok(())
        }
    }
}
