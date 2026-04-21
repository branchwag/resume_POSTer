use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct Application {
    desired_role: String,
    name: String,
    email_address: String,
    github_url: String,
    linkedin_url: String,
    personal_website_url: String,
}

#[derive(Deserialize, Debug)]
struct ApiResponse {
    // Adjust fields to match what the company's API actually returns
    message: Option<String>,
    status: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let client = Client::new();

    let payload = Application {
        desired_role: String::from("Software Engineer"),
        name: String::from("Jane Doe"),
        email_address: String::from("you@example.com"),
        github_url: String::from("https://github.com/branchwag"),
        linkedin_url: String::from("https://linkedin.com/in/yourprofile"),
        personal_website_url: String::from("https://yoursite.com"),
    };

    let url = std::env::var("POST_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:3000/apply_by_api".to_string());

    let response = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&payload) // reqwest serializes the struct for you
        .send()
        .await?;

    println!("Status: {}", response.status());

    let body: ApiResponse = response.json().await?;

    if let Some(status) = &body.status {
        println!("API status: {}", status);
    }
    if let Some(message) = &body.message {
        println!("API message: {}", message);
    }

    Ok(())
}
