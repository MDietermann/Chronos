use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;

use crate::cli::helper;

const MAIN_PROMPT: &str = "Analyze and Summarize the \"message\" parameters in this JSON-File.
JSON-File:\n";

const MODEL: &str = "mistral:7b-instruct";

fn init() -> Ollama {
    let ollama = Ollama::default();
    ollama
}

pub async fn generate_text(prompt: &String) -> Result<String, Box<dyn std::error::Error>> {
    let ollama_message: String = format!("Letting Ollama do its magic...");
    helper::cli_header(ollama_message);

    let ollama: Ollama = init();
    let final_prompt: String = format!("{}, {}", MAIN_PROMPT, prompt);

    let res = ollama.generate(GenerationRequest::new(MODEL.to_string(), final_prompt)).await;

    match res {
        Ok(response) => {
            Ok(response.response)
        },
        Err(e) => {
            Err(Box::new(e))
        }
    }
}
