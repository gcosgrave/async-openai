use serde::{Deserialize, Deserializer, Serialize};

/// OpenAI-compatible servers such as LiteLLM send `null` or omit usage details that OpenAI always sends.
fn null_as_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, PartialEq)]
pub struct InputTokenDetails {
    /// The number of tokens that were retrieved from the cache.
    /// [More on prompt caching](https://platform.openai.com/docs/guides/prompt-caching).
    #[serde(default, deserialize_with = "null_as_default")]
    pub cached_tokens: u32,
    /// The number of input tokens that were written to the cache.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<i64>,
    /// A breakdown of `cache_write_tokens` by cache lifetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens_details: Option<CacheWriteTokenDetails>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct CacheWriteTokenDetails {
    /// The number of input tokens written to the cache with a 30-minute lifetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_30m_tokens: Option<i64>,
    /// The number of input tokens written to the cache with a 12-hour lifetime.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_12h_tokens: Option<i64>,
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, PartialEq)]
pub struct OutputTokenDetails {
    /// The number of reasoning tokens.
    #[serde(default, deserialize_with = "null_as_default")]
    pub reasoning_tokens: u32,
}

/// Usage statistics for a response.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct ResponseUsage {
    /// The number of input tokens.
    pub input_tokens: u32,
    /// A detailed breakdown of the input tokens.
    #[serde(default, deserialize_with = "null_as_default")]
    pub input_tokens_details: InputTokenDetails,
    /// The number of output tokens.
    pub output_tokens: u32,
    /// A detailed breakdown of the output tokens.
    #[serde(default, deserialize_with = "null_as_default")]
    pub output_tokens_details: OutputTokenDetails,
    /// The total number of tokens used.
    pub total_tokens: u32,
}
