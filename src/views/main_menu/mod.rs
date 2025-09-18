//! This module contains the logic for the main menu view.

pub mod handler;

use crate::{
    action::AppAction,
    app_data::AppData,
    components::menu_selection::{self, MenuItem},
    config::Config,
    ratatui_handler::state_machine::AppStates,
};
use ratatui::{widgets::ListState, Frame};

/// Initializes the `AppData` for the main menu.
///
/// This function creates the initial state of the application,
/// including the menu items and the initial application state.
pub fn init(event_tx: tokio::sync::mpsc::Sender<crate::action::AppEvent>) -> AppData {
    let item1 = MenuItem {
        text: "Generate Report".to_string(),
        opts: Box::new(|| AppAction::SwitchState(AppStates::ReportGeneration)),
    };
    let item2 = MenuItem {
        text: "Configuration".to_string(),
        opts: Box::new(|| AppAction::SwitchState(AppStates::ConfigMenu)),
    };
    let item3 = MenuItem {
        text: "Quit".to_string(),
        opts: Box::new(|| AppAction::Quit),
    };

    AppData {
        current_state: AppStates::MainMenu,
        input_buffer: String::new(),
        items: vec![item1, item2, item3],
        event_tx,
        list_state: ListState::default(),
        config: Config::load(),
        editing_field: None,
        report_status: "Idle".to_string(),
        report_output: None,
        report_cancellation_tx: None,
        report_task_handle: None,
        report_progress: 0.0,
        is_loading: false,
    }
}

/// Renders the main menu view.
///
/// This function displays the main menu using the `menu_selection` component.
pub fn render(frame: &mut Frame, view_state: &mut AppData) {
    menu_selection::new(frame, view_state, "Chronos - Main Menu".to_string());
}
