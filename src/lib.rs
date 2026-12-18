pub mod payloads;
pub mod socket;
pub mod proxy;
pub mod error;
pub mod models;

#[cfg(test)]
mod tests {
    use crate::error::WsClientError;
    use crate::models::ServerMessage;
    use crate::payloads::{FunctionDeclaration, FunctionResponse};
    use crate::proxy::Proxy;
    use crate::socket::SocketBuilder;

    fn env_var(name: &str) -> String {
        std::env::var(name).unwrap_or_else(|_| panic!("{name} must be set in .env"))
    }

    fn optional_proxy() -> Option<Proxy> {
        let addr = std::env::var("PROXY_ADDR").ok()?;
        if addr.is_empty() {
            return None;
        }
        let proxy = Proxy::new(addr);
        match (
            std::env::var("PROXY_USERNAME"),
            std::env::var("PROXY_PASSWORD"),
        ) {
            (Ok(username), Ok(password)) if !username.is_empty() && !password.is_empty() => {
                Some(proxy.with_auth(username, password))
            }
            _ => Some(proxy),
        }
    }

    #[tokio::test]
    #[ignore = "requires live Gemini API and .env"]
    async fn test_create_socket() -> Result<(), WsClientError> {
        dotenvy::dotenv().ok();

        let mut builder = SocketBuilder::new(env_var("GEMINI_API_KEY"), env_var("GEMINI_MODEL"));
        if let Some(proxy) = optional_proxy() {
            builder = builder.with_proxy(proxy);
        }
        let mut socket = builder.connect().await?;

        socket.send_text("Hello").await?;

        loop {
            if socket.recv().await?.is_turn_complete() {
                break;
            }
        }

        Ok(())
    }

    #[tokio::test]
    #[ignore = "requires live Gemini API and .env"]
    async fn test_function_call_live() -> Result<(), WsClientError> {
        dotenvy::dotenv().ok();

        let mut builder = SocketBuilder::new(env_var("GEMINI_API_KEY"), env_var("GEMINI_MODEL"))
            .with_system_instruction(
                "Use the get_time tool whenever the user asks for the current time.",
            )
            .with_function_declarations(vec![
                FunctionDeclaration::new("get_time", "Returns the current local time")
                    .with_parameters(serde_json::json!({
                        "type": "OBJECT",
                        "properties": {},
                        "required": []
                    }))
                    .blocking(),
            ]);
        if let Some(proxy) = optional_proxy() {
            builder = builder.with_proxy(proxy);
        }
        let mut socket = builder.connect().await?;

        socket
            .send_turn("Который сейчас час? Вызови инструмент get_time.")
            .await?;

        let mut called = false;
        loop {
            match socket.recv().await? {
                ServerMessage::ToolCall { tool_call } => {
                    called = true;
                    println!("tool call: {tool_call:?}");
                    let responses = tool_call
                        .function_calls
                        .iter()
                        .map(|call| {
                            FunctionResponse::from_call(
                                call,
                                serde_json::json!({"time": "12:30", "timezone": "MSK"}),
                            )
                        })
                        .collect();
                    socket.send_tool_response(responses).await?;
                }
                ServerMessage::ServerContent {
                    server_content, ..
                } => {
                    if let Some(text) = server_content.output_transcription() {
                        println!("model: {text}");
                    }
                    if server_content.is_turn_complete() {
                        break;
                    }
                }
                other => println!("other: {other:?}"),
            }
        }
        assert!(called, "model did not emit a tool call");
        Ok(())
    }
}
