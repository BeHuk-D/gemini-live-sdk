use std::time::Duration;
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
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
    AutomaticActivityDetection, ClientContentMessage, EmptyObject, GenerationConfig, Part,
    RealtimeInputConfig, RealtimeInputMessage, SessionResumptionConfig, SetupConfig, SetupMessage,
    SystemInstruction,
};
use crate::proxy::Proxy;

const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);

type Transport = Either<Socks5Stream<TcpStream>, TcpStream>;
type LiveWebSocket = WebSocketStream<MaybeTlsStream<Transport>>;

pub struct SocketBuilder {
    api_key: String,
    model: String,
    proxy: Option<Proxy>,
    system_instruction: Option<SystemInstruction>,
    input_audio_transcription: bool,
    session_resumption: Option<String>,
    realtime_input_config: Option<RealtimeInputConfig>,
}

pub struct Socket {
    write: SplitSink<LiveWebSocket, Message>,
    read: SplitStream<LiveWebSocket>,
}

fn parse_frame(msg: Message) -> Result<Option<ServerMessage>, WsClientError> {
    match msg {
        Message::Binary(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Message::Text(text) => Ok(Some(serde_json::from_str(&text)?)),
        Message::Close(frame) => Err(WsClientError::ConnectionClosed(
            frame.map(|frame| frame.reason.to_string()),
        )),
        _ => Ok(None),
    }
}

impl Socket {
    async fn send_json<T: Serialize>(&mut self, payload: &T) -> Result<(), WsClientError> {
        let json_text = serde_json::to_string(payload)?;
        self.write.send(Message::Text(json_text.into())).await?;
        Ok(())
    }

    pub async fn send_text(&mut self, text: impl Into<String>) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::text(text)).await
    }

    pub async fn send_turn(&mut self, text: impl Into<String>) -> Result<(), WsClientError> {
        self.send_json(&ClientContentMessage::text(text)).await
    }

    pub async fn send_audio(&mut self, base64_data: impl Into<String>) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::audio(base64_data)).await
    }

    pub async fn send_audio_bytes(&mut self, pcm: impl AsRef<[u8]>) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::audio_bytes(pcm)).await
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
        base64_data: impl Into<String>,
        mime_type: impl Into<String>,
    ) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::video(base64_data, mime_type)).await
    }

    pub async fn send_video_bytes(
        &mut self,
        bytes: impl AsRef<[u8]>,
        mime_type: impl Into<String>,
    ) -> Result<(), WsClientError> {
        self.send_json(&RealtimeInputMessage::video_bytes(bytes, mime_type)).await
    }

    pub async fn await_msg(&mut self) -> Result<ServerMessage, WsClientError> {
        timeout(RESPONSE_TIMEOUT, async {
            while let Some(msg_result) = self.read.next().await {
                let msg = msg_result?;
                if let Some(parsed) = parse_frame(msg)? {
                    return Ok(parsed);
                }
            }
            Err(WsClientError::ConnectionClosed(None))
        })
        .await
        .map_err(|_| WsClientError::Timeout)?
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
            input_audio_transcription: false,
            session_resumption: None,
            realtime_input_config: None,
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

    pub fn with_input_audio_transcription(mut self) -> Self {
        self.input_audio_transcription = true;
        self
    }

    pub fn with_session_resumption(mut self, handle: impl Into<String>) -> Self {
        self.session_resumption = Some(handle.into());
        self
    }

    pub fn with_automatic_activity_detection_disabled(mut self) -> Self {
        self.realtime_input_config = Some(RealtimeInputConfig {
            automatic_activity_detection: Some(AutomaticActivityDetection { disabled: true }),
        });
        self
    }

    pub async fn connect(&self) -> Result<Socket, WsClientError> {
        let url = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
        let full_url = format!("{}?key={}", url, self.api_key);

        let target_host = "generativelanguage.googleapis.com";
        let target_port = 443;

        let transport = match &self.proxy {
            Some(proxy) => {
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

        let payload = SetupMessage {
            setup: SetupConfig {
                model: self.model.clone(),
                generation_config: GenerationConfig {
                    response_modalities: vec!["AUDIO".to_string()],
                },
                output_audio_transcription: EmptyObject {},
                input_audio_transcription: self
                    .input_audio_transcription
                    .then_some(EmptyObject {}),
                system_instruction: self.system_instruction.clone(),
                session_resumption: self
                    .session_resumption
                    .as_ref()
                    .map(|handle| SessionResumptionConfig {
                        handle: handle.clone(),
                    }),
                realtime_input_config: self.realtime_input_config.clone(),
            },
        };

        let json_text = serde_json::to_string(&payload)?;
        write.send(Message::Text(json_text.into())).await?;

        timeout(RESPONSE_TIMEOUT, async {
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

        Ok(Socket { write, read })
    }
}
