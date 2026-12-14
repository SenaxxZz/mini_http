use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(page))
        .route("/version", get(version));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();

}
async fn page() -> &'static str {
    println!("requete recue");
    "mini_http"
}

async fn version() -> &'static str {
    "0.1.0"
}