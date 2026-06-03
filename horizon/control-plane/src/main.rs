use horizon_control_plane::app;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("listening on :8080");
    axum::serve(listener, app()).await.unwrap();
}
