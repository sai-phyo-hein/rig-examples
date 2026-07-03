use std::env; 
use rig::client::{ProviderClient, CompletionClient};
use rig::completion::Prompt;
use rig::providers::openrouter::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();
    let model = env::var("MODEL").unwrap_or_else(|_| "nvidia/nemotron-3-ultra-550b-a55b:free".to_string());

    // Create a client using the API key from the environment variable
    let client = Client::from_env()?;
    let agent = client
        .agent(&model)
        .preamble("You are a helpful assistant.")
        .name("Bob")
        .build();
    
    let prompt = "What is the Rust programming language?";
    println!("Prompt: {}", prompt);
    let response_text = agent.prompt(prompt).await?;
    println!("Response: {}", response_text);

    Ok(())
}