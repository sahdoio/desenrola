use std::collections::BTreeMap;

use axum::Json;
use axum::extract::FromRequestParts;
use axum::http::{HeaderValue, StatusCode, header, request::Parts};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::shared::domain::validation::ValidationError;
use crate::shared::infra::i18n::{self, Locale};

/// The request locale, negotiated from `Accept-Language`.
#[derive(Debug, Clone, Copy)]
pub struct RequestLocale(pub Locale);

impl<S: Send + Sync> FromRequestParts<S> for RequestLocale {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok());

        Ok(RequestLocale(Locale::negotiate(header)))
    }
}

/// A JSON request body whose parse failures are translated problems (400) instead of
/// axum's plain-text rejections. Missing fields should be `#[serde(default)]`, so the use case
/// reports them as validation errors per field.
pub struct JsonBody<T>(pub T);

impl<T, S> axum::extract::FromRequest<S> for JsonBody<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Problem;

    async fn from_request(request: axum::extract::Request, state: &S) -> Result<Self, Problem> {
        let header = request
            .headers()
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|value| value.to_str().ok());
        let locale = Locale::negotiate(header);

        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(JsonBody(value)),
            Err(_) => Err(Problem::new(
                StatusCode::BAD_REQUEST,
                "http.invalid_json",
                locale,
            )),
        }
    }
}

/// An `application/problem+json` error (RFC 9457) with a stable `code` and a translated `detail`.
#[derive(Debug, Serialize)]
pub struct Problem {
    #[serde(skip)]
    status: StatusCode,
    title: &'static str,
    code: &'static str,
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<BTreeMap<String, Vec<String>>>,
}

impl Problem {
    pub fn new(status: StatusCode, code: &'static str, locale: Locale) -> Self {
        Problem {
            status,
            title: status.canonical_reason().unwrap_or("Error"),
            code,
            detail: i18n::translate(locale, code),
            errors: None,
        }
    }

    pub fn validation(error: &ValidationError, locale: Locale) -> Self {
        let errors = error
            .fields
            .iter()
            .map(|(field, keys)| {
                let messages = keys
                    .iter()
                    .map(|key| i18n::translate(locale, key))
                    .collect();
                (field.clone(), messages)
            })
            .collect();

        Problem {
            errors: Some(errors),
            ..Problem::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation.failed",
                locale,
            )
        }
    }

    /// Logs the cause server-side and answers a generic 500 that exposes nothing.
    pub fn internal(error: &dyn std::fmt::Display, locale: Locale) -> Self {
        tracing::error!(error = %error, "unexpected error");
        Problem::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "http.internal_error",
            locale,
        )
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        let status = self.status;
        let mut response = (status, Json(self)).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/problem+json"),
        );
        response
    }
}
