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
/// Each error names the stop reason.
///
/// - The answer is not complete: `max_tokens` is used up, also by thinking
///   alone, the context window is full (`model_context_window_exceeded`), or
///   the model stopped for anything else than the end of its answer.
/// - The model declined to answer (`refusal`).
/// - The answer holds no text: [`Error::Provider`].
///
/// The first two are not retryable: the same request would end the same way.
pub fn response_text(response: &Value) -> Result<String> {
    let reason = response["stop_reason"].as_str();
    match reason {
        None | Some("end_turn" | "stop_sequence") => {}
        Some("refusal") => {
            return Err(Error::new(
                "the model declined to answer (stop reason: refusal)",
            ));
        }
        Some(other) => {
            return Err(Error::new(format!(
                "the answer is not complete (stop reason: {other})"
            )));
        }
    }

    let text: String = response["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "text")
        .filter_map(|block| block["text"].as_str())
        .collect();

    if text.trim().is_empty() {
        let reason = reason.unwrap_or("unknown");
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
    fn test_cut_off_or_declined_answer_is_an_error() {
        for reason in ["max_tokens", "model_context_window_exceeded", "refusal"] {
            let answer = json!({
                "content": [{"type": "text", "text": "The capital is"}],
                "stop_reason": reason
            });
            let error = response_text(&answer).unwrap_err();
            assert!(error.to_string().contains(reason), "{error}");
            assert!(!error.is_retryable(), "{reason}: the same request again");
        }
    }

    #[test]
    fn test_finished_answer() {
        for reason in ["end_turn", "stop_sequence"] {
            let answer = json!({
                "content": [{"type": "text", "text": "Tokyo"}],
                "stop_reason": reason
            });
            assert_eq!(response_text(&answer).unwrap(), "Tokyo");
        }
    }

    #[test]
    fn test_blank_text_is_no_text() {
        let answer = json!({
            "content": [{"type": "text", "text": " \n"}],
            "stop_reason": "end_turn"
        });
        let error = response_text(&answer).unwrap_err().to_string();
        assert!(error.contains("no text"), "{error}");
    }

    #[test]
    fn test_answer_without_content() {
        let error = response_text(&json!({})).unwrap_err().to_string();
        assert!(error.contains("unknown"), "{error}");
    }
}
