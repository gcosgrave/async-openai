#![cfg(feature = "response-types")]

use async_openai::types::responses::ResponseUsage;
use serde_json::json;

#[test]
fn usage_defaults_null_details() {
    let usage: ResponseUsage = serde_json::from_value(json!({
        "input_tokens": 10,
        "input_tokens_details": null,
        "output_tokens": 2,
        "output_tokens_details": null,
        "total_tokens": 12
    }))
    .unwrap();

    assert_eq!(usage.input_tokens, 10);
    assert_eq!(usage.input_tokens_details.cached_tokens, 0);
    assert_eq!(usage.output_tokens, 2);
    assert_eq!(usage.output_tokens_details.reasoning_tokens, 0);
}

#[test]
fn usage_defaults_missing_details() {
    let usage: ResponseUsage = serde_json::from_value(json!({
        "input_tokens": 10,
        "output_tokens": 2,
        "total_tokens": 12
    }))
    .unwrap();

    assert_eq!(usage.input_tokens_details.cached_tokens, 0);
    assert_eq!(usage.output_tokens_details.reasoning_tokens, 0);
}

#[test]
fn usage_defaults_null_detail_counts() {
    let usage: ResponseUsage = serde_json::from_value(json!({
        "input_tokens": 10,
        "input_tokens_details": {"cached_tokens": null, "audio_tokens": null},
        "output_tokens": 2,
        "output_tokens_details": {"reasoning_tokens": null, "text_tokens": null},
        "total_tokens": 12
    }))
    .unwrap();

    assert_eq!(usage.input_tokens_details.cached_tokens, 0);
    assert_eq!(usage.output_tokens_details.reasoning_tokens, 0);
}

#[test]
fn usage_preserves_explicit_details() {
    let value = json!({
        "input_tokens": 10,
        "input_tokens_details": {"cached_tokens": 4, "cache_write_tokens": 3},
        "output_tokens": 2,
        "output_tokens_details": {"reasoning_tokens": 1},
        "total_tokens": 12
    });
    let usage: ResponseUsage = serde_json::from_value(value.clone()).unwrap();

    assert_eq!(usage.input_tokens_details.cached_tokens, 4);
    assert_eq!(usage.output_tokens_details.reasoning_tokens, 1);
    assert_eq!(serde_json::to_value(usage).unwrap(), value);
}
