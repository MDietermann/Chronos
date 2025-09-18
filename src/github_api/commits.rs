//! This module provides functions for interacting with GitHub commit data.

use crate::github_api::structs::*;
use reqwest::{Client, header::HeaderMap};
use crate::action::AppEvent;

/// Retrieves commits for a given repository and branch asynchronously.
///
/// This function fetches commit data from the GitHub API for the specified
/// owner, repository, branch, and committer.
pub async fn get_commits(
    owner: String,
    repo: String,
    branch: String,
    committer: String,
    headers: HeaderMap,
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
) -> Result<Vec<CommitResponse>, Box<dyn std::error::Error + Send + Sync>> {
    event_tx.send(AppEvent::StartLoading).await.unwrap();

    let request_url: String = format!(
        "https://api.github.com/repos/{owner}/{repo}/commits?sha={branch}&committer={committer}"
    );

    let client: Client = Client::new();
    let response = client.get(request_url).headers(headers).send().await;

    let result = match response {
        Ok(val) => {
            let commits: Vec<CommitResponse> = val.json().await?;
            Ok(commits)
        }
        Err(e) => {
            println!("Error (commits.rs): {:#?}", e);
            Err(Box::new(e))
        }
    };
    event_tx.send(AppEvent::StopLoading).await.unwrap();
    result.map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
}
