use std::time::{Duration, Instant};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use log::debug;
use serde::Serialize;
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_socks::tcp::Socks5Stream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{client_async_tls, MaybeTlsStream, WebSocketStream};
use tokio_util::either::Either;
use crate::error::WsClientError;
use crate::models::ServerMessage;
use crate::payloads::{
    ActivityHandling, AudioTranscriptionConfig, AutomaticActivityDetection,
    ClientContentMessage, ClientTurn, ContextWindowCompressionConfig, FunctionDeclaration,
    FunctionResponse, GenerationConfig, IMAGE_JPEG_MIME, MediaResolution, Part, ProactivityConfig,
    RealtimeInputConfig, RealtimeInputMessage, SessionResumptionConfig, SetupConfig, SetupMessage,
    SpeechConfig, SystemInstruction, ThinkingConfig, Tool, ToolResponseMessage, TurnCoverage,
    VoiceConfig,
};
use crate::proxy::Proxy;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);
const KEEPALIVE_SILENCE_PCM: [u8; 1280] = [0; 1280];
const LOG_PREVIEW_CHARS: usize = 512;

type Transport = Either<Socks5Stream<TcpStream>, TcpStream>;
type LiveWebSocket = WebSocketStream<MaybeTlsStream<Transport>>;

pub struct SocketBuilder {
    api_key: String,
    model: String,
    proxy: Option<Proxy>,
    system_instruction: Option<SystemInstruction>,
    generation_config: GenerationConfig,
    output_audio_transcription: Option<AudioTranscriptionConfig>,
    input_audio_transcription: Option<AudioTranscriptionConfig>,
    session_resumption: Option<String>,
    realtime_input_config: Option<RealtimeInputConfig>,
    context_window_compression: Option<ContextWindowCompressionConfig>,
    proactivity: Option<ProactivityConfig>,
    tools: Option<Vec<Tool>>,
    response_timeout: Duration,
    idle_keepalive: Option<Duration>,
}

pub struct Socket {
    write: SplitSink<LiveWebSocket, Message>,
    read: SplitStream<LiveWebSocket>,
    timeout: Duration,
    idle_keepalive: Option<Duration>,
    last_sent: Instant,
}

fn log_frame(direction: &str, json: &str) {
    let mut chars = json.chars();
    let preview: String = chars.by_ref().take(LOG_PREVIEW_CHARS).collect();
    if chars.next().is_some() {
        debug!(
            target: "gemini_live_sdk",
            "{direction} ({} bytes): {preview}...",
            json.len()
        );
    } else {
        debug!(target: "gemini_live_sdk", "{direction}: {preview}");
    }
}

fn parse_frame(msg: Message) -> Result<Option<ServerMessage>, WsClientError> {
    match msg {
        Message::Binary(bytes) => {
            log_frame("<-", &String::from_utf8_lossy(&bytes));
            Ok(Some(serde_json::from_slice(&bytes)?))
        }
        Message::Text(text) => {
            log_frame("<-", &text);
            Ok(Some(serde_json::from_str(&text)?))
        }
        Message::Close(frame) => {
            debug!(target: "gemini_live_sdk", "<- close: {frame:?}");
            Err(WsClientError::ConnectionClosed(
                frame.map(|frame| frame.reason.to_string()),
            ))
        }
        _ => Ok(None),
    }
}

impl Socket {
    async fn send_json<T: Serialize>(&mut self, payload: &T) -> Result<(), WsClientError> {
        let json_text = serde_json::to_string(payload)?;
        log_frame("->", &json_text);
        self.write.send(Message::Text(json_text.into())).await?;
        self.last_sent = Instant::now();
        Ok(())
    }

    async fn send_keepalive_if_due(&mut self) -> Result<(), WsClientError> {
        let Some(interval) = self.idle_keepalive else {
            return Ok(());
        };
        if self.last_sent.elapsed() < interval {
            return Ok(());
        }
        debug!(target: "gemini_live_sdk", "idle keepalive: sending silent audio");
        self.send_audio(KEEPALIVE_SILENCE_PCM).await
    }

