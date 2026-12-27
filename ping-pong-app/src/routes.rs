use axum::{Router, routing::get};

use crate::pong::pong;

pub fn router() -> Router {
    Router::new()
        .route("/pingpong", get(|| async { pong() }))
}
