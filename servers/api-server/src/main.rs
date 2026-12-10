mod todo;
mod router;
mod api;
mod error;

use sqlx::SqlitePool;
use router::create_router;


#[tokio::main]
async fn main() {
    // Инициализация трассировки и ведения журнала
    init_tracing();

    // Инициализация пула базы данных
    let dbpool = init_dbpool()
        .await
        .expect("couldn't initialize database pool");

    // Инициализация сервиса и маршрутов
    let router = create_router(dbpool).await;

    // Адрес из env или значение по умолчанию
    let bind_addr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string());

    // Создание TCP listener
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("couldn't bind to address");

    // Запуск HTTP-сервера (Axum 0.7/0.8)
    axum::serve(listener, router)
        .await
        .expect("unable to start server");
}

fn init_tracing() {
    use tracing_subscriber::{
        filter::LevelFilter,
        fmt,
        prelude::*,
        EnvFilter,
    };

    // Получаем RUST_LOG или используем значение по умолчанию
    let rust_log = std::env::var(EnvFilter::DEFAULT_ENV)
        .unwrap_or_else(|_| "sqlx=info,tower_http=debug,info".to_string());

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .parse_lossy(rust_log),
        )
        .init();
}

async fn init_dbpool() -> Result<SqlitePool, Box<dyn std::error::Error + Send + Sync>> {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use std::str::FromStr;

    let db_connection_str = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:db.sqlite".to_string());

    // Настройки подключения
    let options = SqliteConnectOptions::from_str(&db_connection_str)?
        .create_if_missing(true);

    // Создаём пул соединений
    let dbpool = SqlitePoolOptions::new()
        .connect_with(options)
        .await?;

    // Выполняем миграции
    sqlx::migrate!("./migrations")
        .run(&dbpool)
        .await?;

    Ok(dbpool)
}