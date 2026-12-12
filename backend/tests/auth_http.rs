use axum::Router;
use axum::body::Body;
use axum::http::{Request, Response, StatusCode, header};
use desenrola::modules::auth::{AuthModule, SESSION_COOKIE};
use desenrola::shared::infra::http_server::{self, WebSettings};
use desenrola::shared::infra::postgres::testing::TestDatabase;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

fn app(database: &TestDatabase) -> Router {
    let auth = AuthModule::new(database.pool.clone(), WebSettings::local());
    http_server::new(&[&auth])
}

struct Reply {
    status: StatusCode,
    cookie: Option<String>,
    body: Value,
}

impl Reply {
    // The `name=value` pair a browser would send back.
    fn session(&self) -> String {
        self.cookie
            .as_deref()
            .and_then(|cookie| cookie.split(';').next())
            .expect("a session cookie")
            .to_owned()
    }
}

async fn send(app: &Router, request: Request<Body>) -> Reply {
    let response: Response<_> = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .map(|value| value.to_str().unwrap().to_owned());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Reply {
        status,
        cookie,
        body,
    }
}

fn post(path: &str, body: Value, language: &str) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT_LANGUAGE, language)
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn with_cookie(mut request: Request<Body>, cookie: &str) -> Request<Body> {
    request
        .headers_mut()
        .insert(header::COOKIE, cookie.parse().unwrap());
    request
}

fn show(cookie: Option<&str>) -> Request<Body> {
    let request = Request::get("/api/session").body(Body::empty()).unwrap();
    match cookie {
        Some(cookie) => with_cookie(request, cookie),
        None => request,
    }
}

fn sign_out(cookie: &str) -> Request<Body> {
    let request = Request::delete("/api/session")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap();
    with_cookie(request, cookie)
}

fn ana() -> Value {
    json!({
        "name": "Ana",
        "email": "ana@email.com",
        "password": "secret123",
        "password_confirmation": "secret123"
    })
}

#[tokio::test]
async fn sign_up_starts_a_session_and_sign_out_ends_it() {
    let database = TestDatabase::new().await;
    let app = app(&database);

    let signed_up = send(&app, post("/api/users", ana(), "pt-BR")).await;
    assert_eq!(signed_up.status, StatusCode::CREATED);
    assert_eq!(signed_up.body["user"]["email"], "ana@email.com");
    assert!(signed_up.body["user"].get("password_hash").is_none());
    let cookie = signed_up.cookie.clone().unwrap();
    assert!(cookie.starts_with(&format!("{SESSION_COOKIE}=")));
    for attribute in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=2592000"] {
        assert!(cookie.contains(attribute), "{attribute} in {cookie}");
    }

    let me = send(&app, show(Some(&signed_up.session()))).await;
    assert_eq!(me.status, StatusCode::OK);
    assert_eq!(me.body["user"]["name"], "Ana");

    let out = send(&app, sign_out(&signed_up.session())).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    assert!(out.cookie.unwrap().contains("Max-Age=0"));

    let after = send(&app, show(Some(&signed_up.session()))).await;
    assert_eq!(after.status, StatusCode::UNAUTHORIZED);
    assert_eq!(after.body["code"], "auth.unauthenticated");

    database.drop().await;
}

#[tokio::test]
async fn sign_up_reports_taken_emails_and_invalid_fields_in_both_languages() {
    let database = TestDatabase::new().await;
    let app = app(&database);
    send(&app, post("/api/users", ana(), "pt-BR")).await;

    let taken = send(&app, post("/api/users", ana(), "pt-BR")).await;
    assert_eq!(taken.status, StatusCode::CONFLICT);
    assert_eq!(taken.body["detail"], "Este e-mail já está cadastrado.");

    let invalid = send(&app, post("/api/users", json!({ "email": "x" }), "en")).await;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(invalid.body["code"], "validation.failed");
    assert_eq!(invalid.body["errors"]["name"][0], "Enter your name.");
    assert_eq!(invalid.body["errors"]["email"][0], "Enter a valid email.");
    assert_eq!(
        invalid.body["errors"]["password"][0],
        "Enter your password."
    );

    let broken = Request::post("/api/users")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{not json"))
        .unwrap();
    assert_eq!(send(&app, broken).await.status, StatusCode::BAD_REQUEST);

    let form = Request::post("/api/users")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("name=Ana"))
        .unwrap();
    assert_eq!(
        send(&app, form).await.status,
        StatusCode::UNSUPPORTED_MEDIA_TYPE
    );

    database.drop().await;
}

#[tokio::test]
async fn sign_in_rotates_the_session_and_fails_uniformly() {
    let database = TestDatabase::new().await;
    let app = app(&database);
    let signed_up = send(&app, post("/api/users", ana(), "pt-BR")).await;

    let credentials = json!({ "email": "ANA@email.com", "password": "secret123" });
    let signed_in = send(
        &app,
        with_cookie(
            post("/api/session", credentials, "pt-BR"),
            &signed_up.session(),
        ),
    )
    .await;
    assert_eq!(signed_in.status, StatusCode::OK);
    assert_eq!(signed_in.body["user"]["email"], "ana@email.com");
    assert_ne!(signed_in.session(), signed_up.session());
    assert_eq!(
        send(&app, show(Some(&signed_up.session()))).await.status,
        StatusCode::UNAUTHORIZED,
        "the previous session ended"
    );
    assert_eq!(
        send(&app, show(Some(&signed_in.session()))).await.status,
        StatusCode::OK
    );

    let wrong_password = json!({ "email": "ana@email.com", "password": "wrong-pass" });
    let unknown_email = json!({ "email": "nobody@email.com", "password": "secret123" });
    let a = send(&app, post("/api/session", wrong_password, "pt-BR")).await;
    let b = send(&app, post("/api/session", unknown_email, "pt-BR")).await;
    assert_eq!(
        (a.status, b.status),
        (StatusCode::UNAUTHORIZED, StatusCode::UNAUTHORIZED)
    );
    assert_eq!(a.body, b.body);
    assert_eq!(a.body["detail"], "E-mail ou senha inválidos.");

    database.drop().await;
}

#[tokio::test]
async fn visitors_have_no_session_and_can_sign_out_anyway() {
    let database = TestDatabase::new().await;
    let app = app(&database);

    let me = send(&app, show(None)).await;
    assert_eq!(me.status, StatusCode::UNAUTHORIZED);

    let out = send(&app, sign_out(&format!("{SESSION_COOKIE}=unknown"))).await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);

    database.drop().await;
}

#[tokio::test]
async fn sign_in_attempts_are_rate_limited() {
    let database = TestDatabase::new().await;
    let app = app(&database);
    let attempt = || {
        post(
            "/api/session",
            json!({ "email": "ana@email.com", "password": "wrong-pass" }),
            "en",
        )
    };

    for _ in 0..5 {
        assert_eq!(send(&app, attempt()).await.status, StatusCode::UNAUTHORIZED);
    }
    let blocked = send(&app, attempt()).await;
    assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(blocked.body["code"], "http.too_many_requests");

    database.drop().await;
}
