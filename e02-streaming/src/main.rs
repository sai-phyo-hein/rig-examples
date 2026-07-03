use std::env;
use rig::client::{ProviderClient, CompletionClient};
use rig::providers::openrouter::Client;
use rig::agent::{MultiTurnStreamItem, StreamingResult};
use rig::streaming::{StreamingPrompt, StreamedAssistantContent};
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let model = env::var("MODEL").unwrap_or_else(|_| "nvidia/nemotron-3-ultra-550b-a55b:free".to_string());

    let client = Client::from_env()?;

    let agent = client
        .agent(&model)
        .preamble("You are a helpful assistant.")
        .name("Bob")
        .build();

    let mut stream: StreamingResult<_> = agent
        .stream_prompt("Explain what a closure is in Rust in one concise paragraph.")
        .await;

    while let Some(item) = stream.next().await {
        match item? {
            MultiTurnStreamItem::StreamAssistantItem(assistant_content) => {
                match assistant_content {
                    StreamedAssistantContent::Text(text) => {
                        print!("{}", text);

                        use std::io::{self, Write};
                        io::stdout().flush().unwrap();
                    }
                    _ => {}
                }
            }
            MultiTurnStreamItem::FinalResponse(_response) => {

            }
            _ => {}
        }
    }
    println!("\n--- Response complete ---");
    Ok(())
}