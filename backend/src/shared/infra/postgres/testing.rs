//! Test support: each test gets its own migrated schema in the test database
//! (`TEST_DATABASE_URL`), so tests run in parallel against real PostgreSQL.

use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, Executor, PgPool};

pub struct TestDatabase {
    pub pool: PgPool,
    admin: PgPool,
    schema: String,
}

impl TestDatabase {
    pub async fn new() -> TestDatabase {
        let url = std::env::var("TEST_DATABASE_URL")
            .expect("TEST_DATABASE_URL must be set; run the tests with `make test`");
        let schema = format!("test_{}", uuid::Uuid::new_v4().simple());

        let admin = PgPoolOptions::new()
            .max_connections(1)
            .connect(&url)
            .await
            .expect("connect to the test database");
        admin
            .execute(AssertSqlSafe(format!(r#"CREATE SCHEMA "{schema}""#)))
            .await
            .expect("create the test schema");

        let search_path = format!(r#"SET search_path TO "{schema}""#);
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .after_connect(move |connection, _| {
                let search_path = search_path.clone();
                Box::pin(async move {
                    connection.execute(AssertSqlSafe(search_path)).await?;
                    Ok(())
                })
            })
            .connect(&url)
            .await
            .expect("connect to the test schema");

        super::migrate(&pool)
            .await
            .expect("migrate the test schema");

        TestDatabase {
            pool,
            admin,
            schema,
        }
    }

    /// Drops the schema. Call it at the end of the test; a failed test leaves its schema
    /// behind, which `make db-test-clean` removes.
    pub async fn drop(self) {
        self.pool.close().await;
        self.admin
            .execute(AssertSqlSafe(format!(
                r#"DROP SCHEMA "{}" CASCADE"#,
                self.schema
            )))
            .await
            .expect("drop the test schema");
    }
}
