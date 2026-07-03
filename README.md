# Rig Examples

A hands-on, progressive set of examples for learning **[Rig](https://github.com/0xPlaygrounds/rig)** — a Rust library for building LLM-powered applications.

Each example is a standalone Cargo crate in its own directory, building on the concepts of the previous one.

## What is Rig?

[Rig](https://rig.rs) is a lightweight, async Rust library (built on `tokio`) for building applications on top of large language models. Instead of writing provider-specific HTTP calls, Rig gives you a single, unified API across providers (OpenAI, Anthropic, OpenRouter, Cohere, Gemini, local models, and more) and ships the building blocks you actually need to make an LLM useful:

- **Clients & providers** — a common interface (`CompletionClient` / `EmbeddingsClient`) over many backends.
- **Completion models** — send prompts and get text back, with or without an agent.
- **Agents** — a model wrapped with a system prompt (`preamble`), tools, and parameters.
- **Streaming** — token-by-token responses.
- **Embeddings & vector stores** — semantic search and RAG.
- **Tool calling** — let the model invoke Rust functions.
- **Memory** — manage conversation history and summarize it when it grows too long.

This repository targets [OpenRouter](https://openrouter.ai) so the examples work with many models through a single API key. The default models are free-tier OpenRouter models, configurable via environment variables.

> Rig version: **0.38.2** · Provider: **OpenRouter**

## Examples

| # | Directory | Demonstrates |
|---|-----------|--------------|
| 01 | [`e01-simple-api-call`](./e01-simple-api-call) | Build an agent with a system prompt and get a one-shot completion. |
| 02 | [`e02-streaming`](./e02-streaming) | Stream the response token-by-token as it's generated. |
| 03 | [`e03-direct-completion-call`](./e03-direct-completion-call) | Drop down a layer: call a `CompletionModel` directly (two styles). |
| 04 | [`e04-rag`](./e04-rag) | Embed documents, store them in an in-memory vector store, and answer a query with retrieved context (RAG). |
| 05 | [`e05-tool-calling`](./e05-tool-calling) | Define Rust tools (a struct `Tool` and the `#[rig::tool_macro]` attribute) the agent can call to do arithmetic. |
| 06 | [`e06-memory`](./e06-memory) | Maintain conversation history across turns and compact it into a summary when it exceeds a limit. |

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition **2024**)
- An [OpenRouter](https://openrouter.ai) account and API key

## Setup

Create a `.env` file in the example directory you want to run (the root `.gitignore` already excludes `.env` so your key won't be committed):

```sh
# Required
OPENROUTER_API_KEY=your_openrouter_api_key_here

# Optional — defaults are free-tier OpenRouter models
MODEL=nvidia/nemotron-3-ultra-550b-a55b:free
EMBEDDING_MODEL=nvidia/llama-nemotron-embed-vl-1b-v2:free
```

## Running an example

Each example is an independent crate. `cd` into it and run:

```sh
cd e01-simple-api-call
cargo run
```

## Project structure

```
.
├── e01-simple-api-call/      # one-shot agent completion
├── e02-streaming/            # streaming responses
├── e03-direct-completion-call/ # low-level CompletionModel usage
├── e04-rag/                  # embeddings + vector store + RAG
├── e05-tool-calling/         # function/tool calling
├── e06-memory/               # conversation history & compaction
├── .gitignore
└── README.md
```

## Learn more

- Rig documentation: <https://docs.rig.rs>
- Rig source: <https://github.com/0xPlaygrounds/rig>
- OpenRouter: <https://openrouter.ai>
