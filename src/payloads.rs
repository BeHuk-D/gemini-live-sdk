use serde::{Deserialize, Serialize};

// ПОДКЛЮЧЕНИЕ

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct SetupMessage {
    pub setup: SetupConfig,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SetupConfig {
    pub model: String,
    pub generation_config: GenerationConfig,
    pub output_audio_transcription: EmptyObject,
    pub system_instruction: SystemInstruction,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    pub response_modalities: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Default)]
pub struct EmptyObject {}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct SystemInstruction {
    pub parts: Vec<Part>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Part {
    pub text: String,
}

// КОМУНИКАЦИЯ

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeInputMessage {
    pub realtime_input: RealtimeInput,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum RealtimeInput {
    Video(MediaData),
    Audio(MediaData),
    Text(String),
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaData {
    pub data: String,
    pub mime_type: String,
}

// ИМПЛЕМЕНТАЦИЯ КОМУНИКАЦИИ

impl RealtimeInputMessage {
    pub fn video(base64_data: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput::Video(MediaData {
                data: base64_data.into(),
                mime_type: mime_type.into(),
            }),
        }
    }

    pub fn audio(base64_data: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput::Audio(MediaData {
                data: base64_data.into(),
                mime_type: "audio/pcm;rate=16000".to_string(),
            }),
        }
    }

    pub fn text(text: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput::Text(text.into()),
        }
    }
}

