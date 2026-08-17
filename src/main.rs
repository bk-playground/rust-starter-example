use clap::Parser;
use tracing::{debug, info};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(about = "Fetch a URL with an HTTP GET request")]
struct Cli {
    /// URL to fetch
    url: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "debug".into()))
        .init();

    let cli = Cli::parse();
    debug!(url = %cli.url, "sending GET request");

    let response = reqwest::get(&cli.url).await?;
    let status = response.status();
    let body = response.text().await?;

    info!(%status, bytes = body.len(), "received response");
    print!("{body}");

    Ok(())
}
