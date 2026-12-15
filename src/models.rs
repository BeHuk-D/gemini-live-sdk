use serde::Deserialize;
use crate::payloads::EmptyObject;

#[derive(Deserialize, Debug)]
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
    },
    // 3. Запасной вариант для любых других неизвестных полей от сервера
    Unknown(serde_json::Value),
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ServerContentData {
    pub model_turn: Option<ModelTurn>,
    pub turn_complete: Option<bool>,
    pub interrupted: Option<bool>,
    pub output_transcription: Option<Transcription>,
}

#[derive(Deserialize, Debug)]
pub struct ModelTurn {
    pub parts: Vec<ResponsePart>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResponsePart {
    pub text: Option<String>,
    pub inline_data: Option<InlineData>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InlineData {
    pub mime_type: String,
    pub data: String, // Base64 аудио-чанк ответа
}

#[derive(Deserialize, Debug)]
pub struct Transcription {
    pub text: String,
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
            r#"{"serverContent":{"turnComplete":true,"modelTurn":{"parts":[{"text":"hi","inlineData":{"mimeType":"audio/pcm","data":"AAAA"}}]},"outputTranscription":{"text":"yo"}}}"#,
        )
        .unwrap();

        let ServerMessage::ServerContent { server_content } = msg else {
            panic!("expected ServerContent");
        };
        assert_eq!(server_content.turn_complete, Some(true));
        assert_eq!(server_content.output_transcription.unwrap().text, "yo");

        let part = &server_content.model_turn.unwrap().parts[0];
        assert_eq!(part.text.as_deref(), Some("hi"));
        let inline_data = part.inline_data.as_ref().unwrap();
        assert_eq!(inline_data.mime_type, "audio/pcm");
        assert_eq!(inline_data.data, "AAAA");
    }

    #[test]
    fn parses_unknown_message_as_fallback() {
        let msg: ServerMessage = serde_json::from_str(r#"{"goAway":{"timeLeft":"5s"}}"#).unwrap();
        assert!(matches!(msg, ServerMessage::Unknown(_)));
    }
}