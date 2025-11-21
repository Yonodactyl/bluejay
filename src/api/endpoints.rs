pub struct Endpoints {
    base_url: String,
}

impl Endpoints {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    pub fn create_session(&self) -> String {
        format!("{}/xrpc/com.atproto.server.createSession", self.base_url)
    }

    pub fn get_timeline(&self, limit: usize) -> String {
        format!(
            "{}/xrpc/app.bsky.feed.getTimeline?limit={}",
            self.base_url, limit
        )
    }

    pub fn get_author_feed(&self, actor: &str, limit: usize) -> String {
        format!(
            "{}/xrpc/app.bsky.feed.getAuthorFeed?actor={}&limit={}",
            self.base_url, actor, limit
        )
    }
}

impl Default for Endpoints {
    fn default() -> Self {
        Self::new("https://bsky.social")
    }
}
