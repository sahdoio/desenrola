use anyhow::Context;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::auth::domain::ports::{SessionRepository, UserRepository};
use crate::modules::auth::domain::{AuthError, Credentials, NewSession, NewUser, Session, User};

const UNIQUE_VIOLATION: &str = "23505";

pub struct PgUsers {
    pool: PgPool,
}

impl PgUsers {
    pub fn new(pool: PgPool) -> PgUsers {
        PgUsers { pool }
    }
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: Uuid,
    name: String,
    email: String,
    workspace_id: Uuid,
    created_at: DateTime<Utc>,
    password_hash: String,
}

impl UserRow {
    fn into_credentials(self) -> Credentials {
        Credentials {
            password_hash: self.password_hash,
            user: User {
                id: self.id,
                name: self.name,
                email: self.email,
                workspace_id: self.workspace_id,
                created_at: self.created_at,
            },
        }
    }
}

// The personal workspace is the one the person owns.
macro_rules! select_user {
    ($filter:literal) => {
        concat!(
            "SELECT u.id, u.name, u.email, m.workspace_id, u.created_at, u.password_hash
             FROM users u
             JOIN workspace_members m ON m.user_id = u.id AND m.role = 'owner'
             WHERE ",
            $filter
        )
    };
}

#[async_trait]
impl UserRepository for PgUsers {
    async fn create_with_workspace(
        &self,
        user: NewUser,
        workspace_name: &str,
    ) -> Result<User, AuthError> {
        let mut transaction = self.pool.begin().await.context("postgres: begin")?;

        let inserted = sqlx::query_as::<_, (Uuid, DateTime<Utc>)>(
            "INSERT INTO users (name, email, password_hash) VALUES ($1, $2, $3)
             RETURNING id, created_at",
        )
        .bind(&user.name)
        .bind(&user.email)
        .bind(&user.password_hash)
        .fetch_one(&mut *transaction)
        .await;

        let (id, created_at) = match inserted {
            Ok(row) => row,
            Err(error)
                if error
                    .as_database_error()
                    .and_then(|database| database.code())
                    .is_some_and(|code| code == UNIQUE_VIOLATION) =>
            {
                return Err(AuthError::EmailTaken);
            }
            Err(error) => {
                return Err(anyhow::Error::new(error)
                    .context("postgres: insert user")
                    .into());
            }
        };

        let workspace_id: Uuid =
            sqlx::query_scalar("INSERT INTO workspaces (name) VALUES ($1) RETURNING id")
                .bind(workspace_name)
                .fetch_one(&mut *transaction)
                .await
                .context("postgres: insert workspace")?;

        sqlx::query(
            "INSERT INTO workspace_members (workspace_id, user_id, role) VALUES ($1, $2, 'owner')",
        )
        .bind(workspace_id)
        .bind(id)
        .execute(&mut *transaction)
        .await
        .context("postgres: insert workspace member")?;

        transaction.commit().await.context("postgres: commit")?;

        Ok(User {
            id,
            name: user.name,
            email: user.email,
            workspace_id,
            created_at,
        })
    }

    async fn find_credentials(&self, email: &str) -> anyhow::Result<Option<Credentials>> {
        let row: Option<UserRow> = sqlx::query_as(select_user!("u.email = $1"))
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .context("postgres: find user by email")?;
        Ok(row.map(UserRow::into_credentials))
    }

    async fn find(&self, id: Uuid) -> anyhow::Result<Option<User>> {
        let row: Option<UserRow> = sqlx::query_as(select_user!("u.id = $1"))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .context("postgres: find user")?;
        Ok(row.map(|row| row.into_credentials().user))
    }
}

pub struct PgSessions {
    pool: PgPool,
}

impl PgSessions {
    pub fn new(pool: PgPool) -> PgSessions {
        PgSessions { pool }
    }
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: Uuid,
    expires_at: DateTime<Utc>,
}

impl From<SessionRow> for Session {
    fn from(row: SessionRow) -> Session {
        Session {
            id: row.id,
            user_id: row.user_id,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl SessionRepository for PgSessions {
    async fn create(&self, session: NewSession) -> anyhow::Result<Session> {
        let row: SessionRow = sqlx::query_as(
            "INSERT INTO sessions (user_id, token_digest, expires_at) VALUES ($1, $2, $3)
             RETURNING id, user_id, expires_at",
        )
        .bind(session.user_id)
        .bind(&session.token_digest)
        .bind(session.expires_at)
        .fetch_one(&self.pool)
        .await
        .context("postgres: insert session")?;
        Ok(row.into())
    }

    async fn find_by_digest(&self, token_digest: &[u8]) -> anyhow::Result<Option<Session>> {
        let row: Option<SessionRow> =
            sqlx::query_as("SELECT id, user_id, expires_at FROM sessions WHERE token_digest = $1")
                .bind(token_digest)
                .fetch_optional(&self.pool)
                .await
                .context("postgres: find session")?;
        Ok(row.map(Session::from))
    }

    async fn delete_by_digest(&self, token_digest: &[u8]) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM sessions WHERE token_digest = $1")
            .bind(token_digest)
            .execute(&self.pool)
            .await
            .context("postgres: delete session")?;
        Ok(())
    }
}
