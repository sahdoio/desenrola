use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::middleware;
use axum::routing::post;
use axum::{Router, response::Response};
use desenrola::shared::infra::http_server::{self, Module};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

async fn send(app: Router, request: Request<Body>) -> (Response<()>, Value) {
    let response = app.oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (Response::from_parts(parts, ()), json)
}

#[tokio::test]
async fn health_is_ok_and_echoes_a_request_id() {
    let request = Request::get("/api/health").body(Body::empty()).unwrap();

    let (response, body) = send(http_server::new(&[]), request).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert!(response.headers().contains_key("x-request-id"));
}

#[tokio::test]
async fn unknown_routes_are_translated_problems() {
    for (language, detail) in [
        ("pt-BR", "O recurso solicitado não foi encontrado."),
        ("en", "The requested resource was not found."),
    ] {
        let request = Request::get("/api/nope")
            .header(header::ACCEPT_LANGUAGE, language)
            .body(Body::empty())
            .unwrap();

        let (response, body) = send(http_server::new(&[]), request).await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
        assert_eq!(body["code"], "http.not_found");
        assert_eq!(body["detail"], detail);
    }
}

struct Echo;

impl Module for Echo {
    fn routes(&self) -> Router {
        Router::new().route(
            "/echo",
            post(|body: String| async move { body })
                .layer(middleware::from_fn(http_server::require_json)),
        )
    }
}

#[tokio::test]
async fn writes_require_json() {
    let app = || http_server::new(&[&Echo]);

    let form = Request::post("/api/echo")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from("a=1"))
        .unwrap();
    let (response, body) = send(app(), form).await;
    assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(body["code"], "http.unsupported_media_type");

    let json = Request::post("/api/echo")
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .body(Body::from("{}"))
        .unwrap();
    let (response, _) = send(app(), json).await;
    assert_eq!(response.status(), StatusCode::OK);
}
