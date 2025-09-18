//! This module defines the actions that can be triggered by the user.

use crate::ratatui_handler::state_machine::AppStates;

/// Represents the possible actions that can be triggered by the user.
///
/// These actions are returned by the `opts` function of a `MenuItem`.
/// The main loop then matches on the action and performs the corresponding operation.
#[derive(Clone)]
pub enum AppAction {
    /// Quit the application.
    Quit,
    /// Do nothing.
    NoOp,
    Select,
    /// Switch to a different application state.
    SwitchState(AppStates),
}

/// Represents events that can be sent to the main application loop.
#[derive(Clone)]
pub enum AppEvent {
    /// An action triggered by the user.
    #[allow(dead_code)]
    Action(AppAction),
    /// Indicates that a loading operation has started.
    StartLoading,
    /// Indicates that a loading operation has stopped.
    StopLoading,
    Progress(f64),
}
