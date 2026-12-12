use std::sync::{Arc, Mutex};

use chrono::{DateTime, Duration, Utc};
use desenrola::modules::auth::app::{LogInInput, RegisterUserInput, UseCases};
use desenrola::modules::auth::domain::AuthError;
use desenrola::modules::auth::{self};
use desenrola::shared::domain::clock::Clock;
use desenrola::shared::infra::postgres::testing::TestDatabase;

struct FixedClock(Mutex<DateTime<Utc>>);

impl FixedClock {
    fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

fn ana() -> RegisterUserInput {
    RegisterUserInput {
        name: "Ana Souza".into(),
        email: "  Ana@Email.com ".into(),
        password: "secret123".into(),
        password_confirmation: "secret123".into(),
    }
}

fn use_cases(database: &TestDatabase) -> (UseCases, Arc<FixedClock>) {
    let clock = Arc::new(FixedClock(Mutex::new(Utc::now())));
    let mut deps = auth::deps(database.pool.clone());
    deps.clock = clock.clone();
    (UseCases::new(deps), clock)
}

#[tokio::test]
async fn sign_up_creates_the_person_and_their_personal_workspace() {
    let database = TestDatabase::new().await;
    let (auth, _) = use_cases(&database);

    let user = auth.register_user.execute(ana()).await.unwrap();

    assert_eq!(user.email, "ana@email.com");
    assert_eq!(user.name, "Ana Souza");
    let (workspace, role): (String, String) = sqlx::query_as(
        "SELECT w.name, m.role FROM workspaces w
         JOIN workspace_members m ON m.workspace_id = w.id
         WHERE m.user_id = $1 AND w.id = $2",
    )
    .bind(user.id)
    .bind(user.workspace_id)
    .fetch_one(&database.pool)
    .await
    .unwrap();
    assert_eq!((workspace.as_str(), role.as_str()), ("Ana Souza", "owner"));

    let stored: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_one(&database.pool)
        .await
        .unwrap();
    assert!(stored.starts_with("$argon2id$"));

    database.drop().await;
}

#[tokio::test]
async fn an_email_can_only_be_registered_once() {
    let database = TestDatabase::new().await;
    let (auth, _) = use_cases(&database);
    auth.register_user.execute(ana()).await.unwrap();

    let again = RegisterUserInput {
        email: "ANA@email.com".into(),
        ..ana()
    };
    let error = auth.register_user.execute(again).await.unwrap_err();

    assert!(matches!(error, AuthError::EmailTaken));
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&database.pool)
        .await
        .unwrap();
    let workspaces: i64 = sqlx::query_scalar("SELECT count(*) FROM workspaces")
        .fetch_one(&database.pool)
        .await
        .unwrap();
    assert_eq!((users, workspaces), (1, 1));

    database.drop().await;
}

#[tokio::test]
async fn sign_up_validates_every_field() {
    let database = TestDatabase::new().await;
    let (auth, _) = use_cases(&database);

    let error = auth
        .register_user
        .execute(RegisterUserInput {
            name: " ".into(),
            email: "not-an-email".into(),
            password: "short".into(),
            password_confirmation: "other".into(),
        })
        .await
        .unwrap_err();

    let AuthError::Invalid(invalid) = error else {
        panic!("expected a validation error, got {error:?}");
    };
    assert_eq!(invalid.fields["name"], vec!["auth.name_required"]);
    assert_eq!(invalid.fields["email"], vec!["auth.email_invalid"]);
    assert_eq!(invalid.fields["password"], vec!["auth.password_too_short"]);
    assert_eq!(
        invalid.fields["password_confirmation"],
        vec!["auth.password_confirmation_mismatch"]
    );

    database.drop().await;
}

#[tokio::test]
async fn log_in_accepts_only_the_right_password() {
    let database = TestDatabase::new().await;
    let (auth, _) = use_cases(&database);
    let user = auth.register_user.execute(ana()).await.unwrap();

    let signed_in = auth
        .log_in
        .execute(LogInInput {
            email: "ANA@email.com".into(),
            password: "secret123".into(),
        })
        .await
        .unwrap();
    assert_eq!(signed_in, user);

    for (email, password) in [
        ("ana@email.com", "wrong-pass"),
        ("nobody@email.com", "secret123"),
    ] {
        let error = auth
            .log_in
            .execute(LogInInput {
                email: email.into(),
                password: password.into(),
            })
            .await
            .unwrap_err();
        assert!(matches!(error, AuthError::InvalidCredentials), "{email}");
    }

    database.drop().await;
}

#[tokio::test]
async fn sessions_identify_the_person_until_they_end_or_expire() {
    let database = TestDatabase::new().await;
    let (auth, clock) = use_cases(&database);
    let user = auth.register_user.execute(ana()).await.unwrap();

    let started = auth.start_session.execute(user.id).await.unwrap();
    assert_eq!(
        auth.current_user.execute(&started.token).await.unwrap(),
        user
    );

    let stored: Vec<u8> = sqlx::query_scalar("SELECT token_digest FROM sessions")
        .fetch_one(&database.pool)
        .await
        .unwrap();
    assert_ne!(
        stored,
        started.token.as_bytes(),
        "only the digest is stored"
    );

    auth.end_session.execute(&started.token).await.unwrap();
    assert!(matches!(
        auth.current_user.execute(&started.token).await,
        Err(AuthError::Unauthenticated)
    ));

    let expiring = auth.start_session.execute(user.id).await.unwrap();
    clock.advance(Duration::days(30) + Duration::seconds(1));
    assert!(matches!(
        auth.current_user.execute(&expiring.token).await,
        Err(AuthError::Unauthenticated)
    ));
    assert!(matches!(
        auth.current_user.execute("unknown-token").await,
        Err(AuthError::Unauthenticated)
    ));

    database.drop().await;
}
