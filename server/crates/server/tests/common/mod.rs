//! Sinovlar uchun umumiy yordamchilar.

/// PostgreSQL'da har sinovga alohida sxema: server nusxasi bazadagi hamma ochiq stol, tikish va jangni
/// ko'radi, boshqa sinovlarniki aralashmasin. Qaytadi: baza manzili va sxema nomi.
pub async fn pg_schema() -> Option<(String, String)> {
    let Some(url) = std::env::var("TEST_DATABASE_URL").ok().filter(|u| !u.is_empty()) else {
        eprintln!("TEST_DATABASE_URL yo'q: PostgreSQL sinovi o'tkazib yuborildi");
        return None;
    };
    let schema = format!("sinov_{:08x}", rand::random::<u32>());
    let db = sqlx::PgPool::connect(&url).await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("create schema {schema}"))).execute(&db).await.unwrap();
    let url = format!("{url}{}options[search_path]={schema}", if url.contains('?') { '&' } else { '?' });
    Some((url, schema))
}

pub async fn drop_schema(url: &str, schema: &str) {
    let db = sqlx::PgPool::connect(url).await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("drop schema {schema} cascade"))).execute(&db).await.unwrap();
}
