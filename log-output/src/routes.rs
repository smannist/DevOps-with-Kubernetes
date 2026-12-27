use axum::{routing::get, Router};
use uuid::Uuid;

use crate::status::current_status;

pub fn router(id: Uuid) -> Router {
    Router::new().route(
        "/",
        get(move || async move { current_status(id) }),
    )
}
