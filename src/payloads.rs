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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    pub response_modalities: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Default)]
pub struct EmptyObject {}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct SystemInstruction {
    pub parts: Vec<Part>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn serializes_text_input() {
        let value = serde_json::to_value(RealtimeInputMessage::text("Hello")).unwrap();
        assert_eq!(value, json!({"realtimeInput": {"text": "Hello"}}));
    }

    #[test]
    fn serializes_audio_input() {
        let value = serde_json::to_value(RealtimeInputMessage::audio("AAAA")).unwrap();
        assert_eq!(
            value,
            json!({"realtimeInput": {"audio": {"data": "AAAA", "mimeType": "audio/pcm;rate=16000"}}})
        );
    }

    #[test]
    fn serializes_video_input() {
        let value = serde_json::to_value(RealtimeInputMessage::video("BBBB", "image/jpeg")).unwrap();
        assert_eq!(
            value,
            json!({"realtimeInput": {"video": {"data": "BBBB", "mimeType": "image/jpeg"}}})
        );
    }

    #[test]
    fn serializes_setup_message() {
        let message = SetupMessage {
            setup: SetupConfig {
                model: "models/test-live".to_string(),
                generation_config: GenerationConfig {
                    response_modalities: vec!["AUDIO".to_string()],
                },
                output_audio_transcription: EmptyObject {},
                system_instruction: None,
            },
        };

        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(value["setup"]["model"], "models/test-live");
        assert_eq!(
            value["setup"]["generationConfig"]["responseModalities"],
            json!(["AUDIO"])
        );
        assert_eq!(value["setup"]["outputAudioTranscription"], json!({}));
        assert!(value["setup"].get("systemInstruction").is_none());
    }
}

