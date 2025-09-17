mod cli;
mod components;
mod github_api;
mod ollama;
mod ratatui_handler;

use color_eyre::eyre::Result;
use dotenv::dotenv;
use ratatui::{
    crossterm::event::{self, Event},
    widgets::{List, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use std::io::Write;

use crate::ollama::generate_text;
use crate::ratatui_handler::list::render_list;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    //helper::cli_header(format!("CHRONOS REPORT GENERATION"));

    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal);

    //let cli = Cli::parse();
    //read_command(cli).await;
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        // Rendering
        let _ = terminal.draw(render);
        // Input Handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Backspace => todo!(),
                event::KeyCode::Enter => todo!(),
                event::KeyCode::Left => todo!(),
                event::KeyCode::Right => todo!(),
                event::KeyCode::Up => todo!(),
                event::KeyCode::Down => todo!(),
                event::KeyCode::Home => todo!(),
                event::KeyCode::End => todo!(),
                event::KeyCode::PageUp => todo!(),
                event::KeyCode::PageDown => todo!(),
                event::KeyCode::Tab => todo!(),
                event::KeyCode::BackTab => todo!(),
                event::KeyCode::Delete => todo!(),
                event::KeyCode::Insert => todo!(),
                event::KeyCode::F(_) => todo!(),
                event::KeyCode::Char(_) => todo!(),
                event::KeyCode::Null => todo!(),
                event::KeyCode::Esc => {
                    break;
                }
                event::KeyCode::CapsLock => todo!(),
                event::KeyCode::ScrollLock => todo!(),
                event::KeyCode::NumLock => todo!(),
                event::KeyCode::PrintScreen => todo!(),
                event::KeyCode::Pause => todo!(),
                event::KeyCode::Menu => todo!(),
                event::KeyCode::KeypadBegin => todo!(),
                event::KeyCode::Media(media_key_code) => todo!(),
                event::KeyCode::Modifier(modifier_key_code) => todo!(),
            }
        }
    }

    Ok(())
}

fn render(frame: &mut Frame) {
    let list_items: Vec<String> = vec![
        ("Item 1".to_string()),
        ("Item 2".to_string()),
        ("Item 3".to_string()),
    ];

    Paragraph::new("Chronos Report Generator").render(frame.area(), frame.buffer_mut());
    let list_widget: List = render_list(list_items, "Selection".to_string());
    frame.render_widget(list_widget, frame.area());
}

async fn create_log(content: String, repo: String) -> std::io::Result<()> {
    let ollama_response = generate_text(&content).await;
    match ollama_response {
        Ok(response) => {
            let log_file_name = format!("{}_log.md", repo);
            let mut log_file = std::fs::File::create(log_file_name.clone())?;
            log_file.write_all(response.as_bytes())?;
            println!("Log file '{}' created successfully.", log_file_name);
            Ok(())
        }
        Err(e) => {
            println!("Error generating text with Ollama: {:#?}", e);
            Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                "Ollama text generation failed",
            ))
        }
    }
}
