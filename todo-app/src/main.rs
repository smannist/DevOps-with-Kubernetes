use std::env;

use tokio::net::TcpListener;

mod routes;

#[tokio::main]
async fn main() {
    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string());

    let listener =
        TcpListener::bind(format!("0.0.0.0:{port}"))
            .await
            .unwrap();

    println!("Server started in port {port}");

    axum::serve(listener, routes::router()).await.unwrap();
}
