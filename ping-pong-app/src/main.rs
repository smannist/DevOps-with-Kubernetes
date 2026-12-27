use tokio::net::TcpListener;

mod pong;
mod routes;

#[tokio::main]
async fn main() {
    let listener =
        TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, routes::router()).await.unwrap();
}
