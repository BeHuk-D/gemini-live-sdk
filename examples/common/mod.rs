use gemini_live_sdk::proxy::Proxy;
use gemini_live_sdk::socket::SocketBuilder;

pub fn init_logging() {
    let _ = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .try_init();
}

pub fn builder() -> Result<SocketBuilder, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    init_logging();

    let api_key = std::env::var("GEMINI_API_KEY")?;
    let model = std::env::var("GEMINI_MODEL")?;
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

    Ok(builder)
}
