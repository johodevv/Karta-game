//! Run only against the explicitly named local disposable Mafia test database.
use mafia_server::store;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;

#[tokio::test]
async fn isolated_postgres_migration_and_duplicate_delivery_queue() {
    let Ok(url) = std::env::var("MAFIA_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: MAFIA_TEST_DATABASE_URL not set; no PostgreSQL coverage claimed");
        return;
    };
    assert_eq!(
        url, "postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231",
        "integration tests only accept the dedicated local fixture database"
    );
    let pool = PgPoolOptions::new()
        .max_connections(3)
        .connect(&url)
        .await
        .unwrap();
    sqlx::query("CREATE TABLE IF NOT EXISTS public.fixture_sentinel (id integer PRIMARY KEY)")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO public.fixture_sentinel VALUES (1) ON CONFLICT DO NOTHING")
        .execute(&pool)
        .await
        .unwrap();
    store::migrate(&pool).await.unwrap();
    store::migrate(&pool).await.unwrap();
    let sentinel: i32 = sqlx::query_scalar("SELECT id FROM public.fixture_sentinel WHERE id=1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sentinel, 1);
    // Each test run uses a fresh non-production bot identity within the fixture DB.
    let bot_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_micros() as i64;
    let a = store::enqueue(
        &pool,
        bot_id,
        100,
        777,
        Some((777, "Test o‘yinchi")),
        json!({"chat_id":777,"text":"Bir marta"}),
    );
    let b = store::enqueue(
        &pool,
        bot_id,
        100,
        777,
        Some((777, "Test o‘yinchi")),
        json!({"chat_id":777,"text":"Bir marta"}),
    );
    let (a, b) = tokio::join!(a, b);
    a.unwrap();
    b.unwrap();
    let messages = store::pending(&pool, bot_id).await.unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].payload["text"], "Bir marta");
    assert_eq!(store::next_offset(&pool, bot_id).await.unwrap(), 101);
    store::delivered(&pool, messages[0].id).await.unwrap();
    assert!(store::pending(&pool, bot_id).await.unwrap().is_empty());
    store::enqueue(
        &pool,
        bot_id,
        100,
        777,
        Some((777, "Test o‘yinchi")),
        json!({"chat_id":777}),
    )
    .await
    .unwrap();
    assert!(store::pending(&pool, bot_id).await.unwrap().is_empty());
    store::acknowledge(&pool, bot_id, 101).await.unwrap();
    assert_eq!(store::next_offset(&pool, bot_id).await.unwrap(), 102);
    store::enqueue(
        &pool,
        bot_id,
        102,
        777,
        None,
        json!({"chat_id":777,"text":"Retry"}),
    )
    .await
    .unwrap();
    let retry = store::pending(&pool, bot_id).await.unwrap();
    assert_eq!(retry.len(), 1);
    store::retry(&pool, retry[0].id, 60, false).await.unwrap();
    assert!(store::pending(&pool, bot_id).await.unwrap().is_empty());
    store::retry(&pool, retry[0].id, 1, true).await.unwrap();
    assert!(store::pending(&pool, bot_id).await.unwrap().is_empty());
    let failed: bool = sqlx::query_scalar(
        "SELECT delivered_at IS NULL AND failed_at IS NOT NULL FROM mafia.outbox WHERE id=$1",
    )
    .bind(retry[0].id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        failed,
        "a blocked message must not be recorded as successfully delivered"
    );
    pool.close().await;
}
