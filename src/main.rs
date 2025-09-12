mod github_api;

use reqwest::header::{self, HeaderMap};
use std::env;
use dotenv::dotenv;
use github_api::branches;
use github_api::commits;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    dotenv().ok();

    let github_token_key = "GITHUB_TOKEN";
    match env::var(github_token_key) {
        Ok(val) => {
            let owner: String = format!("MDietermann");
            let repo: String = format!("lvs-frontend");

            let mut headers = HeaderMap::new();
            let auth_value = format!("Bearer {}", val);
            headers.append("X-GitHub-Api-Version", header::HeaderValue::from_static("2022-11-28"));
            headers.append("User-Agent", header::HeaderValue::from_static("Chronos"));
            headers.append(header::AUTHORIZATION, header::HeaderValue::from_str(&auth_value)?);

            let branches: Vec<branches::Branch> = branches::get_branches(owner.clone(), repo.clone(), headers.clone()).expect("Branches could not be fetched!");
            let commits: Vec<commits::CommitResponse> = commits::get_commits(owner.clone(), repo.clone(), headers.clone()).expect("Commits could not be fetched");

            println!("{:#?}", commits);
            Ok(())
        },
        Err(e) => {
            println!("Error {}: {:#?}", github_token_key, e);
            Err(Box::new(e))
        }
    }
}

