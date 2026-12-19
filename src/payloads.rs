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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_audio_transcription: Option<AudioTranscriptionConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_audio_transcription: Option<AudioTranscriptionConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_resumption: Option<SessionResumptionConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realtime_input_config: Option<RealtimeInputConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window_compression: Option<ContextWindowCompressionConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proactivity: Option<ProactivityConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionResumptionConfig {
    pub handle: String,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    pub response_modalities: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate_count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speech_config: Option<SpeechConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_config: Option<ThinkingConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_resolution: Option<MediaResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_affective_dialog: Option<bool>,
}

impl Default for GenerationConfig {
    fn default() -> Self {
        Self {
            response_modalities: vec!["AUDIO".to_string()],
            temperature: None,
            top_p: None,
            top_k: None,
            max_output_tokens: None,
            candidate_count: None,
            seed: None,
            presence_penalty: None,
            frequency_penalty: None,
            speech_config: None,
            thinking_config: None,
            media_resolution: None,
            enable_affective_dialog: None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SpeechConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_config: Option<VoiceConfig>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct VoiceConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prebuilt_voice_config: Option<PrebuiltVoiceConfig>,
}

impl VoiceConfig {
    pub fn prebuilt(voice_name: impl Into<String>) -> Self {
        Self {
            voice: None,
            prebuilt_voice_config: Some(PrebuiltVoiceConfig {
                voice_name: Some(voice_name.into()),
            }),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrebuiltVoiceConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_name: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ThinkingConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_level: Option<ThinkingLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_budget: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_thoughts: Option<bool>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ThinkingLevel {
    ThinkingLevelUnspecified,
    Minimal,
    Low,
    Medium,
    High,
    Xhigh,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum MediaResolution {
    #[serde(rename = "MEDIA_RESOLUTION_UNSPECIFIED")]
    Unspecified,
    #[serde(rename = "MEDIA_RESOLUTION_LOW")]
    Low,
    #[serde(rename = "MEDIA_RESOLUTION_MEDIUM")]
    Medium,
    #[serde(rename = "MEDIA_RESOLUTION_HIGH")]
    High,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AudioTranscriptionConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diarization: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_vocabulary: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adaptation_phrases: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_timestamp: Option<bool>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeInputConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automatic_activity_detection: Option<AutomaticActivityDetection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_handling: Option<ActivityHandling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_coverage: Option<TurnCoverage>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AutomaticActivityDetection {
    pub disabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_of_speech_sensitivity: Option<StartSensitivity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_of_speech_sensitivity: Option<EndSensitivity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix_padding_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silence_duration_ms: Option<i32>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StartSensitivity {
    StartSensitivityUnspecified,
    High,
    Low,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EndSensitivity {
    EndSensitivityUnspecified,
    High,
    Low,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActivityHandling {
    ActivityHandlingUnspecified,
    StartOfActivityInterrupts,
    NoInterruption,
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
pub struct ContextWindowCompressionConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sliding_window: Option<SlidingWindow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_tokens: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct SlidingWindow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_tokens: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProactivityConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proactive_audio: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proactive_video: Option<bool>,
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

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub function_declarations: Vec<FunctionDeclaration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub google_search: Option<EmptyObject>,
}

impl Tool {
    pub fn new(function_declarations: Vec<FunctionDeclaration>) -> Self {
        Self {
            function_declarations,
            google_search: None,
        }
    }

    pub fn google_search() -> Self {
        Self {
            function_declarations: Vec::new(),
            google_search: Some(EmptyObject {}),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FunctionDeclaration {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behavior: Option<FunctionBehavior>,
}

impl FunctionDeclaration {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: Some(description.into()),
            parameters: None,
            response: None,
            behavior: None,
        }
    }

    pub fn with_parameters(mut self, parameters: impl Into<serde_json::Value>) -> Self {
        self.parameters = Some(parameters.into());
        self
    }

    pub fn with_response(mut self, response: impl Into<serde_json::Value>) -> Self {
        self.response = Some(response.into());
        self
    }

    pub fn blocking(mut self) -> Self {
        self.behavior = Some(FunctionBehavior::Blocking);
        self
    }

    pub fn non_blocking(mut self) -> Self {
        self.behavior = Some(FunctionBehavior::NonBlocking);
        self
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FunctionBehavior {
    Blocking,
    NonBlocking,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ToolCall {
    #[serde(default)]
    pub function_calls: Vec<FunctionCall>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FunctionCall {
    #[serde(default)]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

impl FunctionCall {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        args: impl Into<serde_json::Value>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            args: args.into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FunctionResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub response: serde_json::Value,
}

impl FunctionResponse {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        response: impl Into<serde_json::Value>,
    ) -> Self {
        let id = id.into();
        Self {
            id: (!id.is_empty()).then_some(id),
            name: name.into(),
            response: normalize_tool_response(response.into()),
        }
    }

    pub fn from_call(call: &FunctionCall, response: impl Into<serde_json::Value>) -> Self {
        Self::new(call.id.clone(), call.name.clone(), response)
    }
}

fn normalize_tool_response(value: serde_json::Value) -> serde_json::Value {
    if value.is_object() {
        value
    } else {
        serde_json::json!({"result": value})
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ToolResponse {
    #[serde(default)]
    pub function_responses: Vec<FunctionResponse>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolResponseMessage {
    pub tool_response: ToolResponse,
}

impl ToolResponseMessage {
    pub fn new(function_responses: Vec<FunctionResponse>) -> Self {
        Self {
            tool_response: ToolResponse {
                function_responses,
            },
        }
    }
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

impl ClientTurn {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            parts: vec![Part { text: text.into() }],
        }
    }

    pub fn model(text: impl Into<String>) -> Self {
        Self {
            role: "model".to_string(),
            parts: vec![Part { text: text.into() }],
        }
    }
}

impl ClientContentMessage {
    pub fn text(text: impl Into<String>) -> Self {
        Self::turns(vec![ClientTurn::user(text)], true)
    }

    pub fn turns(turns: Vec<ClientTurn>, turn_complete: bool) -> Self {
        Self {
            client_content: ClientContent {
                turns,
                turn_complete,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn assert_f64(value: &serde_json::Value, expected: f64) {
        let actual = value.as_f64().unwrap();
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }

    fn setup_config() -> SetupConfig {
        SetupConfig {
            model: "models/test-live".to_string(),
            generation_config: GenerationConfig::default(),
            output_audio_transcription: Some(AudioTranscriptionConfig::default()),
            input_audio_transcription: None,
            system_instruction: None,
            session_resumption: None,
            realtime_input_config: None,
            context_window_compression: None,
            proactivity: None,
            tools: None,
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
    fn serializes_client_content_history() {
        let value = serde_json::to_value(ClientContentMessage::turns(
            vec![ClientTurn::user("Hi"), ClientTurn::model("Hello")],
            false,
        ))
        .unwrap();
        assert_eq!(
            value,
            json!({
                "clientContent": {
                    "turns": [
                        {"role": "user", "parts": [{"text": "Hi"}]},
                        {"role": "model", "parts": [{"text": "Hello"}]}
                    ],
                    "turnComplete": false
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
        assert!(value["setup"].get("realtimeInputConfig").is_none());
    }

    #[test]
    fn serializes_function_declarations_in_setup() {
        let declaration = FunctionDeclaration::new("get_weather", "Weather for a city")
            .with_parameters(json!({
                "type": "OBJECT",
                "properties": {
                    "city": {"type": "STRING", "description": "City name"}
                },
                "required": ["city"]
            }))
            .with_response(json!({
                "type": "OBJECT",
                "properties": {"temp": {"type": "STRING"}}
            }))
            .non_blocking();
        let builder = crate::socket::SocketBuilder::new("key", "models/test-live")
            .with_function_declarations(vec![declaration]);
        let value = serde_json::to_value(builder.setup_message()).unwrap();
        assert_eq!(
            value["setup"]["tools"],
            json!([{
                "functionDeclarations": [{
                    "name": "get_weather",
                    "description": "Weather for a city",
                    "parameters": {
                        "type": "OBJECT",
                        "properties": {
                            "city": {"type": "STRING", "description": "City name"}
                        },
                        "required": ["city"]
                    },
                    "response": {
                        "type": "OBJECT",
                        "properties": {"temp": {"type": "STRING"}}
                    },
                    "behavior": "NON_BLOCKING"
                }]
            }])
        );
    }

    #[test]
    fn serializes_tool_response() {
        let response = FunctionResponse::from_call(
            &FunctionCall::new("call_1", "get_time", json!({})),
            "12:30",
        );
        let value = serde_json::to_value(ToolResponseMessage::new(vec![response])).unwrap();
        assert_eq!(
            value,
            json!({
                "toolResponse": {
                    "functionResponses": [{
                        "id": "call_1",
                        "name": "get_time",
                        "response": {"result": "12:30"}
                    }]
                }
            })
        );
    }

    #[test]
    fn keeps_object_tool_response_and_omits_empty_id() {
        let response = FunctionResponse::new("", "ping", json!({"ok": true}));
        let value = serde_json::to_value(response).unwrap();
        assert_eq!(
            value,
            json!({"name": "ping", "response": {"ok": true}})
        );
    }

    #[test]
    fn serializes_generation_config() {
        let config = GenerationConfig {
            response_modalities: vec!["AUDIO".to_string(), "TEXT".to_string()],
            temperature: Some(0.7),
            top_p: Some(0.9),
            top_k: Some(40),
            max_output_tokens: Some(1024),
            candidate_count: Some(1),
            seed: Some(42),
            presence_penalty: Some(0.1),
            frequency_penalty: Some(0.2),
            speech_config: Some(SpeechConfig {
                language_code: Some("ru-RU".to_string()),
                voice_config: Some(VoiceConfig::prebuilt("Kore")),
            }),
            thinking_config: Some(ThinkingConfig {
                thinking_level: Some(ThinkingLevel::High),
                thinking_budget: Some(512),
                include_thoughts: Some(true),
            }),
            media_resolution: Some(MediaResolution::Medium),
            enable_affective_dialog: Some(true),
        };

        let value = serde_json::to_value(&config).unwrap();
        assert_eq!(value["responseModalities"], json!(["AUDIO", "TEXT"]));
        assert_f64(&value["temperature"], 0.7);
        assert_f64(&value["topP"], 0.9);
        assert_eq!(value["topK"], 40);
        assert_eq!(value["maxOutputTokens"], 1024);
        assert_eq!(value["candidateCount"], 1);
        assert_eq!(value["seed"], 42);
        assert_f64(&value["presencePenalty"], 0.1);
        assert_f64(&value["frequencyPenalty"], 0.2);
        assert_eq!(
            value["speechConfig"],
            json!({
                "languageCode": "ru-RU",
                "voiceConfig": {"prebuiltVoiceConfig": {"voiceName": "Kore"}}
            })
        );
        assert_eq!(
            value["thinkingConfig"],
            json!({
                "thinkingLevel": "HIGH",
                "thinkingBudget": 512,
                "includeThoughts": true
            })
        );
        assert_eq!(value["mediaResolution"], "MEDIA_RESOLUTION_MEDIUM");
        assert_eq!(value["enableAffectiveDialog"], true);
    }

    #[test]
    fn serializes_optional_setup_fields() {
        let mut config = setup_config();
        config.input_audio_transcription = Some(AudioTranscriptionConfig {
            language_codes: Some(vec!["ru-RU".to_string()]),
            diarization: Some(true),
            ..Default::default()
        });
        config.output_audio_transcription = Some(AudioTranscriptionConfig {
            mode: Some("SMART".to_string()),
            ..Default::default()
        });
        config.system_instruction = Some(SystemInstruction {
            parts: vec![Part {
                text: "Be concise".to_string(),
            }],
        });
        config.session_resumption = Some(SessionResumptionConfig {
            handle: "abc".to_string(),
        });
        config.realtime_input_config = Some(RealtimeInputConfig {
            automatic_activity_detection: Some(AutomaticActivityDetection {
                disabled: true,
                start_of_speech_sensitivity: Some(StartSensitivity::High),
                end_of_speech_sensitivity: Some(EndSensitivity::Low),
                prefix_padding_ms: Some(100),
                silence_duration_ms: Some(500),
            }),
            activity_handling: Some(ActivityHandling::StartOfActivityInterrupts),
            turn_coverage: Some(TurnCoverage::TurnIncludesAllInput),
        });
        config.context_window_compression = Some(ContextWindowCompressionConfig {
            sliding_window: Some(SlidingWindow {
                target_tokens: Some("4096".to_string()),
            }),
            trigger_tokens: Some("8192".to_string()),
        });
        config.proactivity = Some(ProactivityConfig {
            proactive_audio: Some(true),
            proactive_video: Some(false),
        });

        let value = serde_json::to_value(SetupMessage { setup: config }).unwrap();
        assert_eq!(
            value["setup"]["inputAudioTranscription"],
            json!({"languageCodes": ["ru-RU"], "diarization": true})
        );
        assert_eq!(
            value["setup"]["outputAudioTranscription"],
            json!({"mode": "SMART"})
        );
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
                "automaticActivityDetection": {
                    "disabled": true,
                    "startOfSpeechSensitivity": "HIGH",
                    "endOfSpeechSensitivity": "LOW",
                    "prefixPaddingMs": 100,
                    "silenceDurationMs": 500
                },
                "activityHandling": "START_OF_ACTIVITY_INTERRUPTS",
                "turnCoverage": "TURN_INCLUDES_ALL_INPUT"
            })
        );
        assert_eq!(
            value["setup"]["contextWindowCompression"],
            json!({"slidingWindow": {"targetTokens": "4096"}, "triggerTokens": "8192"})
        );
        assert_eq!(
            value["setup"]["proactivity"],
            json!({"proactiveAudio": true, "proactiveVideo": false})
        );
    }
}
