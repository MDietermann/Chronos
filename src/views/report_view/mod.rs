//! This module contains the rendering logic for the report generation view.

pub mod handler;

use crate::app_data::AppData;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge, Paragraph},
};

/// Renders the report generation view.
///
/// This function displays the current status of the report generation
/// and the final output when available.
pub fn render(frame: &mut ratatui::Frame, app_data: &mut AppData) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Percentage(10), Constraint::Percentage(90)].as_ref())
        .split(frame.area());

    let gauge = Gauge::default()
        .block(Block::default().title("Progress").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Green))
        .percent((app_data.report_progress * 100.0) as u16);

    frame.render_widget(gauge, chunks[0]);

    let output = app_data
        .report_output
        .as_deref()
        .unwrap_or("Generating report...");
    let paragraph = Paragraph::new(output)
        .block(Block::default().title("Report").borders(Borders::ALL));
    frame.render_widget(paragraph, chunks[1]);
}
