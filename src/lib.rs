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

    #[tokio::test]
    #[ignore = "requires live Gemini API and .env"]
    async fn test_create_socket() -> Result<(), WsClientError> {
        dotenvy::dotenv().ok();

        let api_key = std::env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY must be set in .env");
        let model = std::env::var("GEMINI_MODEL").expect("GEMINI_MODEL must be set in .env");

        let mut builder = SocketBuilder::new(api_key, model);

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

        let mut socket = builder.connect().await?;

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
