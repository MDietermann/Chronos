use reqwest::header::HeaderMap;
use crate::github_api::structs::Branch;

pub fn get_branches(owner: String, repo: String, headers: HeaderMap) -> Result<Vec<Branch>, Box<dyn std::error::Error>>  {
    let request_url = format!("https://api.github.com/repos/{owner}/{repo}/branches");

    let client = reqwest::blocking::Client::new();
    let response= client
        .get(request_url)
        .headers(headers)
        .send();

    match response {
        Ok(val) => {
            let branches: Vec<Branch> = val.json()?;
            Ok(branches)
        },
        Err(e) => {
            println!("Error (branches.rs): {:?}", e );
           Err(Box::new(e))
        }
    }


}
