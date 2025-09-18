// This module provides an interface for interacting with the GitHub API.

pub mod branches;
pub mod commits;
pub mod structs;

use reqwest::header::{self, HeaderMap};
use std::collections::HashMap;
use tokio::sync::oneshot;

use crate::{
    action::AppEvent,
    config::Config, // Import Config
    github_api::structs::{CommitResponse, GitApiData},
};

/// Retrieves GitHub API data from environment variables.
///
/// This function expects `GITHUB_PAT`, `GITHUB_EMAIL`, and `GITHUB_USERNAME`
/// to be set in the environment. If any of these are missing, it will return an error.
fn get_git_api_data() -> Result<GitApiData, Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::load(); // Load the config

    let pat = config
        .github_pat
        .ok_or("GITHUB_PAT must be set. Please configure it in the settings.")?;
    let email = config
        .github_email
        .ok_or("GITHUB_EMAIL must be set. Please configure it in the settings.")?;
    let username = config
        .github_username
        .ok_or("GITHUB_USERNAME must be set. Please configure it in the settings.")?;

    Ok(GitApiData {
        pat,
        email,
        username,
    })
}

/// Collects GitHub data for a given repository asynchronously for TUI.
///
/// This function fetches branches and commits for the specified repository
/// using the GitHub API. It can be cancelled via the `cancel_rx` receiver.
/// It also sends loading events to the TUI via `event_tx`.
pub async fn collect_github_data_tui(
    repo: String,
    mut cancel_rx: oneshot::Receiver<()>, 
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
    progress_tx: tokio::sync::mpsc::Sender<f64>,
) -> Result<HashMap<String, Vec<structs::CommitResponse>>, Box<dyn std::error::Error + Send + Sync>>
{
    let api_data: GitApiData = get_git_api_data()?; // Handle the Result here

    let mut headers = HeaderMap::new();
    let auth_value = format!("Bearer {}", api_data.pat.clone());
    headers.append(
        "X-GitHub-Api-Version",
        header::HeaderValue::from_static("2022-11-28"),
    );
    headers.append("User-Agent", header::HeaderValue::from_static("Chronos"));
    headers.append(
        header::AUTHORIZATION,
        header::HeaderValue::from_str(&auth_value)?,
    );

    let branches: Vec<structs::Branch> = tokio::select! {
        _ = &mut cancel_rx => {
            event_tx.send(AppEvent::StopLoading).await.unwrap();
            return Err("Operation cancelled".into());
        }
        result = branches::get_branches(api_data.username.clone(), repo.clone(), headers.clone(), event_tx.clone()) => {
            let branches = result?;
            progress_tx.send(0.1).await.unwrap_or_default();
            branches
        }
    };

    let mut commits_map: HashMap<String, Vec<structs::CommitResponse>> = HashMap::new();
    let total_branches = branches.len() as f64;
    for (i, branch) in branches.iter().enumerate() {
        let commit: Vec<CommitResponse> = tokio::select! {
            _ = &mut cancel_rx => {
                event_tx.send(AppEvent::StopLoading).await.unwrap();
                return Err("Operation cancelled".into());
            }
            result = commits::get_commits(
                api_data.username.clone(),
                repo.clone(),
                branch.name.clone(),
                api_data.email.clone(),
                headers.clone(),
                event_tx.clone(),
            ) => {
                result? // Use ? to propagate errors
            }
        };
        commits_map.insert(branch.name.clone(), commit);
        progress_tx.send(0.1 + (i as f64 / total_branches) * 0.9).await.unwrap_or_default();
    }

    Ok(commits_map)
}

/// Collects GitHub data for a given repository asynchronously.
///
/// This function fetches branches and commits for the specified repository
/// using the GitHub API. It can be cancelled via the `cancel_rx` receiver.
pub async fn collect_github_data(
    repo: String,
    cancel_rx: oneshot::Receiver<()>, 
    event_tx: tokio::sync::mpsc::Sender<AppEvent>,
    progress_tx: tokio::sync::mpsc::Sender<f64>,
) -> Result<HashMap<String, Vec<structs::CommitResponse>>, Box<dyn std::error::Error + Send + Sync>>
{
    collect_github_data_tui(repo, cancel_rx, event_tx, progress_tx).await
}
