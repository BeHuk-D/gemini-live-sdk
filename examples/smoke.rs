mod common;

use gemini_live_sdk::models::ServerMessage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let prompt = std::env::args().nth(1).unwrap_or_else(|| "Hello".to_string());

    let mut socket = common::builder()?
        .with_system_instruction("You are a concise and helpful assistant.")
        .connect()
        .await?;
    println!("Setup complete");

    socket.send_text(prompt.clone()).await?;
    println!("Sent: {prompt}");

    loop {
        match socket.recv().await? {
            ServerMessage::ServerContent {
                server_content,
                usage_metadata,
            } => {
                if let Some(text) = server_content.input_transcription() {
                    println!("Input transcription: {text}");
                }
                if let Some(text) = server_content.output_transcription() {
                    println!("Transcription: {text}");
                }

                let text = server_content.text();
                if !text.is_empty() {
                    println!("Text: {text}");
                }

                for chunk in server_content.audio_chunks()? {
                    log::debug!("audio chunk: {} bytes ({})", chunk.data.len(), chunk.mime_type);
                }

                if server_content.is_interrupted() {
                    println!("Interrupted");
                }
                if let Some(usage) = usage_metadata {
                    log::debug!("usage: {usage:?}");
                }
                if server_content.is_turn_complete() {
                    println!("Turn complete");
                    break;
                }
            }
            ServerMessage::UsageMetadata { usage_metadata } => {
                log::debug!("usage: {usage_metadata:?}");
            }
            ServerMessage::GoAway { go_away } => {
                log::debug!("go away: {go_away:?}");
            }
            ServerMessage::SessionResumptionUpdate {
                session_resumption_update,
            } => {
                log::debug!("session resumption: {session_resumption_update:?}");
            }
            ServerMessage::VoiceActivity { voice_activity } => {
                log::debug!("voice activity: {:?}", voice_activity.activity_type);
            }
            ServerMessage::Unknown(raw) => {
                log::debug!("other message: {raw}");
            }
            ServerMessage::ToolCall { .. } | ServerMessage::ToolCallCancellation { .. } => {}
            ServerMessage::SetupComplete { .. } => {}
        }
    }

    Ok(())
}
