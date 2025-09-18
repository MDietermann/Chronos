//! This module provides functions for interacting with GitHub branch data.

use crate::action::AppEvent;
use crate::github_api::structs::Branch;
use reqwest::header::HeaderMap;
use reqwest::Client;

/// Retrieves branches for a given repository asynchronously.
///
/// This function fetches branch data from the GitHub API for the specified
/// owner and repository.
pub async fn get_branches(
    owner: String,
    repo: String,
    headers: HeaderMap,
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
) -> Result<Vec<Branch>, Box<dyn std::error::Error + Send + Sync>> {
    event_tx.send(AppEvent::StartLoading).await.unwrap();

    let request_url = format!("https://api.github.com/repos/{owner}/{repo}/branches");

    let client = Client::new();
    let response = client.get(request_url).headers(headers).send().await;

    let result = match response {
        Ok(val) => {
            let branches: Vec<Branch> = val.json().await?;
            Ok(branches)
        }
        Err(e) => {
            println!("Error (branches.rs): {:?}", e);
            Err(Box::new(e))
        }
    };
    event_tx.send(AppEvent::StopLoading).await.unwrap();
    result.map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
}
