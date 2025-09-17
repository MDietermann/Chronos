pub mod branches;
pub mod commits;
pub mod structs;

use reqwest::header::{self, HeaderMap};
use std::{collections::HashMap, env};

use crate::{
    cli::helper,
    github_api::structs::{CommitResponse, GitApiData},
};

fn get_git_api_data() -> GitApiData {
    let github_token_key = "GITHUB_PAT";
    let github_email_key = "GITHUB_EMAIL";
    let github_username_key = "GITHUB_USERNAME";

    GitApiData {
        pat: env::var(github_token_key)
            .expect("GITHUB_PAT must be set. Use \"Chronos config\" to set it."),
        email: env::var(github_email_key)
            .expect("GITHUB_EMAIL must be set. Use \"Chronos config\" to set it."),
        username: env::var(github_username_key)
            .expect("GITHUB_USERNAME must be set. Use \"Chronos config\" to set it."),
    }
}

pub fn collect_github_data(
    repo: String,
) -> Result<HashMap<String, Vec<structs::CommitResponse>>, Box<dyn std::error::Error>> {
    let api_data: GitApiData = get_git_api_data();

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

    helper::cli_header("GIT BRANCHES".to_string());

    println!("Fetching Branches for Repository {:?}...", repo);
    let branches: Vec<structs::Branch> =
        branches::get_branches(api_data.username.clone(), repo.clone(), headers.clone())
            .expect("Branches could not be fetched!");
    println!("Found {}  Branches!\n", branches.len());

    let mut commits_map: HashMap<String, Vec<structs::CommitResponse>> = HashMap::new();
    helper::cli_header("GIT COMMITS".to_string());
    for branch in &branches {
        println!("Fetching Commits for Branch {:?}...", branch);
        let commit: Vec<CommitResponse> = commits::get_commits(
            api_data.username.clone(),
            repo.clone(),
            branch.name.clone(),
            api_data.email.clone(),
            headers.clone(),
        )
        .expect("Commits could not be fetched!");
        commits_map.insert(branch.name.clone(), commit);
    }
    helper::cli_header("Finished Fetching Commits!".to_string());

    Ok(commits_map)
}
