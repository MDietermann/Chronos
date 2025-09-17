//! This module defines data structures for GitHub API responses and configuration.

use serde::{Deserialize, Serialize};

/// Represents a GitHub branch.
#[derive(Deserialize, Debug)]
pub struct Branch {
    pub name: String,
}

/// Represents a GitHub commit response.
#[derive(Deserialize, Debug, Serialize)]
pub struct CommitResponse {
    pub url: String,
    pub comments_url: String,
    pub commit: Commit,
    pub author: User,
    //pub committer: User,
}

/// Represents a commit within a `CommitResponse`.
#[derive(Deserialize, Debug, Serialize)]
pub struct Commit {
    pub url: String,
    pub author: Author,
    pub committer: Committer,
    pub message: String,
}

/// Represents the author of a commit.
#[derive(Deserialize, Debug, Serialize)]
pub struct Author {
    pub name: String,
    pub email: String,
    pub date: String,
}

/// Represents the committer of a commit.
#[derive(Deserialize, Debug, Serialize)]
pub struct Committer {
    pub name: String,
    pub email: String,
    pub date: String,
}

/// Represents a tree object in Git.
#[derive(Deserialize, Debug, Serialize)]
pub struct Tree {
    pub url: String,
    pub sha: String,
}

/// Represents the verification status of a commit.
#[derive(Deserialize, Debug, Serialize)]
pub struct Verification {
    pub verified: bool,
    pub reason: String,
    pub signature: Option<String>,
    pub payload: Option<String>,
    pub verified_at: Option<String>,
}

/// Represents a GitHub user.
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

/// Represents a parent commit.
#[derive(Deserialize, Debug, Serialize)]
pub struct Parent {
    pub url: String,
    pub sha: String,
}

/// Configuration data for GitHub API access.
#[derive(Debug)]
pub struct GitApiData {
    pub pat: String,
    pub email: String,
    pub username: String,
}
