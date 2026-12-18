mod common;

use gemini_live_sdk::models::ServerMessage;
use gemini_live_sdk::payloads::TurnCoverage;

const DEFAULT_FRAME: &[u8] = include_bytes!("assets/frame.jpg");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let frame = match args.next() {
        Some(path) => std::fs::read(path)?,
        None => DEFAULT_FRAME.to_vec(),
    };
    let prompt = args
        .next()
        .unwrap_or_else(|| "What do you see in this image?".to_string());

    let mut socket = common::builder()?
        .with_system_instruction("You are a concise and helpful assistant.")
        .with_automatic_activity_detection_disabled()
        .with_turn_coverage(TurnCoverage::TurnIncludesAllInput)
        .connect()
        .await?;
    println!("Setup complete");

    socket.send_activity_start().await?;
    for _ in 0..3 {
        socket.send_jpeg_frame(&frame).await?;
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    socket.send_activity_end().await?;
    println!("Sent frame ({} bytes)", frame.len());
    socket.send_turn(prompt.clone()).await?;
    println!("Sent turn: {prompt}");

    loop {
        match socket.recv().await? {
            ServerMessage::ServerContent {
                server_content,
                usage_metadata,
            } => {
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
