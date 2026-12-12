//! The HTTP server every module plugs into: `/api` routes, global middlewares,
//! `application/problem+json` errors and the health check.

mod problem;
mod web;

use std::any::Any;

use axum::body::Body;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;

pub use problem::{JsonBody, Problem, RequestLocale};
pub use web::WebSettings;

use crate::shared::infra::i18n::Locale;

/// A business module exposes its routes, already bound to its own state, relative to `/api`.
pub trait Module {
    fn routes(&self) -> Router;
}

pub fn new(modules: &[&dyn Module]) -> Router {
    let api = modules.iter().fold(
        Router::new().route("/health", get(health)),
        |router, module| router.merge(module.routes()),
    );

    Router::new()
        .nest("/api", api)
        .fallback(not_found)
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(TraceLayer::new_for_http().make_span_with(request_span))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
}

/// Per-route middleware for writes: only `application/json` bodies are accepted, which is also
/// the CSRF defence of a same-origin API without CORS.
pub async fn require_json(locale: RequestLocale, request: Request, next: Next) -> Response {
    let is_json = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("application/json"));

    if !is_json {
        return Problem::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "http.unsupported_media_type",
            locale.0,
        )
        .into_response();
    }

    next.run(request).await
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

async fn not_found(locale: RequestLocale) -> Problem {
    Problem::new(StatusCode::NOT_FOUND, "http.not_found", locale.0)
}

fn panic_response(_: Box<dyn Any + Send + 'static>) -> Response {
    tracing::error!("handler panicked");
    Problem::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        "http.internal_error",
        Locale::default(),
    )
    .into_response()
}

// Method, path and request id only: never query strings, headers or bodies.
fn request_span(request: &axum::http::Request<Body>) -> tracing::Span {
    let request_id = request
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    tracing::info_span!(
        "request",
        method = %request.method(),
        path = request.uri().path(),
        request_id,
    )
}
