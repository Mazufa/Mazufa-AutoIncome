use mazufa_autoincome::{database, Decision, Module};
use sqlx::postgres::PgPoolOptions;
#[tokio::test]
#[ignore = "requires dedicated disposable PostgreSQL database"]
async fn observations_round_trip() {
    let url = std::env::var("DATABASE_URL").expect("test database required");
    let pool = PgPoolOptions::new().connect(&url).await.unwrap();
    database::migrate(&pool).await.unwrap();
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM observations").fetch_one(&pool).await.unwrap();
    database::record_cycle(&pool, &[(Module::GpuMining, Decision::Unavailable), (Module::Storage, Decision::ObserveOnly)]).await.unwrap();
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM observations").fetch_one(&pool).await.unwrap();
    assert_eq!(after, before + 2);
    let simulated: bool = sqlx::query_scalar("SELECT bool_and(simulated) FROM observations").fetch_one(&pool).await.unwrap();
    assert!(simulated);
}

#[tokio::test]
#[ignore = "requires dedicated disposable PostgreSQL database"]
async fn ledger_rejects_duplicate_and_negative_amounts() {
    let url = std::env::var("DATABASE_URL").unwrap();
    let pool = PgPoolOptions::new().connect(&url).await.unwrap();
    database::migrate(&pool).await.unwrap();
    assert!(mazufa_autoincome::ledger::record(&pool, "integration-ledger-1", 100, 25).await.unwrap());
    assert!(!mazufa_autoincome::ledger::record(&pool, "integration-ledger-1", 100, 25).await.unwrap());
    assert!(mazufa_autoincome::ledger::record(&pool, "integration-negative", -1, 0).await.is_err());
}
