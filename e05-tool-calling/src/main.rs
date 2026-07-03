// simple addition tool with an agent in Rig.
use std::env;
use rig::prelude::*;
use rig::{
    completion::{Prompt, ToolDefinition},
    providers::openrouter::Client,
    tool::{Tool, ToolError},
};
use serde::{Deserialize, Serialize};
use serde_json::json;

// ANCHOR: tool
#[derive(Serialize, Deserialize)]
struct OperationArgs {
    x: i32,
    y: i32,
}

#[derive(Debug, thiserror::Error)]
#[error("Math error")]
struct MathError;

#[derive(Deserialize, Serialize)]
struct Adder;
impl Tool for Adder {
    const NAME: &'static str = "add";
    type Error = MathError;
    type Args = OperationArgs;
    type Output = i32;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: "add".to_string(),
            description: "Adds two numbers together".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "x": {
                        "type": "integer",
                        "description": "The first number to add"
                    },
                    "y": {
                        "type": "integer",
                        "description": "The second number to add"
                    }
                },
                "required": ["x", "y"],
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        println!("Adding {} and {}", args.x, args.y);
        let result = args.x + args.y;
        Ok(result)
    }
}
// ANCHOR_END: tool

// ANCHOR: tool_macro
#[rig::tool_macro(description = "Substracts y from x")]
async fn subtract(x: i32, y: i32) -> Result<i32, ToolError> {
    Ok(x - y)
}
// ANCHOR_END: tool_macro

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let model = env::var("MODEL").unwrap_or_else(|_| "nvidia/nemotron-3-ultra-550b-a55b:free".to_string());
    // Create a client using the API key from the environment variable
    let client = Client::from_env()?;

    // ANCHOR: agent
    let calculator_agent = client
        .agent(&model)
        .preamble("You are a calculator here to help the user perform arithmetic operations. Use the tools provided to answer the user's questions.")
        .max_tokens(1024)
        .tool(Adder)
        .tool(Subtract)
        .build();
    // ANCHOR_END: agent

    let prompt = "Calculate 2 + 5"; 
    println!("Prompt: {}", prompt);

    let response = calculator_agent.prompt(prompt).await?;
    println!("Response: {}", response);

    Ok(())
}