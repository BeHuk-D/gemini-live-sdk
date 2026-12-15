use gemini_live_sdk::proxy::Proxy;
use gemini_live_sdk::socket::SocketBuilder;

pub fn builder() -> Result<SocketBuilder, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("GEMINI_API_KEY")?;
    let model = std::env::var("GEMINI_MODEL")?;
    let mut proxy = Proxy::new(std::env::var("PROXY_ADDR")?);

    if let (Ok(username), Ok(password)) = (
        std::env::var("PROXY_USERNAME"),
        std::env::var("PROXY_PASSWORD"),
    ) && !username.is_empty()
        && !password.is_empty()
    {
        proxy = proxy.with_auth(username, password);
    }

    Ok(SocketBuilder::new(api_key, model).with_proxy(proxy))
}
