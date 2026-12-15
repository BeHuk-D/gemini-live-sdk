use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Deserialize;
use crate::payloads::EmptyObject;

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
    pub output_transcription: Option<Transcription>,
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

impl InlineData {
    pub fn decode(&self) -> Result<Vec<u8>, base64::DecodeError> {
        STANDARD.decode(&self.data)
    }
}

#[derive(Deserialize, Debug, PartialEq)]
pub struct Transcription {
    pub text: String,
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
    fn parses_unknown_message_as_fallback() {
        for raw in [r#"{}"#, r#"{"toolCall":{"functionCalls":[]}}"#] {
            let msg: ServerMessage = serde_json::from_str(raw).unwrap();
            assert!(matches!(msg, ServerMessage::Unknown(_)));
        }
    }
}
