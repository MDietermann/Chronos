use serde::{Deserialize, Serialize};

// Branches
#[derive(Deserialize, Debug)]
pub struct Branch {
    pub name: String,
}


// Commits
#[derive(Deserialize, Debug, Serialize)]
pub struct CommitResponse {
    pub url: String,
    pub comments_url: String,
    pub commit: Commit,
    pub author: User,
    //pub committer: User,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Commit {
    pub url: String,
    pub author: Author,
    pub committer: Committer,
    pub message: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Author {
    pub name: String,
    pub email: String,
    pub date: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Committer {
    pub name: String,
    pub email: String,
    pub date: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Tree {
    pub url: String,
    pub sha: String,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Verification {
    pub verified: bool,
    pub reason: String,
    pub signature: Option<String>,
    pub payload: Option<String>,
    pub verified_at: Option<String>,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct User {
    pub login: String,
    pub id: u32,
    pub organizations_url: String,
    pub repos_url: String,
    #[serde(rename = "type")]
    pub user_type: String,
    pub site_admin: bool,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct Parent {
    pub url: String,
    pub sha: String,
}

// Config Data
#[derive(Debug)]
pub struct GitApiData {
    pub pat: String,
    pub email: String,
    pub username: String
}
