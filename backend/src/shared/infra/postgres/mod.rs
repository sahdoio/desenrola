//! Connection pool and migrations. Every module's migrations live in one ordered,
//! reversible sequence in `migrations/` and are embedded in the binary.

pub mod testing;

use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{Context, bail};
use sqlx::PgPool;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;

pub static MIGRATOR: Migrator = sqlx::migrate!("src/shared/infra/postgres/migrations");

pub async fn connect(url: &str) -> anyhow::Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await
        .context("postgres: connect")
}

pub async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    MIGRATOR.run(pool).await.context("postgres: migrate up")
}

/// Rolls back the latest migration.
pub async fn rollback(pool: &PgPool) -> anyhow::Result<()> {
    let applied = applied_versions(pool).await?;
    let target = applied.iter().rev().nth(1).copied().unwrap_or(0);
    MIGRATOR
        .undo(pool, target)
        .await
        .context("postgres: migrate down")
}

pub async fn reset(pool: &PgPool) -> anyhow::Result<()> {
    MIGRATOR
        .undo(pool, 0)
        .await
        .context("postgres: migrate reset")
}

/// Every known migration and whether it has been applied.
pub async fn status(pool: &PgPool) -> anyhow::Result<Vec<(i64, String, bool)>> {
    let applied = applied_versions(pool).await?;
    Ok(up_migrations()
        .map(|m| {
            (
                m.version,
                m.description.to_string(),
                applied.contains(&m.version),
            )
        })
        .collect())
}

/// The API refuses to start while a migration is pending; it never migrates by itself.
pub async fn require_migrated(pool: &PgPool) -> anyhow::Result<()> {
    let applied = applied_versions(pool).await?;
    let pending: Vec<_> = up_migrations()
        .filter(|m| !applied.contains(&m.version))
        .map(|m| format!("{}_{}", m.version, m.description))
        .collect();

    if !pending.is_empty() {
        bail!(
            "pending migrations: {} (run `make db-migrate`)",
            pending.join(", ")
        );
    }
    Ok(())
}

/// Writes an empty reversible migration pair into the source tree.
pub fn create_migration(name: &str) -> anyhow::Result<[PathBuf; 2]> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        bail!("migration names are snake_case, for example create_users");
    }

    let directory =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/shared/infra/postgres/migrations");
    let version = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let up = directory.join(format!("{version}_{name}.up.sql"));
    let down = directory.join(format!("{version}_{name}.down.sql"));

    std::fs::write(&up, format!("-- {name}: up\n"))?;
    std::fs::write(&down, format!("-- {name}: down\n"))?;
    Ok([up, down])
}

fn up_migrations() -> impl Iterator<Item = &'static sqlx::migrate::Migration> {
    MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_up_migration())
}

async fn applied_versions(pool: &PgPool) -> anyhow::Result<BTreeSet<i64>> {
    let table_exists: bool =
        sqlx::query_scalar("SELECT to_regclass('_sqlx_migrations') IS NOT NULL")
            .fetch_one(pool)
            .await
            .context("postgres: look up the migrations table")?;
    if !table_exists {
        return Ok(BTreeSet::new());
    }

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success ORDER BY version")
            .fetch_all(pool)
            .await
            .context("postgres: list applied migrations")?;
    Ok(versions.into_iter().collect())
}
