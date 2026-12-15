use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};

pub const AUDIO_PCM_16K_MIME: &str = "audio/pcm;rate=16000";
pub const IMAGE_JPEG_MIME: &str = "image/jpeg";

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
    pub input_audio_transcription: Option<EmptyObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_resumption: Option<SessionResumptionConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realtime_input_config: Option<RealtimeInputConfig>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeInputConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_activity_detection: Option<AutomaticActivityDetection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_coverage: Option<TurnCoverage>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TurnCoverage {
    TurnCoverageUnspecified,
    TurnIncludesOnlyActivity,
    TurnIncludesAllInput,
    TurnIncludesAudioActivityAndAllVideo,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutomaticActivityDetection {
    pub disabled: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionResumptionConfig {
    pub handle: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    pub response_modalities: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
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

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<MediaData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<MediaData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_stream_end: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_start: Option<EmptyObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_end: Option<EmptyObject>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaData {
    pub data: String,
    pub mime_type: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientContentMessage {
    pub client_content: ClientContent,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ClientContent {
    pub turns: Vec<ClientTurn>,
    pub turn_complete: bool,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct ClientTurn {
    pub role: String,
    pub parts: Vec<Part>,
}

// ИМПЛЕМЕНТАЦИЯ КОММУНИКАЦИИ

impl RealtimeInputMessage {
    pub fn video(base64_data: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput {
                video: Some(MediaData {
                    data: base64_data.into(),
                    mime_type: mime_type.into(),
                }),
                ..Default::default()
            },
        }
    }

    pub fn video_bytes(bytes: impl AsRef<[u8]>, mime_type: impl Into<String>) -> Self {
        Self::video(STANDARD.encode(bytes.as_ref()), mime_type)
    }

    pub fn audio(base64_data: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput {
                audio: Some(MediaData {
                    data: base64_data.into(),
                    mime_type: AUDIO_PCM_16K_MIME.to_string(),
                }),
                ..Default::default()
            },
        }
    }

    pub fn audio_bytes(pcm: impl AsRef<[u8]>) -> Self {
        Self::audio(STANDARD.encode(pcm.as_ref()))
    }

    pub fn text(text: impl Into<String>) -> Self {
        Self {
            realtime_input: RealtimeInput {
                text: Some(text.into()),
                ..Default::default()
            },
        }
    }

    pub fn audio_stream_end() -> Self {
        Self {
            realtime_input: RealtimeInput {
                audio_stream_end: Some(true),
                ..Default::default()
            },
        }
    }

    pub fn activity_start() -> Self {
        Self {
            realtime_input: RealtimeInput {
                activity_start: Some(EmptyObject {}),
                ..Default::default()
            },
        }
    }

    pub fn activity_end() -> Self {
        Self {
            realtime_input: RealtimeInput {
                activity_end: Some(EmptyObject {}),
                ..Default::default()
            },
        }
    }
}

impl ClientContentMessage {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            client_content: ClientContent {
                turns: vec![ClientTurn {
                    role: "user".to_string(),
                    parts: vec![Part { text: text.into() }],
                }],
                turn_complete: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn setup_config() -> SetupConfig {
        SetupConfig {
            model: "models/test-live".to_string(),
            generation_config: GenerationConfig {
                response_modalities: vec!["AUDIO".to_string()],
            },
            output_audio_transcription: EmptyObject {},
            input_audio_transcription: None,
            system_instruction: None,
            session_resumption: None,
            realtime_input_config: None,
        }
    }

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
    fn serializes_audio_bytes_as_base64() {
        let value = serde_json::to_value(RealtimeInputMessage::audio_bytes([0u8, 1, 2])).unwrap();
        assert_eq!(
            value,
            json!({"realtimeInput": {"audio": {"data": "AAEC", "mimeType": "audio/pcm;rate=16000"}}})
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
    fn serializes_audio_stream_end() {
        let value = serde_json::to_value(RealtimeInputMessage::audio_stream_end()).unwrap();
        assert_eq!(value, json!({"realtimeInput": {"audioStreamEnd": true}}));
    }

    #[test]
    fn serializes_activity_markers() {
        assert_eq!(
            serde_json::to_value(RealtimeInputMessage::activity_start()).unwrap(),
            json!({"realtimeInput": {"activityStart": {}}})
        );
        assert_eq!(
            serde_json::to_value(RealtimeInputMessage::activity_end()).unwrap(),
            json!({"realtimeInput": {"activityEnd": {}}})
        );
    }

    #[test]
    fn serializes_client_content_turn() {
        let value = serde_json::to_value(ClientContentMessage::text("Hello")).unwrap();
        assert_eq!(
            value,
            json!({
                "clientContent": {
                    "turns": [{"role": "user", "parts": [{"text": "Hello"}]}],
                    "turnComplete": true
                }
            })
        );
    }

    #[test]
    fn serializes_setup_message() {
        let value = serde_json::to_value(SetupMessage { setup: setup_config() }).unwrap();
        assert_eq!(value["setup"]["model"], "models/test-live");
        assert_eq!(
            value["setup"]["generationConfig"]["responseModalities"],
            json!(["AUDIO"])
        );
        assert_eq!(value["setup"]["outputAudioTranscription"], json!({}));
        assert!(value["setup"].get("systemInstruction").is_none());
        assert!(value["setup"].get("sessionResumption").is_none());
        assert!(value["setup"].get("inputAudioTranscription").is_none());
    }

    #[test]
    fn serializes_optional_setup_fields() {
        let mut config = setup_config();
        config.input_audio_transcription = Some(EmptyObject {});
        config.system_instruction = Some(SystemInstruction {
            parts: vec![Part {
                text: "Be concise".to_string(),
            }],
        });
        config.session_resumption = Some(SessionResumptionConfig {
            handle: "abc".to_string(),
        });
        config.realtime_input_config = Some(RealtimeInputConfig {
            automatic_activity_detection: Some(AutomaticActivityDetection { disabled: true }),
            turn_coverage: Some(TurnCoverage::TurnIncludesAllInput),
        });

        let value = serde_json::to_value(SetupMessage { setup: config }).unwrap();
        assert_eq!(value["setup"]["inputAudioTranscription"], json!({}));
        assert_eq!(
            value["setup"]["systemInstruction"],
            json!({"parts": [{"text": "Be concise"}]})
        );
        assert_eq!(
            value["setup"]["sessionResumption"],
            json!({"handle": "abc"})
        );
        assert_eq!(
            value["setup"]["realtimeInputConfig"],
            json!({
                "automaticActivityDetection": {"disabled": true},
                "turnCoverage": "TURN_INCLUDES_ALL_INPUT"
            })
        );
    }
}
