use crate::action::AppEvent;
use crate::{
    action::AppAction, app_data::AppData, keymapping, ratatui_handler::state_machine::AppStates,
};
use color_eyre::eyre::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::ListState;

pub async fn handle_input(
    app_data: &mut AppData,
    key_mappings: &std::collections::HashMap<AppStates, Vec<keymapping::mapping::KeyMap>>,
) -> Result<Option<AppAction>> {
    if let Ok(Event::Key(key)) = event::read() {
        let app_action = keymapping::mapping::eval_event(key, app_data.current_state, key_mappings);
        match app_action {
            AppAction::Quit => return Ok(Some(AppAction::Quit)),
            AppAction::Select => {
                if app_data.current_state == AppStates::MainMenu
                    && let Some(selected) = app_data.list_state.selected()
                {
                    let action = (app_data.items[selected].opts)();
                    match action {
                        AppAction::SwitchState(new_state) => {
                            app_data.current_state = new_state;
                            if new_state == AppStates::ConfigMenu {
                                app_data.list_state = ListState::default();
                                app_data.list_state.select(Some(0));
                            } else if new_state == AppStates::ReportGeneration {
                                app_data.report_status = "Fetching data...".to_string();
                                app_data.report_output = None;
                                let (tx, rx) = tokio::sync::oneshot::channel();
                                let (progress_tx, mut progress_rx) =
                                    tokio::sync::mpsc::channel::<f64>(100);
                                let repo = app_data
                                    .config
                                    .github_username
                                    .clone()
                                    .unwrap_or_else(|| "Chronos".to_string());
                                let event_tx = app_data.event_tx.clone();
                                tokio::spawn(async move {
                                    while let Some(progress) = progress_rx.recv().await {
                                        if let Err(e) =
                                            event_tx.send(AppEvent::Progress(progress)).await
                                        {
                                            eprintln!("Failed to send progress update: {}", e);
                                        }
                                    }
                                });
                                let event_tx_clone = app_data.event_tx.clone();
                                let handle = tokio::spawn(async move {
                                    let result = crate::github_api::collect_github_data_tui(
                                        repo,
                                        rx,
                                        event_tx_clone,
                                        progress_tx,
                                    )
                                    .await;
                                    match result {
                                        Ok(commits_map) => {
                                            let mut output_str = String::new();
                                            output_str.push_str(&format!(
                                                "Total branches: {}\n",
                                                commits_map.len()
                                            ));
                                            for (branch_name, commits) in commits_map {
                                                output_str.push_str(&format!(
                                                    "  Branch '{}': {} commits\n",
                                                    branch_name,
                                                    commits.len()
                                                ));
                                            }
                                            Ok(output_str)
                                        }
                                        Err(e) => Err(e),
                                    }
                                });
                                app_data.report_cancellation_tx = Some(tx);
                                app_data.report_task_handle = Some(handle);
                            }
                        }
                        _ => return Ok(Some(action)),
                    }
                }
            }
            AppAction::NoOp => {
                handle_noop_action(app_data, key.code).await?;
            }
            AppAction::SwitchState(new_state) => {
                app_data.current_state = new_state;
                if new_state == AppStates::ConfigMenu {
                    app_data.list_state = ListState::default();
                    app_data.list_state.select(Some(0));
                }
            }
        }
    }
    Ok(None)
}

async fn handle_noop_action(app_data: &mut AppData, key_code: KeyCode) -> Result<()> {
    match app_data.current_state {
        AppStates::MainMenu => handle_main_menu_input(app_data, key_code).await?,
        AppStates::ConfigMenu => handle_config_menu_input(app_data, key_code),
        AppStates::ReportGeneration => handle_report_generation_input(app_data, key_code),
    }
    Ok(())
}

async fn handle_main_menu_input(app_data: &mut AppData, key_code: KeyCode) -> Result<()> {
    match key_code {
        KeyCode::Char('k') => {
            let i = match app_data.list_state.selected() {
                Some(i) => {
                    if i == 0 {
                        app_data.items.len() - 1
                    } else {
                        i - 1
                    }
                }
                None => 0,
            };
            app_data.list_state.select(Some(i));
        }
        KeyCode::Char('j') => {
            let i = match app_data.list_state.selected() {
                Some(i) => {
                    if i >= app_data.items.len() - 1 {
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
    Ok(())
}

fn handle_config_menu_input(app_data: &mut AppData, key_code: KeyCode) {
    if let Some(editing_index) = app_data.editing_field {
        match key_code {
            KeyCode::Char(c) => {
                app_data.input_buffer.push(c);
            }
            KeyCode::Backspace => {
                app_data.input_buffer.pop();
            }
            KeyCode::Enter => {
                match editing_index {
                    0 => app_data.config.github_username = Some(app_data.input_buffer.clone()),
                    1 => app_data.config.github_email = Some(app_data.input_buffer.clone()),
                    2 => app_data.config.github_pat = Some(app_data.input_buffer.clone()),
                    3 => app_data.config.llm_model = Some(app_data.input_buffer.clone()),
                    4 => app_data.config.llm_api_key = Some(app_data.input_buffer.clone()),
                    _ => {}
                }
                app_data.config.save().unwrap(); // This should be handled more gracefully
                app_data.input_buffer.clear();
                app_data.editing_field = None;
            }
            KeyCode::Esc => {
                app_data.input_buffer.clear();
                app_data.editing_field = None;
            }
            _ => {}
        }
    } else {
        match key_code {
            KeyCode::Enter => {
                if let Some(selected) = app_data.list_state.selected() {
                    app_data.editing_field = Some(selected);
                }
            }
            KeyCode::Char('k') => {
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
            KeyCode::Char('j') => {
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
}

fn handle_report_generation_input(app_data: &mut AppData, key_code: KeyCode) {
    match key_code {
        KeyCode::Enter => {
            if let Some(tx) = app_data.report_cancellation_tx.take() {
                let _ = tx.send(()); // Send cancellation signal
                app_data.report_status = "Cancelled".to_string();
            }
            app_data.current_state = AppStates::MainMenu;
        }
        _ => {}
    }
}
