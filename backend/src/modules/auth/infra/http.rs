//! `POST /users` (sign up), `POST|GET|DELETE /session` (sign in, who am I, sign out).

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::modules::auth::app::{LogInInput, RegisterUserInput, UseCases};
use crate::modules::auth::domain::{AuthError, User, normalize_email, session_ttl};
use crate::shared::infra::http_server::{self, JsonBody, Problem, RequestLocale, WebSettings};
use crate::shared::infra::i18n::Locale;

pub const SESSION_COOKIE: &str = "DESENROLASID";

#[derive(Clone)]
struct AuthHttp {
    use_cases: Arc<UseCases>,
    web: WebSettings,
}

pub fn routes(use_cases: Arc<UseCases>, web: WebSettings) -> Router {
    let json_only = || middleware::from_fn(http_server::require_json);

    Router::new()
        .route("/users", post(sign_up).layer(json_only()))
        .route(
            "/session",
            get(show).merge(post(sign_in).delete(sign_out).layer(json_only())),
        )
        .with_state(AuthHttp { use_cases, web })
}

#[derive(Serialize)]
struct UserBody {
    id: Uuid,
    name: String,
    email: String,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct UserEnvelope {
    user: UserBody,
}

impl From<User> for UserEnvelope {
    fn from(user: User) -> UserEnvelope {
        UserEnvelope {
            user: UserBody {
                id: user.id,
                name: user.name,
                email: user.email,
                created_at: user.created_at,
            },
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SignUpRequest {
    name: String,
    email: String,
    password: String,
    password_confirmation: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SignInRequest {
    email: String,
    password: String,
}

type Peer = Option<Extension<ConnectInfo<SocketAddr>>>;

fn peer_address(peer: Peer) -> Option<SocketAddr> {
    peer.map(|Extension(ConnectInfo(address))| address)
}

async fn sign_up(
    State(http): State<AuthHttp>,
    RequestLocale(locale): RequestLocale,
    peer: Peer,
    headers: HeaderMap,
    JsonBody(body): JsonBody<SignUpRequest>,
) -> Result<Response, Problem> {
    let client = http.web.client(&headers, peer_address(peer));
    http.web
        .throttle(
            &format!("sign_up:{client}"),
            5,
            Duration::from_secs(600),
            locale,
        )
        .await?;

    let user = http
        .use_cases
        .register_user
        .execute(RegisterUserInput {
            name: body.name,
            email: body.email,
            password: body.password,
            password_confirmation: body.password_confirmation,
        })
        .await
        .map_err(|error| problem(error, locale))?;

    signed_in(&http, user, StatusCode::CREATED, locale).await
}

async fn sign_in(
    State(http): State<AuthHttp>,
    RequestLocale(locale): RequestLocale,
    peer: Peer,
    headers: HeaderMap,
    JsonBody(body): JsonBody<SignInRequest>,
) -> Result<Response, Problem> {
    let client = http.web.client(&headers, peer_address(peer));
    let key = format!("sign_in:{client}:{}", normalize_email(&body.email));
    http.web
        .throttle(&key, 5, Duration::from_secs(60), locale)
        .await?;

    let user = http
        .use_cases
        .log_in
        .execute(LogInInput {
            email: body.email,
            password: body.password,
        })
        .await
        .map_err(|error| problem(error, locale))?;

    // A new session id on sign-in: whatever session the browser had ends here.
    if let Some(token) = session_token(&headers) {
        http.use_cases
            .end_session
            .execute(&token)
            .await
            .map_err(|error| problem(error, locale))?;
    }

    signed_in(&http, user, StatusCode::OK, locale).await
}

async fn sign_out(
    State(http): State<AuthHttp>,
    RequestLocale(locale): RequestLocale,
    headers: HeaderMap,
) -> Result<Response, Problem> {
    if let Some(token) = session_token(&headers) {
        http.use_cases
            .end_session
            .execute(&token)
            .await
            .map_err(|error| problem(error, locale))?;
    }

    let mut response = StatusCode::NO_CONTENT.into_response();
    set_cookie(&mut response, &clear_cookie(&http.web));
    Ok(response)
}

async fn show(
    State(http): State<AuthHttp>,
    RequestLocale(locale): RequestLocale,
    headers: HeaderMap,
) -> Result<Json<UserEnvelope>, Problem> {
    let token =
        session_token(&headers).ok_or_else(|| problem(AuthError::Unauthenticated, locale))?;
    let user = http
        .use_cases
        .current_user
        .execute(&token)
        .await
        .map_err(|error| problem(error, locale))?;

    Ok(Json(user.into()))
}

async fn signed_in(
    http: &AuthHttp,
    user: User,
    status: StatusCode,
    locale: Locale,
) -> Result<Response, Problem> {
    let started = http
        .use_cases
        .start_session
        .execute(user.id)
        .await
        .map_err(|error| problem(error, locale))?;

    let mut response = (status, Json(UserEnvelope::from(user))).into_response();
    set_cookie(&mut response, &session_cookie(&http.web, &started.token));
    Ok(response)
}

fn problem(error: AuthError, locale: Locale) -> Problem {
    match &error {
        AuthError::Invalid(invalid) => Problem::validation(invalid, locale),
        AuthError::EmailTaken => Problem::new(StatusCode::CONFLICT, error.key(), locale),
        AuthError::InvalidCredentials | AuthError::Unauthenticated => {
            Problem::new(StatusCode::UNAUTHORIZED, error.key(), locale)
        }
        AuthError::Unexpected(cause) => Problem::internal(cause, locale),
    }
}

fn session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, value)| *name == SESSION_COOKIE && !value.is_empty())
        .map(|(_, value)| value.to_owned())
}

fn session_cookie(web: &WebSettings, token: &str) -> String {
    cookie(web, token, session_ttl().num_seconds())
}

fn clear_cookie(web: &WebSettings) -> String {
    cookie(web, "", 0)
}

fn cookie(web: &WebSettings, value: &str, max_age: i64) -> String {
    let secure = if web.secure_cookies { "; Secure" } else { "" };
    format!("{SESSION_COOKIE}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Lax{secure}")
}

fn set_cookie(response: &mut Response, cookie: &str) {
    if let Ok(value) = HeaderValue::from_str(cookie) {
        response.headers_mut().append(header::SET_COOKIE, value);
    }
}
