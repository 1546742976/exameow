use super::client::AIClient;
use crate::error::CoreError;
use serde::{Deserialize, Serialize};
/// A single turn of a chat-completions conversation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub content: String,
}

/// Streamed chat events emitted to the frontend (Tauri `Channel` payload and
/// the normalized SSE frame body used by Axum).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ChatEvent {
    Delta {
        text: String,
    },
    Done,
    Error {
        message: String,
    },
}

pub fn stream_chat_events(
    client: AIClient,
    messages: Vec<ChatMessage>,
    model: String,
) -> impl futures_util::Stream<Item = Result<ChatEvent, CoreError>> + Send {
    use futures_util::StreamExt;
    async_stream::try_stream! {
        let mut stream = client.chat_messages_stream(messages, &model).await?;
        while let Some(text) = stream.next().await {
            yield ChatEvent::Delta { text: text? };
        }
        yield ChatEvent::Done;
    }
}
