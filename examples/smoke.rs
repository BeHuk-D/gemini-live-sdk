use gemini_live_sdk::models::ServerMessage;
use gemini_live_sdk::proxy::Proxy;
use gemini_live_sdk::socket::SocketBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("GEMINI_API_KEY")?;
    let model = std::env::var("GEMINI_MODEL")?;
    let prompt = std::env::args().nth(1).unwrap_or_else(|| "Hello".to_string());

    let mut builder = SocketBuilder::new(api_key, model)
        .with_system_instruction("You are a concise and helpful assistant.");

    if let Ok(addr) = std::env::var("PROXY_ADDR")
        && !addr.is_empty()
    {
        let mut proxy = Proxy::new(addr);
        if let (Ok(username), Ok(password)) = (
            std::env::var("PROXY_USERNAME"),
            std::env::var("PROXY_PASSWORD"),
        ) && !username.is_empty()
            && !password.is_empty()
        {
            proxy = proxy.with_auth(username, password);
        }
        builder = builder.with_proxy(proxy);
    }

    println!("Connecting...");
    let mut socket = builder.connect().await?;
    println!("Setup complete");

    socket.send_text(prompt.clone()).await?;
    println!("Sent: {prompt}");

    loop {
        match socket.await_msg().await? {
            ServerMessage::SetupComplete { .. } => {
                println!("Setup complete");
            }
            ServerMessage::ServerContent { server_content } => {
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

                if server_content.turn_complete == Some(true) {
                    println!("Turn complete");
                    break;
                }
            }
            ServerMessage::Unknown(raw) => {
                println!("Other message: {raw}");
            }
        }
    }

    Ok(())
}
