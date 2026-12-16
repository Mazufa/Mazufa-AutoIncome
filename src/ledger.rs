use sqlx::PgPool;
/// Records externally verified monetary amounts in integer euro cents.
pub async fn record(pool: &PgPool, reference: &str, revenue_cents: i64, cost_cents: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("INSERT INTO revenue_ledger(reference,revenue_cents,cost_cents) VALUES ($1,$2,$3) ON CONFLICT(reference) DO NOTHING")
        .bind(reference).bind(revenue_cents).bind(cost_cents).execute(pool).await?;
    Ok(result.rows_affected() == 1)
}