    pub async fn send_text(&mut self, text: impl Into<String>) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::text(text)).await
    }

    pub async fn send_turn(&mut self, text: impl Into<String>) -> Result<(), WsClientError> {
        self.send_json(&ClientContentMessage::text(text)).await
    }

    pub async fn send_client_content(
        &mut self,
        turns: Vec<ClientTurn>,
        turn_complete: bool,
    ) -> Result<(), WsClientError> {
        self.send_json(&ClientContentMessage::turns(turns, turn_complete))
            .await
    }

    pub async fn send_history(&mut self, turns: Vec<ClientTurn>) -> Result<(), WsClientError> {
        self.send_client_content(turns, false).await
    }

    pub async fn send_tool_response(
        &mut self,
        function_responses: Vec<FunctionResponse>,
    ) -> Result<(), WsClientError> {
        self.send_json(&ToolResponseMessage::new(function_responses))
            .await
    }

    pub async fn send_audio(&mut self, pcm: impl AsRef<[u8]>) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::audio_bytes(pcm)).await
    }

    pub async fn send_audio_base64(
        &mut self,
        base64_data: impl Into<String>,
    ) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::audio(base64_data)).await
    }

    pub async fn send_audio_stream_end(&mut self) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::audio_stream_end()).await
    }

    pub async fn send_activity_start(&mut self) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::activity_start()).await
    }

    pub async fn send_activity_end(&mut self) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::activity_end()).await
    }

    pub async fn send_video(
        &mut self,
        bytes: impl AsRef<[u8]>,
        mime_type: impl Into<String>,
    ) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::video_bytes(bytes, mime_type)).await
    }

    pub async fn send_video_base64(
        &mut self,
        base64_data: impl Into<String>,
        mime_type: impl Into<String>,
    ) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::video(base64_data, mime_type)).await
    }

    pub async fn send_jpeg_frame(&mut self, jpeg: impl AsRef<[u8]>) -> Result<(), WsClientError> {
        self.send_video(jpeg, IMAGE_JPEG_MIME).await
    }

    pub async fn recv(&mut self) -> Result<ServerMessage, WsClientError> {
        self.recv_timeout(self.timeout).await
    }

    pub async fn recv_timeout(
        &mut self,
        duration: Duration,
    ) -> Result<ServerMessage, WsClientError> {
        let deadline = Instant::now() + duration;
        loop {
            self.send_keepalive_if_due().await?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            let wait = match self.idle_keepalive {
                Some(interval) => remaining.min(interval.saturating_sub(self.last_sent.elapsed())),
                None => remaining,
            };
            if wait.is_zero() {
                if remaining.is_zero() {
                    debug!(target: "gemini_live_sdk", "timeout after {duration:?}");
                    return Err(WsClientError::Timeout);
                }
                continue;
            }
            match timeout(wait, self.read.next()).await {
                Ok(Some(msg_result)) => {
                    let msg = msg_result?;
                    if let Some(parsed) = parse_frame(msg)? {
                        return Ok(parsed);
                    }
                }
                Ok(None) => return Err(WsClientError::ConnectionClosed(None)),
                Err(_) => {}
            }
        }
    }
}

impl SocketBuilder {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        let model = model.into();
        let formatted_model = if model.starts_with("models/") {
            model
        } else {
            format!("models/{}", model)
        };

