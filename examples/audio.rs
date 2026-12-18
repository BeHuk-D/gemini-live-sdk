mod common;

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use gemini_live_sdk::models::ServerMessage;

const CHUNK_BYTES: usize = 3200;
const CHUNK_DELAY: Duration = Duration::from_millis(100);
const DEFAULT_PCM: &[u8] = include_bytes!("assets/hi.pcm");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let input_pcm = match args.next() {
        Some(path) => std::fs::read(path)?,
        None => DEFAULT_PCM.to_vec(),
    };
    let output_path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("response.pcm"));

    let mut socket = common::builder()?
        .with_input_audio_transcription()
        .with_automatic_activity_detection_disabled()
        .connect()
        .await?;
    println!("Setup complete");

    socket.send_activity_start().await?;
    for chunk in input_pcm.chunks(CHUNK_BYTES) {
        socket.send_audio(chunk).await?;
        tokio::time::sleep(CHUNK_DELAY).await;
    }
    socket.send_activity_end().await?;
    println!("Sent {} bytes of PCM audio", input_pcm.len());

    let mut output = File::create(&output_path)?;
    let mut response_bytes = 0usize;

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
                    println!("Output transcription: {text}");
                }

                let text = server_content.text();
                if !text.is_empty() {
                    println!("Text: {text}");
                }

                for chunk in server_content.audio_chunks()? {
                    output.write_all(&chunk.data)?;
                    response_bytes += chunk.data.len();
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

    println!(
        "Saved {response_bytes} PCM bytes to {}",
        output_path.display()
    );
    Ok(())
}
