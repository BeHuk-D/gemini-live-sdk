use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Deserialize;
use crate::payloads::{EmptyObject, ToolCall};

#[allow(clippy::large_enum_variant)]
#[derive(Deserialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum ServerMessage {
    // 1. Ответ на setup: {"setupComplete": {}}
    SetupComplete {
        #[serde(rename = "setupComplete")]
        setup_complete: EmptyObject,
    },
    // 2. Контент от модели (аудио, текст, завершение хода)
    ServerContent {
        #[serde(rename = "serverContent")]
        server_content: ServerContentData,
        #[serde(rename = "usageMetadata")]
        usage_metadata: Option<UsageMetadata>,
    },
    UsageMetadata {
        #[serde(rename = "usageMetadata")]
        usage_metadata: UsageMetadata,
    },
    GoAway {
        #[serde(rename = "goAway")]
        go_away: GoAway,
    },
    SessionResumptionUpdate {
        #[serde(rename = "sessionResumptionUpdate")]
        session_resumption_update: SessionResumptionUpdate,
    },
    VoiceActivity {
        #[serde(rename = "voiceActivity")]
        voice_activity: VoiceActivity,
    },
    ToolCall {
        #[serde(rename = "toolCall")]
        tool_call: ToolCall,
    },
    ToolCallCancellation {
        #[serde(rename = "toolCallCancellation")]
        tool_call_cancellation: ToolCallCancellation,
    },
    // 3. Запасной вариант для любых других неизвестных полей от сервера
    Unknown(serde_json::Value),
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServerContentData {
    pub model_turn: Option<ModelTurn>,
    pub turn_complete: Option<bool>,
    pub generation_complete: Option<bool>,
    pub interrupted: Option<bool>,
    pub input_transcription: Option<Transcription>,
    pub interim_input_transcription: Option<Transcription>,
    pub output_transcription: Option<Transcription>,
    pub interaction_status: Option<String>,
    pub grounding_metadata: Option<serde_json::Value>,
}

