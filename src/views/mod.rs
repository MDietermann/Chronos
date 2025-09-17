//! This module contains the different views of the application.

use ratatui::{Frame,
    widgets::{Block, Borders, Paragraph},
    layout::{Alignment, Constraint, Layout},
    style::{Style, Color, Modifier},
};

use crate::{app_data::AppData, ratatui_handler::state_machine::AppStates};

pub mod config_menu;
pub mod main_menu;
pub mod report_view;

/// Displays the appropriate view based on the application state.
///
/// This function acts as a router, calling the render function
/// of the correct view based on the `current_state` of the `AppData`.
pub fn display_view(frame: &mut Frame, app_data: &mut AppData) {
    if app_data.is_loading {
        let size = frame.size();
        let chunks = Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints(
                [
                    Constraint::Percentage(45),
                    Constraint::Length(3),
                    Constraint::Percentage(45),
                ]
                .as_ref(),
            )
            .split(size);

        let loading_block = Block::default()
            .title("Loading")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::Yellow));
        let loading_text = Paragraph::new("Please wait...")
            .block(loading_block)
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD));
        frame.render_widget(loading_text, chunks[1]);
    } else {
        match app_data.current_state {
            AppStates::MainMenu => {
                main_menu::render(frame, app_data);
            }
            AppStates::ConfigMenu => {
                config_menu::render(frame, app_data);
            }
            AppStates::ReportGeneration => {
                report_view::render(frame, app_data);
            }
            AppStates::HelpMenu => {}
            AppStates::Quit => {}
        }
    }
}
