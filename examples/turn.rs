mod common;

use gemini_live_sdk::models::ServerMessage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let prompt = args
        .next()
        .unwrap_or_else(|| "Расскажи короткую шутку".to_string());
    let resume_handle = args.next();

    let mut builder = common::builder()?
        .with_system_instruction("You are a concise and helpful assistant.")
        .with_input_audio_transcription();
    if let Some(handle) = resume_handle {
        builder = builder.with_session_resumption(handle);
    }

    let mut socket = builder.connect().await?;
    println!("Setup complete");

    socket.send_turn(prompt.clone()).await?;
    println!("Sent turn: {prompt}");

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
                    println!("Transcription: {}", transcription.text);
                }

                if let Some(turn) = server_content.model_turn {
                    for part in turn.parts {
                        if let Some(audio) = part.inline_data {
                            println!("Audio chunk: {} base64 bytes", audio.data.len());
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
            ServerMessage::SessionResumptionUpdate {
                session_resumption_update,
            } => {
                if let Some(handle) = &session_resumption_update.new_handle {
                    println!("New resume handle: {handle}");
                }
                println!("Resumable: {}", session_resumption_update.resumable);
            }
            ServerMessage::UsageMetadata { usage_metadata } => {
                println!("Usage: {usage_metadata:?}");
            }
            ServerMessage::GoAway { go_away } => {
                println!("Go away: {go_away:?}");
            }
            ServerMessage::Unknown(raw) => {
                println!("Other message: {raw}");
            }
            ServerMessage::SetupComplete { .. } => {}
        }
    }

    Ok(())
}