#[derive(Deserialize, Debug, PartialEq)]
pub struct ModelTurn {
    #[serde(default)]
    pub parts: Vec<ResponsePart>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResponsePart {
    pub text: Option<String>,
    pub inline_data: Option<InlineData>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InlineData {
    pub mime_type: String,
    pub data: String, // Base64 аудио-чанк ответа
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioChunk {
    pub mime_type: String,
    pub data: Vec<u8>,
}

impl InlineData {
    pub fn decode(&self) -> Result<Vec<u8>, base64::DecodeError> {
        STANDARD.decode(&self.data)
    }
}

impl ModelTurn {
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .filter_map(|part| part.text.as_deref())
            .collect()
    }

    pub fn audio_chunks(&self) -> Result<Vec<AudioChunk>, base64::DecodeError> {
        self.parts
            .iter()
            .filter_map(|part| part.inline_data.as_ref())
            .map(|inline| {
                Ok(AudioChunk {
                    mime_type: inline.mime_type.clone(),
                    data: inline.decode()?,
                })
            })
            .collect()
    }
}

impl ServerContentData {
    pub fn text(&self) -> String {
        self.model_turn
            .as_ref()
            .map(ModelTurn::text)
            .unwrap_or_default()
    }

    pub fn audio_chunks(&self) -> Result<Vec<AudioChunk>, base64::DecodeError> {
        match &self.model_turn {
            Some(turn) => turn.audio_chunks(),
            None => Ok(Vec::new()),
        }
    }

    pub fn audio_bytes(&self) -> Result<Vec<u8>, base64::DecodeError> {
        let mut bytes = Vec::new();
        for chunk in self.audio_chunks()? {
            bytes.extend_from_slice(&chunk.data);
        }
        Ok(bytes)
    }

    pub fn input_transcription(&self) -> Option<&str> {
        self.input_transcription.as_ref().map(|t| t.text.as_str())
    }

    pub fn interim_input_transcription(&self) -> Option<&str> {
        self.interim_input_transcription
            .as_ref()
            .map(|t| t.text.as_str())
    }

    pub fn output_transcription(&self) -> Option<&str> {
        self.output_transcription.as_ref().map(|t| t.text.as_str())
    }

    pub fn is_turn_complete(&self) -> bool {
        self.turn_complete == Some(true)
    }

    pub fn is_interrupted(&self) -> bool {
        self.interrupted == Some(true)
    }
}

impl ServerMessage {
    pub fn server_content(&self) -> Option<&ServerContentData> {
        match self {
            Self::ServerContent { server_content, .. } => Some(server_content),
            _ => None,
        }
    }

    pub fn is_turn_complete(&self) -> bool {
        self.server_content()
            .is_some_and(ServerContentData::is_turn_complete)
    }
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Transcription {
    pub text: String,
    pub language_code: Option<String>,
    pub start_offset: Option<String>,
    pub end_offset: Option<String>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VoiceActivity {
    #[serde(rename = "type")]
    pub activity_type: Option<String>,
    pub audio_offset: Option<String>,
}

impl VoiceActivity {
    pub fn is_start(&self) -> bool {
        self.activity_type.as_deref() == Some("ACTIVITY_START")
    }

    pub fn is_end(&self) -> bool {
        self.activity_type.as_deref() == Some("ACTIVITY_END")
    }
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UsageMetadata {
    pub prompt_token_count: Option<u64>,
    pub response_token_count: Option<u64>,
    pub total_token_count: Option<u64>,
    pub cached_content_token_count: Option<u64>,
    pub thoughts_token_count: Option<u64>,
    pub tool_use_prompt_token_count: Option<u64>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GoAway {
    pub time_left: Option<String>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionResumptionUpdate {
    pub new_handle: Option<String>,
    #[serde(default)]
    pub resumable: bool,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallCancellation {
    #[serde(default)]
    pub ids: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_setup_complete() {
        let msg: ServerMessage = serde_json::from_str(r#"{"setupComplete":{}}"#).unwrap();
        assert!(matches!(msg, ServerMessage::SetupComplete { .. }));
    }

    #[test]
    fn parses_server_content() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"turnComplete":true,"generationComplete":true,"interrupted":false,"inputTranscription":{"text":"question"},"outputTranscription":{"text":"answer"},"modelTurn":{"parts":[{"text":"hi","inlineData":{"mimeType":"audio/pcm","data":"AAAA"}}]}}}"#,
        )
        .unwrap();

        let ServerMessage::ServerContent {
            server_content,
            usage_metadata,
        } = msg
        else {
            panic!("expected ServerContent");
        };
        assert!(usage_metadata.is_none());
        assert_eq!(server_content.turn_complete, Some(true));
        assert_eq!(server_content.generation_complete, Some(true));
        assert_eq!(server_content.interrupted, Some(false));
        assert_eq!(
            server_content.input_transcription.unwrap().text,
            "question"
        );
        assert_eq!(
            server_content.output_transcription.unwrap().text,
            "answer"
        );

        let part = &server_content.model_turn.unwrap().parts[0];
        assert_eq!(part.text.as_deref(), Some("hi"));
        let inline_data = part.inline_data.as_ref().unwrap();
        assert_eq!(inline_data.mime_type, "audio/pcm");
        assert_eq!(inline_data.decode().unwrap(), vec![0, 0, 0]);
    }

    #[test]
    fn parses_usage_metadata_alone() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"usageMetadata":{"promptTokenCount":10,"responseTokenCount":20,"totalTokenCount":30}}"#,
        )
        .unwrap();
        let ServerMessage::UsageMetadata { usage_metadata } = msg else {
            panic!("expected UsageMetadata");
        };
        assert_eq!(usage_metadata.prompt_token_count, Some(10));
        assert_eq!(usage_metadata.response_token_count, Some(20));
        assert_eq!(usage_metadata.total_token_count, Some(30));
    }

    #[test]
    fn parses_server_content_with_usage_metadata() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"turnComplete":true},"usageMetadata":{"totalTokenCount":42}}"#,
        )
        .unwrap();
        let ServerMessage::ServerContent {
            server_content,
            usage_metadata,
        } = msg
        else {
            panic!("expected ServerContent");
        };
        assert_eq!(server_content.turn_complete, Some(true));
        assert_eq!(usage_metadata.unwrap().total_token_count, Some(42));
    }

    #[test]
    fn parses_go_away() {
        let msg: ServerMessage = serde_json::from_str(r#"{"goAway":{"timeLeft":"5s"}}"#).unwrap();
        let ServerMessage::GoAway { go_away } = msg else {
            panic!("expected GoAway");
        };
        assert_eq!(go_away.time_left.as_deref(), Some("5s"));
    }

    #[test]
    fn parses_session_resumption_update() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"sessionResumptionUpdate":{"newHandle":"3fdab9a9","resumable":true}}"#,
        )
        .unwrap();
        let ServerMessage::SessionResumptionUpdate {
            session_resumption_update,
        } = msg
        else {
            panic!("expected SessionResumptionUpdate");
        };
        assert_eq!(
            session_resumption_update.new_handle.as_deref(),
            Some("3fdab9a9")
        );
        assert!(session_resumption_update.resumable);
    }

    #[test]
    fn exposes_decoded_audio_and_text_helpers() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"turnComplete":true,"inputTranscription":{"text":"in"},"outputTranscription":{"text":"out"},"modelTurn":{"parts":[{"text":"Hello "},{"text":"world"},{"inlineData":{"mimeType":"audio/pcm;rate=16000","data":"AAEC"}},{"inlineData":{"mimeType":"audio/pcm;rate=16000","data":"BAU="}}]}}}"#,
        )
        .unwrap();

        assert!(msg.is_turn_complete());
        let content = msg.server_content().unwrap();
        assert_eq!(content.text(), "Hello world");
        assert_eq!(content.input_transcription(), Some("in"));
        assert_eq!(content.output_transcription(), Some("out"));
        assert!(!content.is_interrupted());

        let chunks = content.audio_chunks().unwrap();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].mime_type, "audio/pcm;rate=16000");
        assert_eq!(chunks[0].data, vec![0, 1, 2]);
        assert_eq!(chunks[1].data, vec![4, 5]);
        assert_eq!(content.audio_bytes().unwrap(), vec![0, 1, 2, 4, 5]);
    }

    #[test]
    fn empty_content_helpers_return_empty_values() {
        let msg: ServerMessage = serde_json::from_str(r#"{"serverContent":{}}"#).unwrap();
        assert!(!msg.is_turn_complete());
        let content = msg.server_content().unwrap();
        assert_eq!(content.text(), "");
        assert!(content.audio_chunks().unwrap().is_empty());
        assert!(content.audio_bytes().unwrap().is_empty());
        assert_eq!(content.input_transcription(), None);
        assert_eq!(content.output_transcription(), None);
    }

    #[test]
    fn parses_voice_activity() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"voiceActivity":{"audioOffset":"0.2s","type":"ACTIVITY_START"}}"#,
        )
        .unwrap();
        let ServerMessage::VoiceActivity { voice_activity } = msg else {
            panic!("expected VoiceActivity");
        };
        assert!(voice_activity.is_start());
        assert!(!voice_activity.is_end());
        assert_eq!(voice_activity.audio_offset.as_deref(), Some("0.2s"));
    }

    #[test]
    fn parses_interim_transcription() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"serverContent":{"interimInputTranscription":{"text":"hel","languageCode":"en"},"interactionStatus":"IN_PROGRESS"}}"#,
        )
        .unwrap();
        let content = msg.server_content().unwrap();
        assert_eq!(content.interim_input_transcription(), Some("hel"));
        assert_eq!(content.interaction_status.as_deref(), Some("IN_PROGRESS"));
    }

    #[test]
    fn parses_tool_call() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"toolCall":{"functionCalls":[{"id":"call_1","name":"get_weather","args":{"city":"Москва"}}]}}"#,
        )
        .unwrap();
        let ServerMessage::ToolCall { tool_call } = msg else {
            panic!("expected ToolCall");
        };
        assert_eq!(tool_call.function_calls.len(), 1);
        let call = &tool_call.function_calls[0];
        assert_eq!(call.id, "call_1");
        assert_eq!(call.name, "get_weather");
        assert_eq!(call.args["city"], "Москва");
    }

    #[test]
    fn parses_tool_call_cancellation() {
        let msg: ServerMessage = serde_json::from_str(
            r#"{"toolCallCancellation":{"ids":["call_1","call_2"]}}"#,
        )
        .unwrap();
        let ServerMessage::ToolCallCancellation {
            tool_call_cancellation,
        } = msg
        else {
            panic!("expected ToolCallCancellation");
        };
        assert_eq!(tool_call_cancellation.ids, ["call_1", "call_2"]);
    }

    #[test]
    fn parses_unknown_message_as_fallback() {
        for raw in [r#"{}"#, r#"{"notAMessage":{"x":1}}"#] {
            let msg: ServerMessage = serde_json::from_str(raw).unwrap();
            assert!(matches!(msg, ServerMessage::Unknown(_)));
        }
    }
}
