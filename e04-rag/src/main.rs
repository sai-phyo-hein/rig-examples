use std::env;
use rig::{
    agent::Text,
    client::{CompletionClient, ProviderClient, EmbeddingsClient},
    embeddings::EmbeddingsBuilder,
    providers::openrouter::Client,
    vector_store::{VectorSearchRequest, VectorStoreIndex, in_memory_store::InMemoryVectorStore},
    completion::{CompletionModel, message::AssistantContent, Document},
};

#[tokio::main]

async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let model = env::var("MODEL").unwrap_or_else(|_| "nex-agi/nex-n2-pro:free".to_string());
    let em_model = env::var("EMBEDDING_MODEL").unwrap_or_else(|_| "nvidia/llama-nemotron-embed-vl-1b-v2:free".to_string());
    let client = Client::from_env()?;

    let mut vector_store = InMemoryVectorStore::default();

    // Define documents to index
    let documents = vec![
        "Rig is a Rust library for building LLM-powered applications.",
        "RAG combines retrieval and generation for better accuracy.",
        "Vector stores enable semantic search over documents.",
    ];

    let embed_model = client.embedding_model(&em_model);

    // Create embeddings and add to vector store
    let embeddings = EmbeddingsBuilder::new(embed_model.clone())
        .document(documents)?
        .build()
        .await?;

    vector_store.add_documents(embeddings);

    // Create a vector index from the in-memory vector store
    let vector_idx = vector_store.index(embed_model);
    let query_text = "What is Rig?";
    println!("Prompt: {}", query_text);

    let query = VectorSearchRequest::builder()
        .query(query_text)
        .samples(2)
        .threshold(0.8)
        .build();

    // Query the vector store
    let results = vector_idx.top_n::<serde_json::Value>(query).await?;

    if !results.is_empty() {
        println!("Found {} results", results.len());
    }

    results.iter().for_each(|(score, doc_id, doc)| {
        println!("Score: {}, ID: {}, Content: {}", score, doc_id, doc);
    });

    let documents: Vec<Document> = results
        .into_iter()
        .map(|(_, id, doc)| {
            let text = doc
                .as_str()
                .map(|s| s.to_string())
                .or_else(|| doc.as_array()?.first()?.as_str().map(|s| s.to_string()))
                .unwrap_or_default();
            Document {
                id,
                text,
                additional_props: std::collections::HashMap::new(),
            }
        })
        .collect();

    let completion_model = client.completion_model(&model);

    let res = completion_model
        .completion_request(query_text)
        .documents(documents)
        .send()
        .await
        .unwrap();

    for content in res.choice {
        match content {
            AssistantContent::Text(Text { text, ..}) => {
                println!("Response: {}", text);
            }
            other => {
                println!("Received non-text content: {:?}", other);
            }
        }
    }

    Ok(())
}