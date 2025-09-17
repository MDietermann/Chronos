//! This module defines the state machine for the application.

/// Represents the different states that the application can be in.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum AppStates {
    /// The main menu view.
    #[default]
    MainMenu,
    /// The report generation view.
    ReportGeneration,
    /// The configuration menu view.
    ConfigMenu,
    /// The help menu view.
    HelpMenu,
    /// The state for quitting the application.
    Quit,
}
