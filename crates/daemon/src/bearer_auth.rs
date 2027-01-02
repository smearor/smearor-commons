//! `bearer_auth` - the axum middleware enforcing
//! `Authorization: Bearer <token>` against [`InterfaceAuth`] on a
//! daemon's HTTP routes (GraphQL `POST`, MCP streamable HTTP).
//!
//! Mounted via `route_layer(middleware::from_fn_with_state(auth,
//! bearer_auth))`; unauthenticated requests get `401`. When the auth
//! carries no token every request passes.

use crate::InterfaceAuth;
use axum::extract::Request;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;

/// 401 unless the `Authorization` header carries the session token.
pub async fn bearer_auth(State(auth): State<InterfaceAuth>, request: Request, next: Next) -> Result<Response, StatusCode> {
    if auth.accepts_bearer(request.headers().get(AUTHORIZATION).and_then(|value| value.to_str().ok())) {
        return Ok(next.run(request).await);
    }
    Err(StatusCode::UNAUTHORIZED)
}
