use std::sync::Once;

use batch_core::{
    dto::batch_process_target::{InsertBatchProcessTarget, WhereBatchProcessTarget},
    repo::db::DbPostgres,
    utils::date::WorkDate,
};
use chrono::NaiveDate;
static INIT: Once = Once::new();

pub fn setup() {
    INIT.call_once(|| {
        dotenvy::dotenv().expect("環境変数読み込み失敗");
    });
}

pub fn database_url() -> String {
    setup();

    std::env::var("DATABASE_URL").expect("DATABASE_URL must be set")
}

pub async fn prepareinsert_batch_target_process(
    db: &DbPostgres,
    insert_dto: InsertBatchProcessTarget<'_>,
) {
    sqlx::query(
        r#"
        insert into batch_process_target (
            job_name,
            target_year,
            target_month,
            status,
            started_at
        )
        values ($1, $2, $3, $4, now())
        "#,
    )
    .bind(insert_dto.job_name)
    .bind(insert_dto.target_year)
    .bind(insert_dto.target_month)
    .bind(insert_dto.status.as_i16())
    .execute(&db.pool().clone())
    .await
    .expect("テストデータ作成失敗");
}

pub async fn after_clean_batch_process_target(db: &DbPostgres) {
    sqlx::query(
        r#"
        delete from batch_process_target
        "#,
    )
    .execute(&db.pool().clone())
    .await
    .expect("テストデータ削除失敗");
}

pub async fn count_by_batch_process_target_key(
    db: &DbPostgres,
    where_dto: WhereBatchProcessTarget<'_>,
) -> i64 {
    sqlx::query_scalar(
        r#"
        select count(*) from batch_process_target
        where job_name = $1 and target_year = $2 and target_month = $3
        "#,
    )
    .bind(where_dto.job_name)
    .bind(where_dto.target_year)
    .bind(where_dto.target_month)
    .fetch_one(&db.pool().clone())
    .await
    .expect("カウント失敗")
}

pub fn create_native_date(year: i32, month: u32, day: u32) -> WorkDate {
    NaiveDate::from_ymd_opt(year, month, day)
        .expect("naivedate fail")
        .into()
}
