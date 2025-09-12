use serde::Deserialize;
use reqwest::{blocking::Client, header::HeaderMap};

#[derive(Deserialize, Debug)]
pub struct CommitResponse {
    pub url: String,
    //pub sha: String,
   //pub node_id: String,
   //pub html_url: String,
    pub comments_url: String,
    pub commit: Commit,
    pub author: User,
    pub committer: User,
    //pub parents: Vec<Parent>,
}

#[derive(Deserialize, Debug)]
pub struct Commit {
    pub url: String,
    pub author: Author,
    pub committer: Committer,
    pub message: String,
    //pub tree: Tree,
    //pub comment_count: u32,
    //pub verification: Verification,
}

#[derive(Deserialize, Debug)]
pub struct Author {
    pub name: String,
    pub email: String,
    pub date: String,
}

#[derive(Deserialize, Debug)]
pub struct Committer {
    pub name: String,
    pub email: String,
    pub date: String,
}

#[derive(Deserialize, Debug)]
pub struct Tree {
    pub url: String,
    pub sha: String,
}

#[derive(Deserialize, Debug)]
pub struct Verification {
    pub verified: bool,
    pub reason: String,
    pub signature: Option<String>,
    pub payload: Option<String>,
    pub verified_at: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct User {
    pub login: String,
    pub id: u32,
    //pub node_id: String,
    //pub avatar_url: String,
    //pub gravatar_id: String,
    //pub url: String,
    //pub html_url: String,
    //pub followers_url: String,
    //pub following_url: String,
    //pub gists_url: String,
    //pub starred_url: String,
    //pub subscriptions_url: String,
    pub organizations_url: String,
    pub repos_url: String,
   //pub events_url: String,
   //pub received_events_url: String,
    #[serde(rename = "type")]
    pub user_type: String,
    pub site_admin: bool,
}

#[derive(Deserialize, Debug)]
pub struct Parent {
    pub url: String,
    pub sha: String,
}

pub fn get_commits(owner: String, repo: String, headers: HeaderMap) -> Result<Vec<CommitResponse>, Box<dyn std::error::Error>> {
    let request_url: String = format!("https://api.github.com/repos/{owner}/{repo}/commits");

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
