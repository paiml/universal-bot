//! Reading Claude answers from the Messages API on AWS Bedrock.
//!
//! On current Claude models thinking is always on, so the first content block
//! of an answer may be a `thinking` block. The text has to be picked by block
//! type, never by position.

use serde_json::Value;

use crate::{Error, Result};

/// Joins the `text` blocks of a Claude Messages API answer.
///
/// # Errors
///
/// Returns [`Error::Provider`] with the stop reason if the answer holds no
/// text. That happens when `max_tokens` is used up while the model thinks
/// (`max_tokens`), or when the model declines to answer (`refusal`).
pub fn response_text(response: &Value) -> Result<String> {
    let text: String = response["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect();

    if text.is_empty() {
        let reason = response["stop_reason"].as_str().unwrap_or("unknown");
        return Err(Error::Provider(format!(
            "the answer holds no text (stop reason: {reason})"
        )));
    }

    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_text_only_answer() {
        let answer = json!({"content": [{"type": "text", "text": "Tokyo"}]});
        assert_eq!(response_text(&answer).unwrap(), "Tokyo");
    }

    #[test]
    fn test_thinking_block_comes_first() {
        let answer = json!({"content": [
            {"type": "thinking", "thinking": "", "signature": "abc"},
            {"type": "text", "text": "Tokyo"}
        ]});
        assert_eq!(response_text(&answer).unwrap(), "Tokyo");
    }

    #[test]
    fn test_several_text_blocks_are_joined() {
        let answer = json!({"content": [
            {"type": "text", "text": "To"},
            {"type": "text", "text": "kyo"}
        ]});
        assert_eq!(response_text(&answer).unwrap(), "Tokyo");
    }

    #[test]
    fn test_no_text_names_the_stop_reason() {
        let answer = json!({
            "content": [{"type": "thinking", "thinking": "", "signature": "abc"}],
            "stop_reason": "max_tokens"
        });
        let error = response_text(&answer).unwrap_err().to_string();
        assert!(error.contains("max_tokens"), "{error}");
    }

    #[test]
    fn test_answer_without_content() {
        let error = response_text(&json!({})).unwrap_err().to_string();
        assert!(error.contains("unknown"), "{error}");
    }
}