        Self {
            api_key: api_key.into(),
            model: formatted_model,
            proxy: None,
            system_instruction: None,
            generation_config: GenerationConfig::default(),
            output_audio_transcription: Some(AudioTranscriptionConfig::default()),
            input_audio_transcription: None,
            session_resumption: None,
            realtime_input_config: None,
            context_window_compression: None,
            proactivity: None,
            tools: None,
            response_timeout: DEFAULT_TIMEOUT,
            idle_keepalive: None,
        }
    }

    pub fn with_proxy(mut self, proxy: Proxy) -> Self {
        self.proxy = Some(proxy);
        self
    }

    pub fn with_system_instruction(mut self, text: impl Into<String>) -> Self {
        self.system_instruction = Some(SystemInstruction {
            parts: vec![Part { text: text.into() }],
        });
        self
    }

    pub fn with_generation_config(mut self, config: GenerationConfig) -> Self {
        self.generation_config = config;
        self
    }

    pub fn with_response_modalities<I, S>(mut self, modalities: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.generation_config.response_modalities = modalities.into_iter().map(Into::into).collect();
        self
    }

    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.generation_config.temperature = Some(temperature);
        self
    }

    pub fn with_top_p(mut self, top_p: f32) -> Self {
        self.generation_config.top_p = Some(top_p);
        self
    }

    pub fn with_top_k(mut self, top_k: i32) -> Self {
        self.generation_config.top_k = Some(top_k);
        self
    }

    pub fn with_max_output_tokens(mut self, max_output_tokens: i32) -> Self {
        self.generation_config.max_output_tokens = Some(max_output_tokens);
        self
    }

    pub fn with_seed(mut self, seed: i32) -> Self {
        self.generation_config.seed = Some(seed);
        self
    }

    pub fn with_presence_penalty(mut self, penalty: f32) -> Self {
        self.generation_config.presence_penalty = Some(penalty);
        self
    }

    pub fn with_frequency_penalty(mut self, penalty: f32) -> Self {
        self.generation_config.frequency_penalty = Some(penalty);
        self
    }

    pub fn with_enable_affective_dialog(mut self, enabled: bool) -> Self {
        self.generation_config.enable_affective_dialog = Some(enabled);
        self
    }

    pub fn with_speech_config(mut self, config: SpeechConfig) -> Self {
        self.generation_config.speech_config = Some(config);
        self
    }

    pub fn with_voice(mut self, voice_name: impl Into<String>) -> Self {
        self.generation_config
            .speech_config
            .get_or_insert_with(SpeechConfig::default)
            .voice_config = Some(VoiceConfig::prebuilt(voice_name));
        self
    }

    pub fn with_language_code(mut self, language_code: impl Into<String>) -> Self {
        self.generation_config
            .speech_config
            .get_or_insert_with(SpeechConfig::default)
            .language_code = Some(language_code.into());
        self
    }

    pub fn with_thinking_config(mut self, config: ThinkingConfig) -> Self {
        self.generation_config.thinking_config = Some(config);
        self
    }

    pub fn with_media_resolution(mut self, resolution: MediaResolution) -> Self {
        self.generation_config.media_resolution = Some(resolution);
        self
    }

    pub fn with_output_audio_transcription_config(mut self, config: AudioTranscriptionConfig) -> Self {
        self.output_audio_transcription = Some(config);
        self
    }

    pub fn without_output_audio_transcription(mut self) -> Self {
        self.output_audio_transcription = None;
        self
    }

    pub fn with_input_audio_transcription(mut self) -> Self {
        self.input_audio_transcription = Some(AudioTranscriptionConfig::default());
        self
    }

    pub fn with_input_audio_transcription_config(mut self, config: AudioTranscriptionConfig) -> Self {
        self.input_audio_transcription = Some(config);
        self
    }

    pub fn with_session_resumption(mut self, handle: impl Into<String>) -> Self {
        self.session_resumption = Some(handle.into());
        self
    }

    pub fn with_realtime_input_config(mut self, config: RealtimeInputConfig) -> Self {
        self.realtime_input_config = Some(config);
        self
    }

    pub fn with_automatic_activity_detection(mut self, config: AutomaticActivityDetection) -> Self {
        self.realtime_input_config
            .get_or_insert_with(RealtimeInputConfig::default)
            .automatic_activity_detection = Some(config);
        self
    }

    pub fn with_automatic_activity_detection_disabled(mut self) -> Self {
        self.realtime_input_config
            .get_or_insert_with(RealtimeInputConfig::default)
            .automatic_activity_detection = Some(AutomaticActivityDetection {
            disabled: true,
            ..Default::default()
        });
        self
    }

    pub fn with_activity_handling(mut self, handling: ActivityHandling) -> Self {
        self.realtime_input_config
            .get_or_insert_with(RealtimeInputConfig::default)
            .activity_handling = Some(handling);
        self
    }

    pub fn with_turn_coverage(mut self, coverage: TurnCoverage) -> Self {
        self.realtime_input_config
            .get_or_insert_with(RealtimeInputConfig::default)
            .turn_coverage = Some(coverage);
        self
    }

    pub fn with_context_window_compression(mut self, config: ContextWindowCompressionConfig) -> Self {
        self.context_window_compression = Some(config);
        self
    }

    pub fn with_proactivity(mut self, config: ProactivityConfig) -> Self {
        self.proactivity = Some(config);
        self
    }

    pub fn with_tools(mut self, tools: Vec<Tool>) -> Self {
        self.tools = Some(tools);
        self
    }

    pub fn with_function_declarations(
        mut self,
        function_declarations: Vec<FunctionDeclaration>,
    ) -> Self {
        self.tools = Some(vec![Tool::new(function_declarations)]);
        self
    }

    pub fn with_response_timeout(mut self, duration: Duration) -> Self {
        self.response_timeout = duration;
        self
    }

    pub fn with_idle_keepalive(mut self, duration: Duration) -> Self {
        self.idle_keepalive = (!duration.is_zero()).then_some(duration);
        self
    }

    pub fn setup_message(&self) -> SetupMessage {
        SetupMessage {
            setup: SetupConfig {
                model: self.model.clone(),
                generation_config: self.generation_config.clone(),
                output_audio_transcription: self.output_audio_transcription.clone(),
                input_audio_transcription: self.input_audio_transcription.clone(),
                system_instruction: self.system_instruction.clone(),
                session_resumption: self
                    .session_resumption
                    .as_ref()
                    .map(|handle| SessionResumptionConfig {
                        handle: handle.clone(),
                    }),
                realtime_input_config: self.realtime_input_config.clone(),
                context_window_compression: self.context_window_compression.clone(),
                proactivity: self.proactivity.clone(),
                tools: self.tools.clone(),
            },
        }
    }

    pub async fn connect(&self) -> Result<Socket, WsClientError> {
        let url = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
        let full_url = format!("{}?key={}", url, self.api_key);

        debug!(target: "gemini_live_sdk", "connecting: model {}", self.model);

        let target_host = "generativelanguage.googleapis.com";
        let target_port = 443;

        let transport = match &self.proxy {
            Some(proxy) => {
                debug!(target: "gemini_live_sdk", "using proxy {}", proxy.addr);
                let socks_stream = match (&proxy.username, &proxy.password) {
                    (Some(username), Some(password)) => {
                        Socks5Stream::connect_with_password(
                            proxy.addr.as_str(),
                            (target_host, target_port),
                            username.as_str(),
                            password.as_str(),
                        ).await?
                    }
                    _ => {
                        Socks5Stream::connect(
                            proxy.addr.as_str(),
                            (target_host, target_port),
                        ).await?
                    }
                };
                Either::Left(socks_stream)
            }
            None => {
                let tcp_stream = TcpStream::connect((target_host, target_port)).await?;
                Either::Right(tcp_stream)
            }
        };

        let (ws_stream, _) = client_async_tls(&full_url, transport).await?;
        let (mut write, mut read) = ws_stream.split();

        let payload = self.setup_message();
        let json_text = serde_json::to_string(&payload)?;
        log_frame("->", &json_text);
        write.send(Message::Text(json_text.into())).await?;

        timeout(self.response_timeout, async {
            while let Some(message) = read.next().await {
                let msg = message?;
                if let Some(parsed) = parse_frame(msg)? {
                    return match parsed {
                        ServerMessage::SetupComplete { .. } => Ok(()),
                        _ => Err(WsClientError::UnknownResponse),
                    };
                }
            }
            Err(WsClientError::Handshake)
        })
        .await
        .map_err(|_| WsClientError::Timeout)??;

        Ok(Socket {
            write,
            read,
            timeout: self.response_timeout,
            idle_keepalive: self.idle_keepalive,
            last_sent: Instant::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payloads::{SlidingWindow, ThinkingLevel};
    use serde_json::json;

    fn assert_f64(value: &serde_json::Value, expected: f64) {
        let actual = value.as_f64().unwrap();
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }

    #[test]
    fn default_setup_keeps_audio_output_transcription() {
        let value = serde_json::to_value(SocketBuilder::new("key", "models/model").setup_message())
            .unwrap();
        assert_eq!(value["setup"]["model"], "models/model");
        assert_eq!(value["setup"]["outputAudioTranscription"], json!({}));
        assert_eq!(
            value["setup"]["generationConfig"]["responseModalities"],
            json!(["AUDIO"])
        );
    }

    #[test]
    fn setup_message_includes_configured_parameters() {
        let builder = SocketBuilder::new("key", "gemini-test")
            .with_system_instruction("Be brief")
            .with_response_modalities(["AUDIO", "TEXT"])
            .with_temperature(0.5)
            .with_top_p(0.8)
            .with_top_k(32)
            .with_max_output_tokens(256)
            .with_seed(7)
            .with_presence_penalty(0.1)
            .with_frequency_penalty(0.2)
            .with_enable_affective_dialog(true)
            .with_voice("Kore")
            .with_language_code("ru-RU")
            .with_thinking_config(ThinkingConfig {
                thinking_level: Some(ThinkingLevel::Low),
                thinking_budget: None,
                include_thoughts: Some(true),
            })
            .with_media_resolution(MediaResolution::Low)
            .with_input_audio_transcription_config(AudioTranscriptionConfig {
                language_codes: Some(vec!["ru-RU".to_string()]),
                ..Default::default()
            })
            .without_output_audio_transcription()
            .with_turn_coverage(TurnCoverage::TurnIncludesAllInput)
            .with_automatic_activity_detection_disabled()
            .with_activity_handling(ActivityHandling::NoInterruption)
            .with_context_window_compression(ContextWindowCompressionConfig {
                sliding_window: Some(SlidingWindow {
                    target_tokens: Some("1024".to_string()),
                }),
                trigger_tokens: Some("2048".to_string()),
            })
            .with_proactivity(ProactivityConfig {
                proactive_audio: Some(true),
                proactive_video: None,
            });

        let value = serde_json::to_value(builder.setup_message()).unwrap();
        let setup = &value["setup"];
        assert_eq!(setup["model"], "models/gemini-test");
        assert_eq!(
            setup["systemInstruction"],
            json!({"parts": [{"text": "Be brief"}]})
        );
        assert_eq!(
            setup["generationConfig"]["responseModalities"],
            json!(["AUDIO", "TEXT"])
        );
        assert_f64(&setup["generationConfig"]["temperature"], 0.5);
        assert_f64(&setup["generationConfig"]["topP"], 0.8);
        assert_eq!(setup["generationConfig"]["topK"], 32);
        assert_eq!(setup["generationConfig"]["maxOutputTokens"], 256);
        assert_eq!(setup["generationConfig"]["seed"], 7);
        assert_f64(&setup["generationConfig"]["presencePenalty"], 0.1);
        assert_f64(&setup["generationConfig"]["frequencyPenalty"], 0.2);
        assert_eq!(setup["generationConfig"]["enableAffectiveDialog"], true);
        assert_eq!(
            setup["generationConfig"]["speechConfig"],
            json!({
                "languageCode": "ru-RU",
                "voiceConfig": {"prebuiltVoiceConfig": {"voiceName": "Kore"}}
            })
        );
        assert_eq!(
            setup["generationConfig"]["thinkingConfig"]["thinkingLevel"],
            "LOW"
        );
        assert_eq!(
            setup["generationConfig"]["mediaResolution"],
            "MEDIA_RESOLUTION_LOW"
        );
        assert_eq!(
            setup["inputAudioTranscription"],
            json!({"languageCodes": ["ru-RU"]})
        );
        assert!(setup.get("outputAudioTranscription").is_none());
        assert_eq!(
            setup["realtimeInputConfig"]["turnCoverage"],
            "TURN_INCLUDES_ALL_INPUT"
        );
        assert_eq!(
            setup["realtimeInputConfig"]["automaticActivityDetection"]["disabled"],
            true
        );
        assert_eq!(
            setup["realtimeInputConfig"]["activityHandling"],
            "NO_INTERRUPTION"
        );
        assert_eq!(
            setup["contextWindowCompression"],
            json!({"slidingWindow": {"targetTokens": "1024"}, "triggerTokens": "2048"})
        );
        assert_eq!(setup["proactivity"], json!({"proactiveAudio": true}));
    }

    #[test]
    fn setup_message_includes_function_declarations() {
        let builder = SocketBuilder::new("key", "gemini-test").with_function_declarations(vec![
            FunctionDeclaration::new("get_time", "Current time").blocking(),
        ]);
        let value = serde_json::to_value(builder.setup_message()).unwrap();
        assert_eq!(
            value["setup"]["tools"],
            json!([{
                "functionDeclarations": [{
                    "name": "get_time",
                    "description": "Current time",
                    "behavior": "BLOCKING"
                }]
            }])
        );
    }

    #[tokio::test]
    async fn recv_timeout_sends_idle_keepalive() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let mut messages = Vec::new();
            while let Some(Ok(msg)) = ws.next().await {
                if let Message::Text(text) = msg {
                    messages.push(serde_json::from_str::<serde_json::Value>(&text).unwrap());
                }
            }
            messages
        });
        let stream = TcpStream::connect(addr).await.unwrap();
        let (ws_stream, _) = client_async_tls(&format!("ws://{addr}"), Either::Right(stream))
            .await
            .unwrap();
        let (write, read) = ws_stream.split();
        let mut socket = Socket {
            write,
            read,
            timeout: Duration::from_millis(120),
            idle_keepalive: Some(Duration::from_millis(30)),
            last_sent: Instant::now(),
        };
        let result = socket.recv_timeout(Duration::from_millis(120)).await;
        assert!(matches!(result, Err(WsClientError::Timeout)));
        drop(socket);
        let messages = server.await.unwrap();
        let expected =
            serde_json::to_value(RealtimeInputMessage::audio_bytes(KEEPALIVE_SILENCE_PCM)).unwrap();
        assert!(!messages.is_empty());
        assert!(messages.iter().all(|message| message == &expected));
    }
}
