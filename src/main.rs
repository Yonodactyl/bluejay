mod config;

use anyhow::Result;

fn main() -> Result<()> {
    let config = config::Config::load()?;
    println!("Loaded config for handle: {}", config.auth.handle);
    Ok(())
}
