//! Universal Bot CLI - Interactive command-line interface
//!
//! A simple CLI tool that provides direct access to Claude Opus 5.5 via AWS Bedrock.
//! Perfect for testing, learning, and quick AI interactions.
//!
//! # Installation
//!
//! ```bash
//! cargo install universal-bot-core
//! ```
//!
//! # Usage
//!
//! ```bash
//! universal-bot-cli
//! ```
//!
//! # Prerequisites
//!
//! - AWS credentials configured
//! - Access to AWS Bedrock with Claude models

use anyhow::Result;
use aws_config::BehaviorVersion;
use aws_sdk_bedrockruntime::{primitives::Blob, Client as BedrockClient};
use serde_json::json;
use std::io::{self, Write};
use universal_bot_core::claude::response_text;

/// Claude Opus 5.5 inference profile for AWS Bedrock
const CLAUDE_MODEL_ID: &str = "us.anthropic.claude-opus-5-5";

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize AWS SDK
    let aws_config = aws_config::defaults(BehaviorVersion::latest())
        .region("us-east-1")
        .load()
        .await;

    let bedrock_client = BedrockClient::new(&aws_config);

    // Welcome message
    println!("\n🤖 Universal Bot CLI v1.0.0");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("💬 Connected to Claude Opus 5.5 via AWS Bedrock");
    println!("📝 Type your questions and press Enter");
    println!("🚪 Type 'quit', 'exit', or Ctrl+C to stop");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    let mut query_count = 0;

    loop {
        // Prompt for user input
        print!("🧠 You: ");
        io::stdout().flush()?;

        let mut input = String::new();
        if let Err(e) = io::stdin().read_line(&mut input) {
            eprintln!("❌ Error reading input: {}", e);
            break;
        }
        let input = input.trim();

        // Check for exit commands
        if input.is_empty() {
            continue;
        }

        if matches!(input.to_lowercase().as_str(), "quit" | "exit" | "q") {
            println!("\n👋 Goodbye! Thanks for using Universal Bot!");
            break;
        }

        // Handle help command
        if matches!(input.to_lowercase().as_str(), "help" | "/help" | "?") {
            show_help();
            continue;
        }

        query_count += 1;
        print!("⏳ Processing... ");
        io::stdout().flush()?;

        answer(&bedrock_client, input).await;
    }

    if query_count > 0 {
        println!("📈 Session Summary:");
        println!("   Total queries: {}", query_count);
        println!("   Model: Claude Opus 5.5");
        println!("   Thank you for using Universal Bot! 🚀");
    }

    Ok(())
}

/// Ask Bedrock one question and print the answer or the error
async fn answer(client: &BedrockClient, input: &str) {
    match query_bedrock(client, input).await {
        Ok((response, usage)) => {
            println!("✅\n");
            println!("🤖 Claude: {}\n", response);

            if let Some((input_tokens, output_tokens)) = usage {
                let total = input_tokens + output_tokens;
                let cost = estimate_cost(input_tokens, output_tokens);
                println!(
                    "📊 Tokens: {} in, {} out, {} total | Cost: ~${:.4}",
                    input_tokens, output_tokens, total, cost
                );
            }
            println!("─────────────────────────────────────────────\n");
        }
        Err(e) => {
            println!("❌");
            eprintln!("Error: {}\n", e);
            println!("💡 Make sure you have AWS credentials configured and Bedrock access.");
            println!("   Run: aws configure\n");
        }
    }
}

/// Show help information
fn show_help() {
    println!("\n📚 Universal Bot CLI Help");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Commands:");
    println!("  help, /help, ?     - Show this help");
    println!("  quit, exit, q      - Exit the CLI");
    println!("  <your question>    - Ask Claude anything");
    println!();
    println!("Examples:");
    println!("  What is Rust?");
    println!("  Write a Python function to sort a list");
    println!("  Explain quantum computing in simple terms");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
}

/// Estimate cost based on token usage (Claude Opus 5.5 pricing)
fn estimate_cost(input_tokens: u64, output_tokens: u64) -> f64 {
    // Claude Opus 5.5 list price of 1 January 2027 plus the 10% that AWS adds for the
    // "us." inference profile. Thinking is billed as output.
    let input_rate = 0.000_004_4; // $4.40 per 1M input tokens
    let output_rate = 0.000_022; // $22 per 1M output tokens

    (input_tokens as f64 * input_rate) + (output_tokens as f64 * output_rate)
}

/// Query AWS Bedrock with Claude Opus 5.5
async fn query_bedrock(
    client: &BedrockClient,
    prompt: &str,
) -> Result<(String, Option<(u64, u64)>)> {
    // Format request for Claude Messages API
    let request_body = json!({
        "anthropic_version": "bedrock-2023-05-31",
        "max_tokens": 8192,
        "messages": [{
            "role": "user",
            "content": prompt
        }]
    });

    // Send request to Bedrock
    let response = client
        .invoke_model()
        .model_id(CLAUDE_MODEL_ID)
        .content_type("application/json")
        .body(Blob::new(request_body.to_string()))
        .send()
        .await?;

    // Parse response
    let response_bytes = response.body.into_inner();
    let response_json: serde_json::Value = serde_json::from_slice(&response_bytes)?;

    // Extract the text response (the first block may be a thinking block)
    let content = response_text(&response_json)?;

    // Extract usage information
    let usage = if let Some(usage_obj) = response_json["usage"].as_object() {
        let input_tokens = usage_obj["input_tokens"].as_u64().unwrap_or(0);
        let output_tokens = usage_obj["output_tokens"].as_u64().unwrap_or(0);
        Some((input_tokens, output_tokens))
    } else {
        None
    };

    Ok((content, usage))
}
