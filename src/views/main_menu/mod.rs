//! This module contains the logic for the main menu view.

pub mod handler;

use crate::action::AppAction;
use crate::config::Config;
use ratatui::{Frame, widgets::ListState};

use crate::{
    app_data::AppData,
    components::menu_selection::{self, MenuItem},
    ratatui_handler::state_machine::AppStates,
};

/// Initializes the `AppData` for the main menu.
///
/// This function creates the initial state of the application,
/// including the menu items and the initial application state.
pub fn init() -> AppData {
    AppData {
        current_state: AppStates::MainMenu,
        input_buffer: String::new(),
        items: vec![
            MenuItem {
                text: "Generate Report".to_string(),
                opts: Box::new(|| AppAction::SwitchState(AppStates::ReportGeneration)),
            },
            MenuItem {
                text: "Change Configurations".to_string(),
                opts: Box::new(|| AppAction::SwitchState(AppStates::ConfigMenu)),
            },
            MenuItem {
                text: "Show Help".to_string(),
                opts: Box::new(|| AppAction::NoOp),
            },
            MenuItem {
                text: "Exit".to_string(),
                opts: Box::new(|| AppAction::Quit),
            },
        ],
        list_state: ListState::default(),
        config: Config::load(),
        editing_field: None,
        report_status: "Idle".to_string(),
        report_output: None,
        report_cancellation_tx: None,
        report_task_handle: None,
        is_loading: false,
    }
}

/// Renders the main menu view.
///
/// This function displays the main menu using the `menu_selection` component.
pub fn render(frame: &mut Frame, view_state: &mut AppData) {
    menu_selection::new(frame, view_state, "Chronos - Main Menu".to_string());
}
