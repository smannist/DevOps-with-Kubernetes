use std::thread;

use tokio::net::TcpListener;
use uuid::Uuid;

mod routes;
mod status;

#[tokio::main]
async fn main() {
    let id = Uuid::new_v4();

    thread::spawn(move || status::log_status(id));

    let listener =
        TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, routes::router(id))
        .await
        .unwrap();
}
