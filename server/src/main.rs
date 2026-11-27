use sqlx::SqlitePool;

#[tokio::main]
async fn main() {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:aura.db?mode=rwc".into());
    // Loopback only: the iOS simulator shares it, the Android emulator reaches it as 10.0.2.2.
    let addr = std::env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());

    let db = SqlitePool::connect(&url).await.expect("open database");
    server::migrate(&db).await.expect("run migrations");

    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind address");
    println!("aura server listening on http://{addr}");
    axum::serve(listener, server::app(db)).await.expect("server error");
}
