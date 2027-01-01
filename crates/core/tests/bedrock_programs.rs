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
            1,
            "{name}: a second model ID stands in the file"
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

#[test]
fn programs_read_the_answer_by_block_type() {
    for (name, source) in PROGRAMS {
        assert!(source.contains("response_text("), "{name}");
        assert!(!source.contains("_json[\"content\"]"), "{name}");
    }
}
