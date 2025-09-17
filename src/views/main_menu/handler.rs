use crate::{action::AppAction, app_data::AppData, ratatui_handler::state_machine::AppStates};
use ratatui::{crossterm::event, widgets::ListState};

pub fn handle_key_event(key: event::KeyEvent, app_data: &mut AppData) -> Option<AppAction> {
    match key.code {
        event::KeyCode::Enter => {
            if let Some(selected) = app_data.list_state.selected() {
                let app_action = (app_data.items[selected].opts)();
                match app_action {
                    AppAction::SwitchState(new_state) => {
                        if new_state == AppStates::ConfigMenu {
                            app_data.list_state = ListState::default();
                            app_data.list_state.select(Some(0));
                        } else if new_state == AppStates::ReportGeneration {
                            app_data.report_status = "Fetching data...".to_string();
                            app_data.report_output = None;
                            let (tx, rx) = tokio::sync::oneshot::channel();
                            let repo = app_data
                                .config
                                .github_username
                                .clone()
                                .unwrap_or_else(|| "Chronos".to_string());
                            let handle = tokio::spawn(async move {
                                let result = crate::github_api::collect_github_data(repo, rx).await;
                                // Format the output here
                                match result {
                                    Ok(commits_map) => {
                                        let mut output_str = String::new();
                                        output_str.push_str(&format!(
                                            "Total branches: {}
",
                                            commits_map.len()
                                        ));
                                        for (branch_name, commits) in commits_map {
                                            output_str.push_str(&format!(
                                                "  Branch '{}': {} commits
",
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
                        return Some(app_action);
                    }
                    _ => return Some(app_action),
                }
            }
        }
        event::KeyCode::Char('k') => {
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
        event::KeyCode::Char('j') => {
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
        _ => {} // This is a comment, not code that needs escaping.
    }
    None
}
