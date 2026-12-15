mod common;

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;
use gemini_live_sdk::models::ServerMessage;

const CHUNK_BYTES: usize = 3200;
const CHUNK_DELAY: Duration = Duration::from_millis(100);

fn generate_tone(duration_ms: u32) -> Vec<u8> {
    let sample_rate = 16_000u32;
    let sample_count = (sample_rate as usize * duration_ms as usize) / 1000;
    let mut pcm = Vec::with_capacity(sample_count * 2);
    for i in 0..sample_count {
        let t = i as f32 / sample_rate as f32;
        let sample = (t * 440.0 * std::f32::consts::TAU).sin() * 8_000.0;
        pcm.extend_from_slice(&(sample as i16).to_le_bytes());
    }
    pcm
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let input_pcm = match args.next() {
        Some(path) => std::fs::read(path)?,
        None => generate_tone(1500),
    };
    let output_path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("response.pcm"));

    let mut socket = common::builder()?
        .with_input_audio_transcription()
        .connect()
        .await?;
    println!("Setup complete");

    for chunk in input_pcm.chunks(CHUNK_BYTES) {
        socket.send_audio_bytes(chunk).await?;
        tokio::time::sleep(CHUNK_DELAY).await;
    }
    socket.send_audio_stream_end().await?;
    println!("Sent {} bytes of PCM audio", input_pcm.len());

    let mut output = File::create(&output_path)?;
    let mut response_bytes = 0usize;

    loop {
        match socket.await_msg().await? {
            ServerMessage::ServerContent {
                server_content,
                usage_metadata,
            } => {
                if let Some(transcription) = server_content.input_transcription {
                    println!("Input transcription: {}", transcription.text);
                }
                if let Some(transcription) = server_content.output_transcription {
                    println!("Output transcription: {}", transcription.text);
                }

                if let Some(turn) = server_content.model_turn {
                    for part in turn.parts {
                        if let Some(audio) = part.inline_data {
                            let decoded = audio.decode()?;
                            output.write_all(&decoded)?;
                            response_bytes += decoded.len();
                        }
                        if let Some(text) = part.text {
                            println!("Text: {text}");
                        }
                    }
                }

                if server_content.interrupted == Some(true) {
                    println!("Interrupted");
                }
                if let Some(usage) = usage_metadata {
                    println!("Usage: {usage:?}");
                }
                if server_content.turn_complete == Some(true) {
                    println!("Turn complete");
                    break;
                }
            }
            ServerMessage::UsageMetadata { usage_metadata } => {
                println!("Usage: {usage_metadata:?}");
            }
            ServerMessage::GoAway { go_away } => {
                println!("Go away: {go_away:?}");
            }
            ServerMessage::SessionResumptionUpdate {
                session_resumption_update,
            } => {
                println!("Session resumption: {session_resumption_update:?}");
            }
            ServerMessage::Unknown(raw) => {
                println!("Other message: {raw}");
            }
            ServerMessage::SetupComplete { .. } => {}
        }
    }

    println!(
        "Saved {response_bytes} PCM bytes to {}",
        output_path.display()
    );
    Ok(())
}
