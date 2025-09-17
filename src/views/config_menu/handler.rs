use crate::{action::AppAction, app_data::AppData};
use ratatui::crossterm::event;

pub fn handle_key_event(key: event::KeyEvent, app_data: &mut AppData) -> Option<AppAction> {
    if let Some(_editing_index) = app_data.editing_field {
        match key.code {
            event::KeyCode::Char(c) => {
                app_data.input_buffer.push(c);
            }
            event::KeyCode::Backspace => {
                app_data.input_buffer.pop();
            }
            event::KeyCode::Enter => {
                // Save the input buffer to the config
                if let Some(editing_index) = app_data.editing_field {
                    match editing_index {
                        0 => app_data.config.github_username = Some(app_data.input_buffer.clone()),
                        1 => app_data.config.github_email = Some(app_data.input_buffer.clone()),
                        2 => app_data.config.github_pat = Some(app_data.input_buffer.clone()),
                        3 => app_data.config.llm_model = Some(app_data.input_buffer.clone()),
                        4 => app_data.config.llm_api_key = Some(app_data.input_buffer.clone()),
                        _ => {}
                    }
                }
                app_data.config.save().unwrap(); // This should be handled more gracefully
                app_data.input_buffer.clear();
                app_data.editing_field = None;
            }
            event::KeyCode::Esc => {
                app_data.input_buffer.clear();
                app_data.editing_field = None;
            }
            _ => {}
        }
    } else {
        match key.code {
            event::KeyCode::Enter => {
                if let Some(selected) = app_data.list_state.selected() {
                    app_data.editing_field = Some(selected);
                }
            }
            event::KeyCode::Char('k') => {
                let i = match app_data.list_state.selected() {
                    Some(i) => {
                        if i == 0 {
                            4 // There are 5 items in the config menu
                        } else {
                            i - 1
                        }
                    }
                    None => 0,
                };
                app_data.list_state.select(Some(i));
            }
            event::KeyCode::Char('j') => {
                let i = match app_data.list_state.selected() {
                    Some(i) => {
                        if i >= 4 {
                            0
                        } else {
                            i + 1
                        }
                    }
                    None => 0,
                };
                app_data.list_state.select(Some(i));
            }
            _ => {}
        }
    }
    None
}
