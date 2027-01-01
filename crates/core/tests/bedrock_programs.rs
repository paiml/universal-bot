//! Keeps the programs that call AWS Bedrock in step with the model they name.
//!
//! Nothing here calls AWS. The sources are read as text, so a program that
//! falls back to an ended model or to a refused parameter fails the test.

use universal_bot_core::config::DEFAULT_MODEL;

const PROGRAMS: &[(&str, &str)] = &[
    (
        "interactive_cli",
        include_str!("../examples/interactive_cli.rs"),
    ),
    (
        "step_by_step_demo",
        include_str!("../examples/step_by_step_demo.rs"),
    ),
    (
        "bedrock_integration",
        include_str!("../examples/bedrock_integration.rs"),
    ),
    (
        "bedrock_yaml_demo",
        include_str!("../examples/bedrock_yaml_demo.rs"),
    ),
    (
        "universal-bot-cli",
        include_str!("../src/bin/universal-bot-cli.rs"),
    ),
];

#[test]
fn programs_name_the_default_model() {
    let constant = format!("const CLAUDE_MODEL_ID: &str = \"{DEFAULT_MODEL}\";");
    for (name, source) in PROGRAMS {
        assert!(source.contains(&constant), "{name}: other model constant");
        assert!(
            source.contains(".model_id(CLAUDE_MODEL_ID)"),
            "{name}: the call does not use the constant"
        );
        assert_eq!(
            source.matches("anthropic.claude-").count(),
            source.matches(&format!("\"{DEFAULT_MODEL}\"")).count(),
            "{name}: another model ID stands in the file"
        );
    }
}

#[test]
fn programs_send_no_sampling_parameters() {
    for (name, source) in PROGRAMS {
        for key in ["temperature", "top_p", "top_k"] {
            assert!(
                !source.contains(&format!("\"{key}\"")),
                "{name}: the model refuses {key}"
            );
        }
    }
}

/// Ways to reach into the content of an answer without `response_text`.
/// What holds the answer may have any name, so no name stands here.
fn reads_content_itself(source: &str) -> bool {
    let code: String = source.split_whitespace().collect();
    // the content of a request, which a test in `interactive_cli` looks at
    let code = code.replace("[\"messages\"][0][\"content\"]", "");
    ["[\"content\"]", "get(\"content\")", "/content"]
        .iter()
        .any(|way| code.contains(way))
}

#[test]
fn programs_read_the_answer_by_block_type() {
    for (name, source) in PROGRAMS {
        let calls = source.matches(".invoke_model()").count();
        assert!(calls > 0, "{name}: no Bedrock call found");
        assert_eq!(
            source.matches("response_text(&").count(),
            calls,
            "{name}: one response_text for each Bedrock call"
        );
        assert!(!reads_content_itself(source), "{name}");
    }
}

#[test]
fn an_answer_read_by_position_is_found_under_any_name() {
    for line in [
        r#"response_json["content"][0]["text"]"#,
        r#"body["content"][0]["text"]"#,
        "answer\n    [\"content\"]\n    [0]",
        r#"x.get("content")"#,
        r#"x.pointer("/content/0/text")"#,
    ] {
        assert!(reads_content_itself(line), "{line}");
    }
    assert!(!reads_content_itself(r#"json!({"content": prompt})"#));
}
