//! The main entry point of the Chronos application.

// These are the modules that make up the application.
mod action;
mod app_data;
mod cli;
mod components;
mod config;
mod github_api;
mod keymapping;
mod layout;
mod ratatui_handler;
mod views;

use crate::action::{AppAction, AppEvent};
use crate::app_data::AppData;
use color_eyre::eyre::Result;
use dotenv::dotenv;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event},
    widgets::ListState,
};

use crate::ratatui_handler::state_machine::AppStates;

/// The main function of the application.
///
/// This function initializes the application, sets up the terminal,
/// and runs the main application loop.
#[tokio::main]
async fn main() -> Result<()> {
    // Load environment variables from a .env file.
    dotenv().ok();
    //helper::cli_header(format!("CHRONOS REPORT GENERATION"));

    // Install the color_eyre hook for better error messages.
    color_eyre::install()?;

    // Initialize the application data.
    let mut app_data = views::main_menu::init();
    app_data.list_state.select(Some(0));

    let (_event_tx, event_rx) = tokio::sync::mpsc::channel::<AppEvent>(100);

    // Initialize the terminal.
    let terminal = ratatui::init();
    // Run the main application loop.
    let result = run(terminal, &mut app_data, event_rx).await;

    //let cli = Cli::parse();
    //read_command(cli).await;

    // Restore the terminal to its original state.
    ratatui::restore();
    result
}

/// The main application loop.
///
/// This function handles rendering the UI and processing user input.
async fn run(mut terminal: DefaultTerminal, app_data: &mut AppData, event_rx: tokio::sync::mpsc::Receiver<AppEvent>) -> Result<()> {
    let key_mappings = keymapping::mapping::init();
    loop {
        // Rendering
        let _ = terminal.draw(|f| render(f, app_data));

        // Input Handling
        tokio::select! {
            event = tokio::task::spawn_blocking(event::read) => {
                if let Ok(Ok(Event::Key(key))) = event {
                    let app_action =
                        keymapping::mapping::eval_event(key, app_data.current_state, &key_mappings);
                    match AppEvent::Action(app_action) {
                        AppEvent::Action(AppAction::Quit) => {
                            return Ok(());
                        }
                        AppEvent::Action(AppAction::NoOp) => {
                            match app_data.current_state {
                                AppStates::MainMenu => {
                                    match key.code {
                                        event::KeyCode::Enter => {
                                            if let Some(selected) = app_data.list_state.selected() {
                                                let app_action = (app_data.items[selected].opts)();
                                                match AppEvent::Action(app_action) {
                                                    AppEvent::Action(AppAction::Quit) => {
                                                        break;
                                                    }
                                                    AppEvent::Action(AppAction::NoOp) => {}
                                                    AppEvent::Action(AppAction::SwitchState(new_state)) => {
                                                        app_data.current_state = new_state;
                                                        if new_state == AppStates::ConfigMenu {
                                                            app_data.list_state = ListState::default();
                                                            app_data.list_state.select(Some(0));
                                                        } else if new_state == AppStates::ReportGeneration {
                                                            app_data.report_status =
                                                                "Fetching data...".to_string();
                                                            app_data.report_output = None;
                                                            let (tx, rx) = tokio::sync::oneshot::channel();
                                                            let repo = app_data
                                                                .config
                                                                .github_username
                                                                .clone()
                                                                .unwrap_or_else(|| "Chronos".to_string()); // Use configured username or default
                                                            let event_tx_for_spawn = event_tx.clone();
                                                            let handle = tokio::spawn(async move {
                                                                let result =
                                                                    github_api::collect_github_data(
                                                                        repo, rx,
                                                                    )
                                                                    .await;
                                                                // Format the output here
                                                                match result {
                                                                    Ok(commits_map) => {
                                                                        let mut output_str = String::new();
                                                                        output_str.push_str(&format!(
                                                                            "Total branches: {}\n",
                                                                            commits_map.len()
                                                                        ));
                                                                        for (branch_name, commits) in
                                                                            commits_map
                                                                        {
                                                                            output_str.push_str(&format!("  Branch \'{{}}\\\': {} commits\n", branch_name, commits.len()));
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
                                            _ => {}
                                        }
                                    }
                                    AppStates::ConfigMenu => {
                                        if let Some(editing_index) = app_data.editing_field {
                                            match key.code {
                                                event::KeyCode::Char(c) => {
                                                    app_data.input_buffer.push(c);
                                                }
                                                event::KeyCode::Backspace => {
                                                    app_data.input_buffer.pop();
                                                }
                                                event::KeyCode::Enter => {
                                                    // Save the input buffer to the config
                                                    match editing_index {
                                                        0 => {
                                                            app_data.config.github_username =
                                                                Some(app_data.input_buffer.clone())
                                                        }
                                                        1 => {
                                                            app_data.config.github_email =
                                                                Some(app_data.input_buffer.clone())
                                                        }
                                                        2 => {
                                                            app_data.config.github_pat =
                                                                Some(app_data.input_buffer.clone())
                                                        }
                                                        3 => {
                                                            app_data.config.llm_model =
                                                                Some(app_data.input_buffer.clone())
                                                        }
                                                        4 => {
                                                            app_data.config.llm_api_key =
                                                                Some(app_data.input_buffer.clone())
                                                        }
                                                        _ => {}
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
                                    }
                                    AppStates::ReportGeneration => {
                                        match key.code {
                                            event::KeyCode::Enter => {
                                                if let Some(tx) = app_data.report_cancellation_tx.take() {
                                                    let _ = tx.send(()); // Send cancellation signal
                                                    app_data.report_status = "Cancelled".to_string();
                                                }
                                                app_data.current_state = AppStates::MainMenu;
                                            }
                                            _ => {}
                                        }
                                    }
                                    _ => {}
                                }
                            }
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
            }
            Some(event) = event_rx.recv() => {
                match event {
                    AppEvent::StartLoading => {
                        app_data.is_loading = true;
                    }
                    AppEvent::StopLoading => {
                        app_data.is_loading = false;
                    }
                    AppEvent::Action(action) => {
                        match action {
                            AppAction::Quit => {
                                return Ok(());
                            }
                            AppAction::NoOp => {}
                            AppAction::SwitchState(new_state) => {
                                app_data.current_state = new_state;
                                if new_state == AppStates::ConfigMenu {
                                    app_data.list_state = ListState::default();
                                    app_data.list_state.select(Some(0));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

/// Renders the UI for the application.
///
/// This function delegates the rendering to the appropriate view based on the current application state.
fn render(frame: &mut Frame, app_data: &mut AppData) {
    views::display_view(frame, app_data);
}

/// A test function.
fn test() {
    return;
}
