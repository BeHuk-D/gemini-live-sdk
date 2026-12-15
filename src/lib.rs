pub mod payloads;
pub mod socket;
pub mod proxy;
pub mod error;
pub mod models;

#[cfg(test)]
mod tests {
    use crate::error::WsClientError;
    use crate::models::ServerMessage;
    use crate::proxy::Proxy;
    use crate::socket::SocketBuilder;

    fn env_var(name: &str) -> String {
        std::env::var(name).unwrap_or_else(|_| panic!("{name} must be set in .env"))
    }

    fn test_proxy() -> Proxy {
        let proxy = Proxy::new(env_var("PROXY_ADDR"));
        match (
            std::env::var("PROXY_USERNAME"),
            std::env::var("PROXY_PASSWORD"),
        ) {
            (Ok(username), Ok(password)) if !username.is_empty() && !password.is_empty() => {
                proxy.with_auth(username, password)
            }
            _ => proxy,
        }
    }

    #[tokio::test]
    #[ignore = "requires live Gemini API and .env"]
    async fn test_create_socket() -> Result<(), WsClientError> {
        dotenvy::dotenv().ok();

        let mut socket = SocketBuilder::new(env_var("GEMINI_API_KEY"), env_var("GEMINI_MODEL"))
            .with_proxy(test_proxy())
            .connect()
            .await?;

        socket.send_text("Hello").await?;

        loop {
            match socket.await_msg().await? {
                ServerMessage::ServerContent { server_content, .. }
                    if server_content.turn_complete == Some(true) =>
                {
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }
}
