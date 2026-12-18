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
        .with_temperature(0.7)
        .with_voice("Kore")
        .with_language_code("ru-RU")
        .with_input_audio_transcription();
    if let Some(handle) = resume_handle {
        builder = builder.with_session_resumption(handle);
    }

    let mut socket = builder.connect().await?;
    println!("Setup complete");

    socket.send_turn(prompt.clone()).await?;
    println!("Sent turn: {prompt}");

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
            ServerMessage::SessionResumptionUpdate {
                session_resumption_update,
            } => {
                if let Some(handle) = &session_resumption_update.new_handle {
                    println!("New resume handle: {handle}");
                }
                println!("Resumable: {}", session_resumption_update.resumable);
            }
            ServerMessage::UsageMetadata { usage_metadata } => {
                log::debug!("usage: {usage_metadata:?}");
            }
            ServerMessage::GoAway { go_away } => {
                log::debug!("go away: {go_away:?}");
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
