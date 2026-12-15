pub mod payloads;
pub mod socket;
pub mod proxy;
pub mod error;
pub mod models;

#[cfg(test)]
mod tests {
    use crate::error::WsClientError;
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
}
