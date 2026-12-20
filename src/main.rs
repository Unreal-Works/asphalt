use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    asphalt::run(asphalt::cli::Cli::parse()).await
}
