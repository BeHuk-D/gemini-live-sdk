use std::time::Duration;
use futures_util::{SinkExt, StreamExt};
use futures_util::stream::{SplitSink, SplitStream};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_socks::tcp::Socks5Stream;
use tokio_tungstenite::{client_async_tls, MaybeTlsStream, WebSocketStream};
use tokio_tungstenite::tungstenite::Message;
use tokio_util::either::Either;
use crate::error::WsClientError;
use crate::models::ServerMessage;
use crate::payloads::{EmptyObject, GenerationConfig, Part, RealtimeInput, RealtimeInputMessage, SetupConfig, SetupMessage, SystemInstruction};
use crate::proxy::Proxy;

pub struct SocketBuilder {
    api_key: String,
    model: String,
    proxy: Option<Proxy>,
}

pub struct Socket {
    pub write: SplitSink<WebSocketStream<MaybeTlsStream<Either<Socks5Stream<TcpStream>, TcpStream>>>, Message>,
    pub read: SplitStream<WebSocketStream<MaybeTlsStream<Either<Socks5Stream<TcpStream>, TcpStream>>>>,
}

impl Socket {
    pub async fn send_text(&mut self, text: impl Into<String>) -> Result<(), WsClientError> {
        let payload = RealtimeInputMessage::text(text);
        let json_text = serde_json::to_string(&payload)?;
        self.write.send(Message::Text(json_text.into())).await?;
        Ok(())
    }

    pub async fn await_msg(&mut self) -> Result<ServerMessage, WsClientError> {
        timeout(Duration::from_secs(10), async {
            while let Some(msg_result) = self.read.next().await {
                let msg = msg_result?;
                match msg {
                    Message::Binary(bytes) => {
                        return Ok(serde_json::from_slice(&bytes)?)
                    }
                    Message::Text(text) => {
                        return Ok(serde_json::from_str(&text)?)
                    }
                    Message::Close(frame) => {
                        println!("Closed with response: {:?}", frame);
                        return Err(WsClientError::ConnectionClosed)
                    }
                    _ => {continue}
                }
            }
            Err(WsClientError::ConnectionClosed)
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
        }
    }

    pub fn with_proxy(mut self, proxy: Proxy) -> Self {
        self.proxy = Some(proxy);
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

        let mut instruction: Vec<Part> = Vec::new(); instruction.push(Part{text: "".to_string()});

        let payload = SetupMessage {
            setup: SetupConfig {
                model: self.model.clone(),
                generation_config: GenerationConfig {
                    response_modalities: ["AUDIO".to_string()].to_vec()
                },
                output_audio_transcription: EmptyObject {},
                system_instruction: SystemInstruction {
                    parts: instruction
                },
            }
        };

        let json_text = serde_json::to_string(&payload)?;
        write.send(Message::Text(json_text.into())).await?;

        timeout(Duration::from_secs(10), async {
            while let Some(message) = read.next().await {
                let msg = message?;

                match msg {
                    Message::Binary(bytes) => {
                        let parsed: ServerMessage = serde_json::from_slice(&bytes)?;
                        return match parsed {
                            ServerMessage::SetupComplete { .. } => {
                                Ok(())
                            }
                            _ => {
                                println!("{:#?}", parsed);
                                Err(WsClientError::UnknowResponse)
                            }
                        }
                    }
                    _ => { continue }
                }
            }
            
            Err(WsClientError::Handshake)
        })
            .await
            .map_err(|_| WsClientError::Timeout)??;

        Ok(Socket {
            write,
            read
        })
    }
}

// pub async fn connect_cycle(
//     mut read: SplitStream<WebSocketStream<MaybeTlsStream<Either<Socks5Stream<TcpStream>, TcpStream>>>>
// ) -> Result<(), WsClientError> {
//
//     while let Some(msg_result) = read.next().await {
//         let msg = msg_result?;
//
//         match msg {
//             Message::Binary(bytes) => {
//                 let parsed: ServerMessage = serde_json::from_slice(&bytes)?;
//
//                 match parsed {
//                     ServerMessage::SetupComplete { .. } => {
//                         println!("Сессия успешно настроена!");
//                     }
//                     ServerMessage::ServerContent { server_content } => {
//                         if let Some(trans) = server_content.output_transcription {
//                             println!("Транскрипция: {}", trans.text);
//                         }
//
//                         if let Some(turn) = server_content.model_turn {
//                             for part in turn.parts {
//                                 if let Some(audio) = part.inline_data {
//                                     println!("Получен аудио-чанк ({} байт base64)", audio.data.len());
//                                 }
//                                 if let Some(text) = part.text {
//                                     println!("Текст: {}", text);
//                                 }
//                             }
//                         }
//
//                         if server_content.turn_complete == Some(true) {
//                             println!("Модель закончила отвечать.");
//                         }
//                     }
//                     ServerMessage::Unknown(raw) => {
//                         println!("Другое сообщение от сервера: {}", raw);
//                     }
//                 }
//             }
//             Message::Text(text) => {
//                 let parsed: ServerMessage = serde_json::from_str(&text)?;
//                 println!("Текстовый фрейм: {:?}", parsed);
//             }
//             Message::Close(frame) => {
//                 println!("Соединение закрыто сервером: {:?}", frame);
//                 break;
//             }
//             _ => {}
//         }
//     }
//     Ok(())
// }