use std::env;
use rig::client::{ProviderClient, CompletionClient};
use rig::completion::{CompletionModel, message::AssistantContent};
use rig::providers::openrouter::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let model = env::var("MODEL").unwrap_or_else(|_| "nvidia/nemotron-3-ultra-550b-a55b:free".to_string());

    // Create a client using the API key from the environment variable
    let client = Client::from_env()?;

    let completion_model = client.completion_model(&model);

    let prompt = "What is the Rust programming language?";
    println!("Prompt: {}", prompt);

    // --- CompletionRequest ---
    let req = completion_model
        .completion_request(prompt)
        .preamble("You are a helpful assistant.".to_string())
        .build();

    let response = completion_model.completion(req).await?;
    
    if let AssistantContent::Text(text) = response.choice.first() {
        println!("Response (style 1): {}", text.text);
    } else {
        println!("No text response received.");
    }

    let response2 = completion_model
        .completion_request(prompt)
        .preamble("You are a helpful assistant.".to_string())
        .send()
        .await?;

    if let AssistantContent::Text(text) = response2.choice.first() {
        println!("Response (style 2): {}", text.text);
    } else {
        println!("No text response received.");
    }

    Ok(())
}