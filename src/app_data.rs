//! This module defines the main data structure for the application.

use crate::components::menu_selection::MenuItem;
use crate::config::Config;
use crate::ratatui_handler::state_machine::AppStates;
use ratatui::widgets::ListState;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// Represents the application's state.
///
/// This struct holds all the data that needs to be persisted across frames.
use crate::action::AppEvent;
use tokio::sync::mpsc;

pub struct AppData {
    pub event_tx: mpsc::Sender<AppEvent>,
    /// The list of menu items currently displayed.
    pub items: Vec<MenuItem>,
    /// The state of the list widget.
    pub list_state: ListState,
    /// The current state of the application.
    pub current_state: AppStates,
    /// A buffer for text input.
    pub input_buffer: String,
    /// The application configuration.
    pub config: Config,
    /// The index of the field currently being edited in the config menu.
    pub editing_field: Option<usize>,
    /// The current status of the report generation.
    pub report_status: String,
    /// The output of the report generation.
    pub report_output: Option<String>,
    pub report_progress: f64,
    /// Sender for the report generation cancellation signal.
    pub report_cancellation_tx: Option<oneshot::Sender<()>>,
    /// Handle to the spawned report generation task.
    pub report_task_handle:
        Option<JoinHandle<Result<String, Box<dyn std::error::Error + Send + Sync>>>>,
    /// Indicates if a GitHub operation is currently in progress.
    pub is_loading: bool,
}
