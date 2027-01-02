#![deny(missing_docs)]

//! # Statekit
//!
//! A lightweight, immutable state-machine data structure for validation,
//! inspection, and traversal.
//!
//! Statekit separates the definition of permitted state relationships from
//! the application logic that consumes them.
//!
//! A machine definition consists of a set of logical states and a set of
//! permitted directed transitions. Definitions can be constructed
//! programmatically or from data supplied at runtime.
//!
//! Statekit supports three primary capabilities:
//!
//! - **Validation:** Determine whether a directed transition is permitted.
//! - **Inspection:** Query states, transitions, and structural properties.
//! - **Traversal:** Maintain independent traversal state over a shared,
//!   immutable machine definition.
//!
//! Use a [`MachineBuilder`] to register states and transitions, then build an
//! immutable [`Machine`]. A machine can be queried directly or shared by
//! multiple [`MachineInstance`] values that maintain independent traversal state.
//!
//! # Examples
//!
//! ```
//! use statekit::{Machine, StateError};
//!
//! fn main() -> Result<(), StateError> {
//!     let machine = Machine::builder()
//!         .try_allow("queued", "running")?
//!         .try_allow("running", "running")?
//!         .try_allow("running", "completed")?
//!         .try_state("manual-review")?
//!         .build()?;
//!
//!     // Validation: direct transition membership.
//!     machine.validate_transition("queued", "running")?;
//!     assert!(!machine.can_transition("queued", "completed"));
//!
//!     // Inspection: membership and structural properties.
//!     assert_eq!(machine.state_count(), 4);
//!     assert_eq!(machine.transition_count(), 3);
//!     assert!(machine.is_isolated("manual-review"));
//!     assert!(machine.is_terminal("completed"));
//!
//!     for transition in machine.transitions() {
//!         println!("{} -> {}", transition.source(), transition.target());
//!     }
//!
//!     // Traversal: independent mutable state over the shared definition.
//!     let mut instance = machine.instance("queued")?;
//!     instance.transition_to("running")?;
//!     instance.transition_to("running")?;
//!     assert_eq!(instance.state(), "running");
//!     assert!(instance.can_transition_to("completed"));
//!
//!     Ok(())
//! }
//! ```
//!
//! # Structural and behavioral guarantees
//!
//! - Constructed machine definitions are immutable.
//! - States may exist independently of transitions; every transition endpoint
//!   belongs to the machine's state set.
//! - Empty definitions, self transitions, and cycles are permitted.
//! - Duplicate logical states and directed transitions are represented only once.
//! - State names are case-sensitive, must contain at least one non-whitespace
//!   character, and must not begin or end with Unicode whitespace.
//! - State names are matched exactly, without normalization or trimming.
//! - A member state is terminal when it has no outgoing transitions and
//!   isolated when it has no incoming or outgoing transitions. Unknown states
//!   are neither terminal nor isolated.
//! - Instances must be initialized with an existing state and may traverse only
//!   direct transitions belonging to the machine definition.
//! - Failed transitions leave instances unchanged, and instances sharing a
//!   machine definition maintain independent traversal state.
//! - Machine equality reflects logical state and transition membership.
//!   Instance equality also includes the current logical state.
//!
//! # Architectural boundaries
//!
//! Statekit provides structural state-machine capabilities without defining
//! application-specific execution semantics, events, actions, guards,
//! scheduling, or persistence. It can serve as a building block for larger
//! systems without becoming an execution engine or a policy engine.
//!
//! # Additional documentation
//!
//! See the project README for use cases and links to the Project Core,
//! specification, migration guide, changelog, and benchmark documentation.
mod builder;
mod error;
mod instance;
mod machine;
mod transition;

mod inner;
mod registry;
mod state_name;
mod transitions;

pub use builder::MachineBuilder;
pub use error::StateError;
pub use instance::MachineInstance;
pub use machine::Machine;
pub use transition::Transition;

pub(crate) use inner::MachineInner;
pub(crate) use registry::StateRegistry;
pub(crate) use state_name::StateName;
pub(crate) use transitions::Transitions;
