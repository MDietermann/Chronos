use crate::{action::AppAction, app_data::AppData};
use ratatui::crossterm::event;

pub fn handle_key_event(_key: event::KeyEvent, _app_data: &mut AppData) -> Option<AppAction> {
    // For now, this handler does nothing and returns None.
    // Implement specific key handling logic for the report view here.
    None
}
