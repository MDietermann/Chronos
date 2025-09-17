//! This module defines the configuration for the application.

use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::Write;

/// Represents the application configuration.
///
/// This struct holds settings for GitHub and the LLM model.
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Config {
    /// The user's GitHub username.
    pub github_username: Option<String>,
    /// The user's GitHub email.
    pub github_email: Option<String>,
    /// The user's GitHub Personal Access Token.
    pub github_pat: Option<String>,
    /// The name of the LLM model to use.
    pub llm_model: Option<String>,
    /// The API key for the LLM model.
    pub llm_api_key: Option<String>,
}

impl Config {
    /// Loads the configuration from environment variables.
    ///
    /// This function reads the configuration values from the environment.
    /// It is used to initialize the `Config` struct.
    pub fn load() -> Self {
        Self {
            github_username: env::var("GITHUB_USERNAME").ok(),
            github_email: env::var("GITHUB_EMAIL").ok(),
            github_pat: env::var("GITHUB_PAT").ok(),
            llm_model: env::var("LLM_MODEL").ok(),
            llm_api_key: env::var("LLM_API_KEY").ok(),
        }
    }

    /// Saves the configuration to a .env file.
    ///
    /// This function writes the current configuration to a .env file,
    /// overwriting it if it already exists.
    pub fn save(&self) -> std::io::Result<()> {
        let mut file = fs::File::create(".env")?;
        if let Some(v) = &self.github_username {
            writeln!(file, "GITHUB_USERNAME={}", v)?;
        }
        if let Some(v) = &self.github_email {
            writeln!(file, "GITHUB_EMAIL={}", v)?;
        }
        if let Some(v) = &self.github_pat {
            writeln!(file, "GITHUB_PAT={}", v)?;
        }
        if let Some(v) = &self.llm_model {
            writeln!(file, "LLM_MODEL={}", v)?;
        }
        if let Some(v) = &self.llm_api_key {
            writeln!(file, "LLM_API_KEY={}", v)?;
        }
        Ok(())
    }
}
