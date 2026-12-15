use sqlx::PgPool;
use crate::{Module, Decision};
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!().run(pool).await
}
pub async fn record_cycle(pool: &PgPool, rows: &[(Module, Decision)]) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    for (module, decision) in rows {
        sqlx::query("INSERT INTO observations(module,decision) VALUES ($1,$2)")
            .bind(format!("{module:?}")).bind(format!("{decision:?}")).execute(&mut *tx).await?;
    }
    tx.commit().await
}
