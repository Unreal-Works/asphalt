use clap::Parser;
use dotenvy::dotenv;
use fs_err::tokio as fs;
use indicatif::MultiProgress;
use log::LevelFilter;
use schemars::schema_for;

pub mod asset;
pub mod cli;
pub mod config;
pub mod glob;
pub mod hash;
pub mod lockfile;
pub mod migrate_lockfile;
pub mod sync;
pub mod upload;
pub mod util;
pub mod web_api;

use cli::{Cli, Commands};
use config::Config;
use migrate_lockfile::migrate_lockfile;
use sync::sync;
use upload::upload;

/// Parse CLI arguments and run Asphalt directly in-process.
pub async fn run_from_args<I, T>(args: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let parsed = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(err) => {
            if !err.use_stderr() {
                print!("{err}");
                return Ok(());
            }
            return Err(err.into());
        }
    };
    run(parsed).await
}

/// Execute an already-parsed Asphalt CLI command.
pub async fn run(args: Cli) -> anyhow::Result<()> {
    let _ = dotenv();

    let mut binding = env_logger::Builder::new();
    let logger = binding
        .filter_level(LevelFilter::Info)
        .filter_module("asphalt", args.verbose.log_level_filter())
        .format_timestamp(None)
        .format_module_path(false)
        .build();

    let level = logger.filter();

    let multi_progress = MultiProgress::new();
    // Ignore init errors when the host binary already installed a global logger.
    if indicatif_log_bridge::LogWrapper::new(multi_progress.clone(), logger)
        .try_init()
        .is_ok()
    {
        log::set_max_level(level);
    }

    match args.command {
        Commands::Sync(args) => sync(args, multi_progress).await,
        Commands::Upload(args) => upload(args).await,
        Commands::MigrateLockfile(args) => migrate_lockfile(args).await,
        Commands::GenerateConfigSchema => generate_config_schema().await,
    }
}

async fn generate_config_schema() -> anyhow::Result<()> {
    let schema = schema_for!(Config);
    fs::write(
        "schema.json",
        serde_json::to_string_pretty(&schema).unwrap(),
    )
    .await?;

    Ok(())
}
