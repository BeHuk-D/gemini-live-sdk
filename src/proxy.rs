pub struct Proxy {
    pub addr: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Proxy {
    pub fn new(addr: impl Into<String>) -> Self {
        Proxy {
            addr: addr.into(),
            username: None,
            password: None,
        }
    }
    pub fn with_auth(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self.password = Some(password.into());
        self
    }
}