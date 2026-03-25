//! AetherLoader CLI — plugin scaffolding, building, and publishing.
use clap::{Parser, Subcommand};
use anyhow::Result;

mod commands;

#[derive(Parser)]
#[command(
    name = "aether",
    about = "AetherLoader CLI — create, build, and publish LoL client plugins",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new AetherLoader plugin
    Init {
        /// Plugin name
        name: Option<String>,
        /// Template to use: vanilla-js | typescript | solid-tsx
        #[arg(short, long, default_value = "typescript")]
        template: String,
    },
    /// Build the plugin (TypeScript -> bundled JS)
    Build {
        /// Build in watch mode
        #[arg(short, long)]
        watch: bool,
    },
    /// Start dev server with hot-reload
    Dev,
    /// Validate plugin manifest, types, and sandbox compatibility
    Validate,
    /// Publish the plugin to the AetherLoader marketplace
    Publish,
    /// Authenticate with the marketplace
    Login,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("aether=info")
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { name, template } => {
            commands::init::run(name, template).await
        }
        Commands::Build { watch } => {
            commands::build::run(watch).await
        }
        Commands::Dev => {
            commands::dev::run().await
        }
        Commands::Validate => {
            commands::validate::run().await
        }
        Commands::Publish => {
            commands::publish::run().await
        }
        Commands::Login => {
            commands::login::run().await
        }
    }
}
