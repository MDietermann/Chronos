//! This module contains the rendering logic for the configuration menu.

pub mod handler;

use crate::app_data::AppData;
use crate::layout::center_container::center;
use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph},
};

/// Renders the configuration menu view.
///
/// This function displays a list of configuration options.
/// If a field is being edited, it renders a modal on top of the list for text input.
pub fn render(frame: &mut Frame, app_data: &mut AppData) {
    let items = vec![
        ListItem::new(format!(
            "Github Username: {}",
            app_data
                .config
                .github_username
                .as_deref()
                .unwrap_or("Not set")
        )),
        ListItem::new(format!(
            "Github Email: {}",
            app_data.config.github_email.as_deref().unwrap_or("Not set")
        )),
        ListItem::new(format!(
            "Github PAT: {}",
            app_data.config.github_pat.as_deref().unwrap_or("Not set")
        )),
        ListItem::new(format!(
            "LLM Model: {}",
            app_data.config.llm_model.as_deref().unwrap_or("Not set")
        )),
        ListItem::new(format!(
            "LLM API Key: {}",
            app_data.config.llm_api_key.as_deref().unwrap_or("Not set")
        )),
    ];

    let list = List::new(items)
        .block(
            Block::default()
                .title("Configuration")
                .borders(Borders::ALL)
                .fg(Color::Green),
        )
        .style(Style::new().green())
        .highlight_style(Style::default().fg(Color::Red))
        .highlight_symbol("-> ");

    frame.render_stateful_widget(list, frame.area(), &mut app_data.list_state);

    if let Some(editing_index) = app_data.editing_field {
        let title = format!("Editing field {}", editing_index);
        let area = center(
            frame.area(),
            Constraint::Percentage(50),
            Constraint::Length(3),
        );
        let input = Paragraph::new(app_data.input_buffer.as_str()).block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .fg(Color::Green),
        );
        frame.render_widget(Clear, area);
        frame.render_widget(input, area);
    }
}
