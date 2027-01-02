//! fhewasm.
//!
//! Part of the fhewasm open-source project maintained by
//! Lattix Technologies Corp.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

/// Stable lifecycle states for a browser FHE client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    /// The client has been constructed but not initialized.
    Created,
    /// The client is initialized and available.
    Ready,
    /// The client is restarting and cannot accept work.
    Restarting,
    /// The client has been closed.
    Closed,
    /// The client entered a terminal failure state.
    Failed,
}

/// Actions supported by the client lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleAction {
    /// Initialize the client.
    Create,
    /// Mark initialization or restart complete.
    Ready,
    /// Begin a restart.
    Restart,
    /// Shut the client down.
    Close,
    /// Record an unrecoverable failure.
    Fail,
}

/// A lifecycle transition was not permitted by the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifecycleTransitionError {
    /// The state at which the invalid action was attempted.
    pub from: LifecycleState,
    /// The action that was rejected.
    pub action: LifecycleAction,
}

impl fmt::Display for LifecycleTransitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid lifecycle transition: {:?} cannot accept {:?}",
            self.from, self.action
        )
    }
}

impl std::error::Error for LifecycleTransitionError {}

/// Explicit lifecycle state machine for a browser FHE client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifecycleStateMachine {
    state: LifecycleState,
}

impl LifecycleStateMachine {
    /// Creates a lifecycle in the `Created` state.
    pub fn new() -> Self {
        Self {
            state: LifecycleState::Created,
        }
    }

    /// Returns the current lifecycle state.
    pub fn state(&self) -> LifecycleState {
        self.state
    }

    /// Attempts one explicit lifecycle transition.
    pub fn transition(
        &mut self,
        action: LifecycleAction,
    ) -> Result<LifecycleState, LifecycleTransitionError> {
        let allowed = matches!(
            (self.state, action),
            (LifecycleState::Created, LifecycleAction::Create)
                | (LifecycleState::Created, LifecycleAction::Close)
                | (LifecycleState::Created, LifecycleAction::Fail)
                | (LifecycleState::Ready, LifecycleAction::Restart)
                | (LifecycleState::Ready, LifecycleAction::Close)
                | (LifecycleState::Ready, LifecycleAction::Fail)
                | (LifecycleState::Restarting, LifecycleAction::Ready)
                | (LifecycleState::Restarting, LifecycleAction::Close)
                | (LifecycleState::Restarting, LifecycleAction::Fail)
                | (LifecycleState::Failed, LifecycleAction::Close)
        );

        if !allowed {
            return Err(LifecycleTransitionError {
                from: self.state,
                action,
            });
        }

        self.state = match action {
            LifecycleAction::Create => LifecycleState::Ready,
            LifecycleAction::Ready => LifecycleState::Ready,
            LifecycleAction::Restart => LifecycleState::Restarting,
            LifecycleAction::Close => LifecycleState::Closed,
            LifecycleAction::Fail => LifecycleState::Failed,
        };
        Ok(self.state)
    }
}

impl Default for LifecycleStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{LifecycleAction, LifecycleState, LifecycleStateMachine, LifecycleTransitionError};

    #[test]
    fn valid_create_and_close_transitions() {
        let mut lifecycle = LifecycleStateMachine::new();
        assert_eq!(lifecycle.state(), LifecycleState::Created);
        assert_eq!(
            lifecycle.transition(LifecycleAction::Create),
            Ok(LifecycleState::Ready)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Ready);
        assert_eq!(
            lifecycle.transition(LifecycleAction::Close),
            Ok(LifecycleState::Closed)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Closed);
    }

    #[test]
    fn invalid_transition_is_typed() {
        let mut lifecycle = LifecycleStateMachine::new();
        assert_eq!(
            lifecycle.transition(LifecycleAction::Ready),
            Err(LifecycleTransitionError {
                from: LifecycleState::Created,
                action: LifecycleAction::Ready,
            })
        );
    }

    #[test]
    fn restart_cycle_is_explicit() {
        let mut lifecycle = LifecycleStateMachine::new();
        assert_eq!(
            lifecycle.transition(LifecycleAction::Create),
            Ok(LifecycleState::Ready)
        );
        assert_eq!(
            lifecycle.transition(LifecycleAction::Restart),
            Ok(LifecycleState::Restarting)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Restarting);
        assert_eq!(
            lifecycle.transition(LifecycleAction::Ready),
            Ok(LifecycleState::Ready)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Ready);
    }

    #[test]
    fn failed_and_closed_states_reject_recovery() {
        let mut failed = LifecycleStateMachine::new();
        assert_eq!(
            failed.transition(LifecycleAction::Create),
            Ok(LifecycleState::Ready)
        );
        assert_eq!(
            failed.transition(LifecycleAction::Fail),
            Ok(LifecycleState::Failed)
        );
        assert!(failed.transition(LifecycleAction::Restart).is_err());
        assert!(failed.transition(LifecycleAction::Ready).is_err());

        let mut closed = LifecycleStateMachine::new();
        assert_eq!(
            closed.transition(LifecycleAction::Close),
            Ok(LifecycleState::Closed)
        );
        assert!(closed.transition(LifecycleAction::Create).is_err());
        assert!(closed.transition(LifecycleAction::Restart).is_err());
    }

    #[test]
    fn failed_client_can_only_close() {
        let mut lifecycle = LifecycleStateMachine::new();
        assert_eq!(
            lifecycle.transition(LifecycleAction::Create),
            Ok(LifecycleState::Ready)
        );
        assert_eq!(
            lifecycle.transition(LifecycleAction::Fail),
            Ok(LifecycleState::Failed)
        );
        assert_eq!(
            lifecycle.transition(LifecycleAction::Close),
            Ok(LifecycleState::Closed)
        );
        assert_eq!(lifecycle.state(), LifecycleState::Closed);
    }
}
