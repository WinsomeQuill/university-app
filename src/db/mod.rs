use sqlx::Executor;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::fs;

// Объявляем подмодули
pub mod models;
pub mod queries;

// Реэкспортируем часто используемые типы для удобства
pub use models::*;

pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}

pub async fn init_db_from_file(target_db_url: &str, schema_path: &str) -> Result<(), sqlx::Error> {
    // 1. Разбираем URL, чтобы получить базовую часть (без имени БД) и имя целевой БД
    let (system_base, db_name) = extract_db_name(target_db_url)?;
    let system_url = format!("{}postgres", system_base); // подключаемся к системной БД

    // 2. Подключаемся к postgres и создаём целевую БД, если её нет
    let system_pool = PgPool::connect(&system_url).await?;
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)")
            .bind(&db_name)
            .fetch_one(&system_pool)
            .await?;
    if !exists {
        sqlx::query(&format!("CREATE DATABASE {}", db_name))
            .execute(&system_pool)
            .await?;
    }
    system_pool.close().await; // закрываем соединение с postgres

    // 3. Подключаемся к целевой БД
    let target_pool = PgPool::connect(target_db_url).await?;

    // 4. Читаем и выполняем SQL-скрипт (разбиваем на операторы)
    let content = fs::read_to_string(schema_path)
        .map_err(|err| sqlx::Error::Protocol(format!("failed read schema: {err}")))?;

    let statements: Vec<&str> = content
        .split(';')
        .filter(|s| !s.trim().is_empty())
        .collect();

    for stmt in statements {
        let stmt_clean = stmt
            .lines()
            .map(|line| {
                if let Some(idx) = line.find("--") {
                    &line[..idx]
                } else {
                    line
                }
            })
            .collect::<Vec<&str>>()
            .join("\n");
        if !stmt_clean.trim().is_empty() {
            target_pool.execute(&*stmt_clean).await?;
        }
    }

    target_pool.close().await;
    Ok(())
}

/// Разбирает URL вида "postgres://user:pass@localhost:5432/university_db"
/// Возвращает (базовая_часть_с_последним_слешем, имя_бд)
fn extract_db_name(full_url: &str) -> Result<(String, String), sqlx::Error> {
    let parts = full_url.rsplitn(2, '/').collect::<Vec<&str>>();
    if parts.len() != 2 {
        return Err(sqlx::Error::Protocol(
            "Invalid database URL format: missing database name".into(),
        ));
    }
    let db_name = parts[0].to_string();
    let base = parts[1].to_string();
    let base_with_slash = if base.ends_with('/') {
        base
    } else {
        format!("{}/", base)
    };
    Ok((base_with_slash, db_name))
}
