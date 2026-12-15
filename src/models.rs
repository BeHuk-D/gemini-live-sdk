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