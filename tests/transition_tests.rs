use statekit::{Machine, StateError};
use std::thread;

fn workflow_machine() -> Result<Machine, StateError> {
    Machine::builder()
        .try_allow("queued", "running")?
        .try_allow("running", "completed")?
        .try_allow("running", "failed")?
        .try_state("idle")?
        .build()
}

#[test]
fn validates_configured_workflow_transitions() -> Result<(), StateError> {
    let machine = workflow_machine()?;
    machine.validate_transition("queued", "running")?;
    machine.validate_transition("running", "completed")?;
    machine.validate_transition("running", "failed")?;

    Ok(())
}

#[test]
fn rejects_transition_not_defined_by_the_workflow() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    let result = machine.validate_transition("running", "invalid");

    assert!(matches!(
        result,
        Err(StateError::InvalidTransition {
            ref from,
            ref to
        }) if from == "running" && to == "invalid"
    ));

    Ok(())
}

#[test]
fn rejects_ambiguous_state_names() {
    let result = Machine::builder().try_allow("queued ", "running");

    assert!(
        matches!(result, Err(StateError::AmbiguousStateName { ref state }) if state ==  "queued " )
    );
}

#[test]
fn exposes_machine_structure_for_inspection() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    let mut sources: Vec<_> = machine.sources().collect();
    sources.sort();

    assert_eq!(sources, vec!["queued", "running"]);

    let targets: Vec<_> = machine.targets_from("queued").collect();

    assert_eq!(targets, vec!["running"]);

    let mut states: Vec<_> = machine.states().collect();
    states.sort();

    assert_eq!(
        states,
        vec!["completed", "failed", "idle", "queued", "running"]
    );

    let mut transitions: Vec<_> = machine
        .transitions()
        .map(|item| (item.source(), item.target()))
        .collect();
    transitions.sort();

    assert_eq!(
        transitions,
        vec![
            ("queued", "running"),
            ("running", "completed"),
            ("running", "failed")
        ]
    );

    Ok(())
}

#[test]
fn targets_from_unknown_state_returns_empty_iterator() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    let targets: Vec<_> = machine.targets_from("unknown").collect();

    assert!(targets.is_empty());

    Ok(())
}

#[test]
fn targets_from_target_only_state_returns_empty_iterator() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    assert!(machine.contains_state("completed"));

    let targets: Vec<_> = machine.targets_from("completed").collect();

    assert!(targets.is_empty());

    Ok(())
}

#[test]
fn rejects_whitespace_only_state_names() {
    let result = Machine::builder().try_allow(" \n\t", "running");

    assert!(matches!(result, Err(StateError::EmptyState)));
}

#[test]
fn terminal_states_report_correctly() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    assert!(machine.is_terminal("failed"));

    assert!(!machine.is_terminal("queued"));

    assert!(machine.is_terminal("idle"));

    Ok(())
}

#[test]
fn isolated_states_report_correctly() -> Result<(), StateError> {
    let machine = workflow_machine()?;

    assert!(!machine.is_isolated("failed"));

    assert!(!machine.is_isolated("queued"));

    assert!(machine.is_isolated("idle"));

    Ok(())
}

#[test]
fn instance_walks_the_machine() -> Result<(), StateError> {
    let machine = workflow_machine()?;
    let mut instance = machine.instance("queued")?;

    assert_eq!(instance.state(), "queued");

    instance.transition_to("running")?;
    assert_eq!(instance.state(), "running");

    instance.transition_to("completed")?;
    assert_eq!(instance.state(), "completed");

    assert!(instance.is_terminal());

    Ok(())
}

#[test]
fn independent_multi_threaded_instances() -> Result<(), StateError> {
    let machine = workflow_machine()?;
    let first = machine.instance("queued")?;
    let second = machine.instance("queued")?;

    let a = thread::spawn(move || {
        let mut instance = first;
        instance.transition_to("running")?;
        Ok::<_, StateError>(instance)
    });

    let b = thread::spawn(move || {
        let mut instance = second;
        instance.transition_to("running")?;
        instance.transition_to("completed")?;
        Ok::<_, StateError>(instance)
    });

    let first = a.join().unwrap()?;
    let second = b.join().unwrap()?;

    assert_eq!(first.state(), "running");
    assert_eq!(second.state(), "completed");

    Ok(())
}

#[test]
fn machine_can_be_built_from_runtime_owned_transitions() -> Result<(), StateError> {
    let mut builder = Machine::builder();

    {
        let transitions: Vec<(String, String)> = vec![
            (String::from("queued"), String::from("running")),
            (String::from("running"), String::from("completed")),
            (String::from("running"), String::from("failed")),
        ];

        for (source, target) in &transitions {
            builder = builder.try_allow(source, target)?;
        }
    }

    let machine = builder.build()?;

    assert_eq!(machine.transition_count(), 3);
    assert!(machine.can_transition("queued", "running"));
    assert!(machine.can_transition("running", "completed"));
    assert!(machine.can_transition("running", "failed"));
    assert!(!machine.can_transition("completed", "running"));

    Ok(())
}

#[test]
fn empty_builder_builds_valid_machine() -> Result<(), StateError> {
    let builder = Machine::builder();

    assert!(builder.is_empty());
        
    let machine = builder.build()?;

    assert_eq!(machine.transition_count(), 0);
    assert_eq!(machine.state_count(), 0);
    assert!(machine.is_empty());

    Ok(())
}
