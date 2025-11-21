mod api;
mod config;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let config = config::Config::load()?;

    let mut client = api::BlueskyClient::new();
    client
        .login(&config.auth.handle, &config.auth.app_password)
        .await?;

    let timeline = client.get_timeline(10).await?;

    println!("Fetched {} posts:", timeline.feed.len());
    for item in timeline.feed.iter().take(3) {
        println!("\n@{}: {}", item.post.author.handle, item.post.record.text);
    }

    Ok(())
}
