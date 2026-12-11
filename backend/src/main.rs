//! The only place that reads configuration (environment variables) and builds modules.

use anyhow::Context;
use clap::{Parser, Subcommand};
use desenrola::shared::infra::{http_server, postgres};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "desenrola", about = "Desenrola API and tooling")]
struct Cli {
    #[arg(long, env = "DATABASE_URL", global = true, hide_env_values = true)]
    database_url: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the HTTP API
    Serve {
        #[arg(long, env = "ADDR", default_value = "127.0.0.1:8090")]
        addr: String,
    },
    /// Manage database migrations
    Migrate {
        #[command(subcommand)]
        action: Migrate,
    },
}

#[derive(Subcommand)]
enum Migrate {
    /// Apply pending migrations
    Up,
    /// Roll back the latest migration
    Down,
    /// List migrations and their state
    Status,
    /// Roll back every migration
    Reset,
    /// Roll back every migration, then apply them all again
    Fresh,
    /// Create an empty reversible migration: create NAME
    Create { name: String },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let cli = Cli::parse();

    if let Command::Migrate {
        action: Migrate::Create { name },
    } = &cli.command
    {
        for path in postgres::create_migration(name)? {
            println!("created {}", path.display());
        }
        return Ok(());
    }

    let url = cli
        .database_url
        .context("DATABASE_URL is required (see .env.example)")?;
    let pool = postgres::connect(&url).await?;

    match cli.command {
        Command::Serve { addr } => {
            postgres::require_migrated(&pool).await?;

            let app = http_server::new(&[]);
            let listener = tokio::net::TcpListener::bind(&addr)
                .await
                .with_context(|| format!("bind {addr}"))?;
            tracing::info!(%addr, "api listening");
            axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await?;
        }
        Command::Migrate { action } => match action {
            Migrate::Up => postgres::migrate(&pool).await?,
            Migrate::Down => postgres::rollback(&pool).await?,
            Migrate::Reset => postgres::reset(&pool).await?,
            Migrate::Fresh => {
                postgres::reset(&pool).await?;
                postgres::migrate(&pool).await?;
            }
            Migrate::Status => {
                for (version, description, applied) in postgres::status(&pool).await? {
                    let state = if applied { "applied" } else { "pending" };
                    println!("{state:8} {version}_{description}");
                }
            }
            Migrate::Create { .. } => unreachable!("handled before connecting"),
        },
    }

    Ok(())
}
