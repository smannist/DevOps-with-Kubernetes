use std::env;

use axum::Router;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string());

    let listener =
        TcpListener::bind(format!("0.0.0.0:{port}"))
            .await
            .unwrap();

    println!("Server started in port {port}");

    axum::serve(listener, Router::new()).await.unwrap();
}
