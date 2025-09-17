//! This module provides a reusable menu selection component.

use ratatui::{
    Frame,
    layout::Constraint,
    style::{Color, Style, Stylize},
    widgets::{Block, BorderType, HighlightSpacing, List, ListItem, Padding},
};

use crate::{action::AppAction, app_data::AppData, layout::center_container::center};

/// Represents a single item in a menu.
pub struct MenuItem {
    /// The text to display for the menu item.
    pub text: String,
    /// The action to perform when the menu item is selected.
    pub opts: Box<dyn Fn() -> AppAction>,
}

/// Creates a new menu selection view.
///
/// This function renders a centered list of menu items.
pub fn new(frame: &mut Frame, app_data: &mut AppData, title: String) {
    let width: u16 = (app_data.items.iter().map(|f| f.text.len()).max().unwrap() + 10) as u16;
    let height: u16 = (app_data.items.len() + 4) as u16;

    let list: List = List::new(app_data.items.iter().map(|x| {
        let value = x.text.clone();
        ListItem::from(value)
    }))
    .block(
        Block::bordered()
            .title(title)
            .title_alignment(ratatui::layout::Alignment::Center)
            .fg(Color::Green)
            .padding(Padding::uniform(1))
            .border_type(BorderType::Rounded),
    )
    .style(Style::new().green())
    .highlight_style(Style::default().fg(Color::Red))
    .highlight_symbol("-> ")
    .repeat_highlight_symbol(true)
    .highlight_spacing(HighlightSpacing::Always);

    let area = center(
        frame.area(),
        Constraint::Length(width),
        Constraint::Length(height),
    );

    frame.render_stateful_widget(list, area, &mut app_data.list_state);
}
