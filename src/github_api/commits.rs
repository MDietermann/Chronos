use crate::github_api::structs::*;
use reqwest::{blocking::Client, header::HeaderMap};

pub fn get_commits(owner: String, repo: String, branch: String, committer: String,  headers: HeaderMap) -> Result<Vec<CommitResponse>, Box<dyn std::error::Error>> {
    let request_url: String = format!("https://api.github.com/repos/{owner}/{repo}/commits?sha={branch}&committer={committer}");

    let client: Client = Client::new();
    let response= client
        .get(request_url)
        .headers(headers)
        .send();

    match response {
        Ok(val) => {
            let commits: Vec<CommitResponse> = val.json()?;
            Ok(commits)
        },
        Err(e) => {
            println!("Error (commits.rs): {:#?}", e);
            Err(Box::new(e))
        }
    }
}
