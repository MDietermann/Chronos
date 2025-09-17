//! This module contains the rendering logic for the report generation view.

pub mod handler;

use crate::app_data::AppData;
use ratatui::{
    Frame,
    widgets::{Block, Borders, Paragraph},
};

/// Renders the report generation view.
///
/// This function displays the current status of the report generation
/// and the final output when available.
pub fn render(frame: &mut Frame, app_data: &mut AppData) {
    let text = if app_data.report_output.is_some() {
        app_data.report_output.as_deref().unwrap_or("No output")
    } else {
        app_data.report_status.as_str()
    };

    let paragraph = Paragraph::new(text).block(
        Block::default()
            .title("Report Generation")
            .borders(Borders::ALL),
    );

    frame.render_widget(paragraph, frame.area());
}
