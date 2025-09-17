//! This module handles the Ratatui-specific logic.

pub mod state_machine;

use crate::{
    app_data::AppData,
    views,
};
use color_eyre::eyre::Result;
use ratatui::{DefaultTerminal, Frame};

pub fn setup_terminal() -> Result<DefaultTerminal> {
    let terminal = ratatui::init();
    Ok(terminal)
}

pub fn restore_terminal() {
    ratatui::restore();
}

/// Renders the UI for the application.
///
/// This function delegates the rendering to the appropriate view based on the current application state.
fn render(frame: &mut Frame, app_data: &mut AppData) {
    views::display_view(frame, app_data);
}
