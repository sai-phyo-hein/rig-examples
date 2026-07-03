
use rig::{
    OneOrMany,
    agent::Text,
    client::{CompletionClient, ProviderClient},
    completion::{
        CompletionModel,
        Message,
        Prompt
    },
    message::{
        AssistantContent,
        UserContent
    },
    providers::{
        openai::responses_api::{
            AdditionalParameters,
            Reasoning,
            ReasoningEffort,
        },
        openrouter::Client,
    },
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    let mut mem = ConversationMemory::with_max_messages(2);

    let prompt1 = "What is the Rust programming language?";
    let _ = call_agent_with_chat_history(
        prompt1,
        &mut mem.messages
    ).await?;

    let prompt2 = "Do you think Rust is a good language for AI development? I want to build an AI agent with Rust.";
    let _ = call_agent_with_chat_history(
        prompt2,
        &mut mem.messages
    ).await?;

    println!("Message History: {:?}", mem.messages);

    // Build a model and compact the conversation -> populates mem.summary
    let client = Client::from_env()?;
    let model = client.completion_model("nex-agi/nex-n2-pro:free");
    mem.compact(&model).await?;

    let summary = mem.summary.unwrap();
    println!("Conversation Summary: {}", summary);

    let summary_message_plus_prompt = 
    format!("Previous conversation summary:\n{summary}\n\nSorry what did we just talk about?",);

    let _ = call_agent_with_chat_history(
        &summary_message_plus_prompt,
        &mut mem.messages
    ).await?;

    Ok(())
}

// The simplest form of memory management: a plain `Vec<Message>`.
#[allow(dead_code)]
fn basic_history_example() {
    // ANCHOR: history_vec 
    let mut conversation_history: Vec<Message> = Vec::new();
    // ANCHOR_END: history_vec

    // ANCHOR: history_push
    // Add a user message to the history
    conversation_history.push(
        Message::User {
            content: OneOrMany::one(
                UserContent::Text(
                    "Do you know what the weather is like today?".into()
                )
            )
        }
    );

    // Add an assistant message to the history
    conversation_history.push(
        Message::Assistant {
            id: None,
            content: OneOrMany::one(
                AssistantContent::Text(
                    "I'm sorry, I don't have access to real-time weather data.".into()
                )
            )
        }
    );
    // ANCHOR_END: history_push
}

// ANCHOR: struct
pub struct ConversationMemory {
    messages: Vec<Message>,
    max_messages: usize,
    summary: Option<String>,
}

impl ConversationMemory {
    pub fn with_max_messages(max_messages: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_messages,
            summary: None,
        }
    }
}
// ANCHOR_END: struct

#[allow(dead_code)]
// ANCHOR: management
impl ConversationMemory {
    pub fn add_user_message(&mut self, input: &str) {
        let message = Message::User {
            content: OneOrMany::one(
                UserContent::Text(input.to_string().into())
            )
        };
        self.messages.push(message);
    }

    pub fn add_assistant_message(&mut self, input: &str) {
        let message = Message::Assistant {
            id: None,
            content: OneOrMany::one(
                AssistantContent::Text(input.to_string().into())
            )
        };
        self.messages.push(message);
    }

    pub fn get_messages(&self) -> &Vec<Message> {
        &self.messages
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }
}
// ANCHOR_END: management

// ANCHOR: compact
impl ConversationMemory {
    pub async fn compact<T>(&mut self, model: &T) -> Result<(), Box<dyn std::error::Error>>
    where
        T: CompletionModel,
    {
        if self.messages.len() <= self.max_messages {
            return Ok(());
        }

        // Create a prompt asking the LLM to summarize the conversation
        let summary_prompt = format!(
            "Please provide a concise summary of the following conversation, \
            capturing key points, decisions, and context:\n\n{}",
            self.format_messages_for_summary()
        );

        // Request a summary from the LLM
        let response = model.completion_request(
            &summary_prompt,
        ).send().await?;

        let AssistantContent::Text(Text { text, ..}) = response.choice.first() else {
            return Err("Model returned non-text response".into());
        };

        self.summary = Some(text.clone());
        self.messages.clear();
        Ok(())
    }

    fn format_messages_for_summary(&self) -> String {
        self.messages
            .iter()
            .map(|msg| match msg {
                Message::User { content } => {
                    let text_content = content
                        .iter()
                        .filter_map(|x| {
                            if let UserContent::Text(Text { text, .. }) = x {
                                Some(text.to_owned())
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<String>>()
                        .join("\n");
                    
                    format!("User: {}", text_content)
                }
                Message::Assistant { content, .. } => {
                    let text_content = content
                        .iter()
                        .filter_map(|x| {
                            if let AssistantContent::Text(Text { text, .. }) = x {
                                Some(text.to_owned())
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<String>>()
                        .join("\n");
                    
                    format!("Assistant: {}", text_content)
                }
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}
// ANCHOR_END: compact

#[allow(dead_code)]
// ANCHOR: system_prompt
impl ConversationMemory {
    pub fn build_system_prompt(&self, base_prompt: &str) -> String {
        match &self.summary {
            Some(summary) => {
                format!(
                    "{}\n\nPrevious conversation summary:\n{}",
                    base_prompt, summary
                )
            }
            None => base_prompt.to_string(),
        }
    }
}
// ANCHOR_END: system_prompt

#[allow(dead_code)]
// ANCHOR: message_summary
impl ConversationMemory {
    pub fn get_message_summary(&self) -> Vec<Message> {
        let mut messages = Vec::new();

        if let Some(summary) = &self.summary {
            messages.push(Message::User {
                content: OneOrMany::one(
                    UserContent::text(format!(
                        "Context from previous conversations:\n{}",
                        summary
                    ))
                )
            });
        }
        messages
    }
}
// ANCHOR_END: message_summary

// ANCHOR: call_agent
async fn call_agent_with_chat_history(
    prompt: &str,
    history: &mut Vec<Message>,
) -> Result<String, Box<dyn std::error::Error>> {
    let client = Client::from_env()?;

    let additional_params = AdditionalParameters {
        reasoning: Some(Reasoning {
            effort: Some(ReasoningEffort::None),
            summary: None,
        }),
        ..Default::default()
    }
    .to_json();

    let agent = client
        .agent("nex-agi/nex-n2-pro:free")
        .preamble("You are a helpful assistant. Be concise.")
        .name("Bob")
        .additional_params(additional_params)
        .build();

    println!("Prompt: {}", prompt);

    let response_text = agent
        .prompt(prompt)
        .with_history(history.iter())
        .await?;
    
    println!("Response: ");
    termimad::print_text(&response_text);


    history.push(Message::User {
        content: OneOrMany::one(
            UserContent::Text(prompt.to_string().into())
        )
    });
    history.push(Message::Assistant {
        id: None,
        content: OneOrMany::one(
            AssistantContent::Text(response_text.to_string().into())
        )
    });

    Ok(response_text)

}
// ANCHOR_END: call_agent

