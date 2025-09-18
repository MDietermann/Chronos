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
use ratatui::{DefaultTerminal, Frame};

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
    let (event_tx, event_rx) = tokio::sync::mpsc::channel::<AppEvent>(100);
    let mut app_data = views::main_menu::init(event_tx.clone());

    // Initialize the terminal.
    let terminal = ratatui::init();
    // Run the main application loop.
    let result = run(terminal, &mut app_data, event_rx).await;

    // Restore the terminal to its original state.
    ratatui::restore();
    result
}

/// The main application loop.
///
/// This function handles rendering the UI and processing user input.
async fn run(
    mut terminal: DefaultTerminal,
    app_data: &mut AppData,
    mut event_rx: tokio::sync::mpsc::Receiver<AppEvent>,
) -> Result<()> {
    let key_mappings = keymapping::mapping::init();
    loop {
        // Rendering
        let _ = terminal.draw(|f| render(f, app_data));

        // Input Handling
        tokio::select! {
            result = ratatui_handler::handler::handle_input(app_data, &key_mappings) => {
                if let Ok(Some(AppAction::Quit)) = result {
                    return Ok(());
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
                    AppEvent::Progress(progress) => {
                        app_data.report_progress = progress;
                    }
                    AppEvent::Action(action) => {
                        if let AppAction::Quit = action {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
}

/// Renders the UI for the application.
///
/// This function delegates the rendering to the appropriate view based on the current application state.
fn render(frame: &mut Frame, app_data: &mut AppData) {
    views::display_view(frame, app_data);
}
